---
sidebar_position: 3
sidebar_label: 3. Ownership na concorrência
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Ownership como fronteira de concorrência

## Objetivo

- escolher entre mover, emprestar e clonar handle em cada assinatura;
- entender por que um `MutexGuard` não deve atravessar a fronteira da API;
- usar `Arc` para compartilhar estado sem duplicar dados;
- declarar `Send` e `Sync` onde a concorrência é parte do contrato;
- reconhecer quando o custo de um clone é uma decisão de arquitetura, não
  detalhe de implementação.

<LessonFigure
    name="corrida"
    alt="Ferris em uma pista com várias raias e postos de troca, representando handles clonados que compartilham estado entre threads."
    caption="Quem é dono do dado e quem só empresta define se a API pode cruzar threads."
    size="small"
    align="right"
/>

No Rust, concorrência não é uma camada acrescentada depois: ela aparece na
assinatura. Se uma função recebe `String`, o chamador abre mão do valor; se
recebe `&str`, empresta temporariamente; se devolve `Arc<T>`, compartilha
ownership. Cada escolha muda o uso possível e o custo de contenção.

## Três decisões de assinatura

Considere `ArmazemHandle`:

| Assinatura | O que comunica | Custo/limitação |
| --- | --- | --- |
| `fn inserir(&self, chave: String, valor: Vec<u8>)` | consome os dados; o armazém passa a ser dono | o chamador não reutiliza os valores sem clonar antes |
| `fn obter(&self, chave: &str) -> Result<Vec<u8>, Erro>` | empresta a busca e devolve uma cópia | o lock é solto antes de retornar; não vaza guard |
| `fn handle(&self) -> ArmazemHandle` | devolve um handle barato que compartilha estado | `Arc` interno; cada clone é contador atômico, não cópia dos dados |

Mover o valor para dentro na escrita é proposital: elimina uma cópia e deixa
explícito que o armazém agora é dono daqueles bytes. Na leitura, devolver uma
cópia é uma escolha conservadora; em módulos futuros, valores grandes podem
usar `Bytes` imutável ou empréstimo com lifetime, ao custo de manter o lock ou
uma geração viva enquanto o empréstimo existir.

```mermaid
sequenceDiagram
    accTitle: Sequência de uma chamada a ArmazemHandle
    accDescr: O chamador clona o handle com Arc barato, chama a porta que adquire o Mutex, copia o valor, solta o lock e devolve Vec ao chamador sem guard.
    participant C as Chamador
    participant H as ArmazemHandle (Arc)
    participant M as Mutex<BTreeMap>
    C->>H: clone() (Arc::clone)
    C->>H: obter("sku-1")
    H->>M: lock()
    M-->>H: MutexGuard
    H->>M: get("sku-1").cloned()
    H-->>C: Result<Vec<u8>, Erro>
    Note over H,M: guard é solto antes do retorno
```

A seta de retorno já é o dado copiado. O `MutexGuard` existe só dentro da
função; se ele aparecesse no retorno, o chamador poderia segurá-lo por tempo
indeterminado, cruzar outro lock e transformar uma API simples em fonte de
deadlock.

## `Send` e `Sync` no contrato

`Send` indica que um valor pode ser transferido para outra thread; `Sync` que
`&T` pode ser compartilhado entre threads. Colocar os bounds no trait da porta
deixa a exigência explícita para todos os adapters:

```rust showLineNumbers
pub trait Armazem: Send + Sync {
    fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()>;
    fn obter(&self, chave: &Chave) -> Resultado<Valor>;
}
```

Com isso, `Box<dyn Armazem>` já carrega a garantia de que o objeto pode ir para
outra thread. Sem o supertrait, `Box<dyn Armazem>` pode não ser `Send`, e o
erro aparece longe, em quem tenta mover o handle para um worker. A regra
prática: declare no ponto de contrato, não reforce em cada função.

Isso não substitui análise de deadlock nem de contenção. `Mutex<T>` é `Sync`
quando `T: Send`, mas um adapter que segura dois locks em ordens diferentes
continua sujeito a deadlock.

## Compartilhamento barato versus estado global

`ArmazemHandle` esconde `Arc<Mutex<BTreeMap<...>>>`. É comum iniciar com um
`Arc<Mutex<_>>` porque ele permite evoluir para sharding (Módulo 02) e trocar
o mutex por filas ou estrutura lock-free sem mudar a assinatura pública.

O que evitar:

- **`lazy_static`/`OnceLock` como singleton de domínio:** dificulta testes e
  esconde a dependência; prefira composição no `main`;
- **`Arc<Mutex<_>>` exposto na assinatura:** obriga todo chamador a conhecer o
  mecanismo de sincronização; exponha um handle com métodos;
- **`clone()` de valores grandes para “resolver” ownership:** pode ser correto,
  mas precisa ser medido; em caminho quente, `Bytes`/`Cow` imutável evita a
  cópia (módulo de performance).

## Exemplo executável

<InteractiveCodeSnippet
    src="code/mod19/ownership-handle.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada (o contador é determinístico; a ordem de execução não importa):

```text
estado final: quantidade=2
sku-1 = abc ([97, 98, 99])
remocao recebe emprestimo: removido=[100, 101, 102, 103]
estado final: quantidade=1
```

O clone `produtor` é movido para a thread; `handle` continua na thread
principal. Os dois apontam para o mesmo `Arc`, e o `Mutex` serializa as
operações. Nenhum dos lados recebe um guard: `inserir` devolve `Result<()>` e
`obter` devolve `Vec<u8>`.

## Erros comuns

| Erro | Sintoma | Correção |
| --- | --- | --- |
| retornar `MutexGuard` de um método | `cannot move out` / API vaza lock | copiar o dado ou executar a operação dentro do método |
| passar `Arc<Mutex<...>>` por todo o código | camadas acopladas ao lock | criar handle de domínio com métodos e esconder o `Mutex` |
| esquecer `Send + Sync` na porta | erro E0277 ao mover para thread | supertrait no contrato da porta |
| clonar `String`/`Vec` em toda chamada | alocações e pressão de memória | aceitar empréstimo quando cabe, mover na escrita, medir clones |
| segurar lock e chamar callback do usuário | deadlock reentrante | solte o lock antes de chamar código externo ou copie o necessário |
| `Rc<RefCell<_>>` para compartilhar entre threads | `Rc` não é `Send` | `Arc` + sincronização adequada |

## Resumo

- A assinatura decide quem move, quem empresta e o que pode cruzar threads.
- Handle clonável esconde o compartilhamento e mantém a API pequena.
- O lock vive dentro da operação; `MutexGuard` nunca é retorno público.
- `Send`/`Sync` pertencem ao contrato da porta.
- `Arc` é barato para clonar, não para resolver contenção; sharding e medição
  entram depois.

<LessonComplete
    moduleId="rust-advanced-module-1"
    lessonId="3-ownership-concorrencia"
/>

Se um único lock centraliza tudo, a próxima pergunta é sobre topologia:
[Monólito modular, atores e supervisão](./4-topologia-atores.md).
