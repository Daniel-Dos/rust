---
sidebar_position: 1
sidebar_label: 1. Modelo de memória
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Modelo de memória e `Ordering`

## Objetivo

- distinguir corrida de dados (UB) de uma corrida lógica de resultado;
- explicar o que cada `Ordering` garante sem decorar “use `SeqCst` sempre”;
- reconhecer o par `Release`/`Acquire` que publica dados entre threads;
- escolher `Relaxed` para contadores independentes e justificar a escolha;
- saber onde há `happens-before` no `armazem`: spawn/join, locks e atomics.

<LessonFigure
    name="corrida"
    alt="Ferris correndo em raias paralelas com uma bandeira de largada, representando threads que precisam de uma ordem de sincronização para publicar dados."
    caption="Atomicidade não é visibilidade: o modelo de memória decide o que uma thread pode enxergar depois de sincronizar."
    size="small"
    align="right"
/>

O `armazem` do Módulo 01 resolve tudo com um `Mutex`. Enquanto o lock envolve
toda a operação, o modelo de memória fica escondido: o `unlock` publica, o
`lock` adquire e o compilador não deixa você ver o mapa pela metade. Ao trocar
parte desse lock por contadores atômicos e shards, a pergunta vira explícita:
**qual operação garante que uma thread veja o que a outra escreveu?**

## O que uma operação atômica garante

Antes de escolher um `Ordering`, vale separar três garantias que costumam ser
confundidas:

| Garantia | O que significa | O que não significa |
| --- | --- | --- |
| atomicidade | o `load`/`store`/`fetch_add` acontece por inteiro, sem leitura rasgada | que os dados vizinhos também estão protegidos |
| coerência por variável | existe uma ordem de modificação para cada variável atômica | que duas variáveis diferentes aparecem na mesma ordem para todas as threads |
| sincronização | certos pares de ordens criam `happens-before` | que qualquer `Ordering` cria essa relação |

“Data race” em Rust é acesso concorrente a uma variável não atômica no qual
pelo menos um acesso é escrita, sem sincronização; isso é **comportamento
indefinido**. Um `AtomicUsize` só elimina a corrida de dados sobre *ele mesmo*.
Se você publica um `Vec<u8>` comum com um `AtomicBool`, a leitura do `Vec` ainda
precisa estar ordenada depois da leitura da flag.

Já uma **race condition lógica** pode acontecer mesmo sem UB: duas operações
atômicas corretas podem compor um resultado errado, como dois `fetch_add`
tentando reservar o mesmo limite. O compilador não impede isso; contrato e
testes impedem.

## Happens-before em uma frase

`A` acontece antes de `B` quando existe um caminho de sincronização entre os
dois. As origens mais comuns no `armazem` são:

- **ordem do programa:** dentro de uma thread, as operações anteriores acontecem
  antes das posteriores;
- **criação e `join`:** tudo antes de `thread::spawn` acontece antes da nova
  thread começar; tudo na thread filha acontece antes do `join` retornar;
- **store/load:** um `store(Release)` em uma variável e um `load(Acquire)` que lê
  esse valor (ou um valor posterior da cadeia de modificação) sincronizam;
- **lock:** o `unlock` de um `Mutex` acontece antes do `lock` seguinte que
  adquire o mesmo mutex;
- **início do processo:** a inicialização anterior às threads já está visível.

## As cinco ordens

Cada `Ordering` combina um subconjunto dessas garantias; a coluna da direita
mostra onde ele costuma aparecer no `armazem`:

| `Ordering` | Para que serve | Onde aparece no código |
| --- | --- | --- |
| `Relaxed` | atomicidade e coerência da própria variável; sem sincronização | contadores de métricas, estatísticas, índices independentes |
| `Acquire` | em `load`: nada depois dele pode ser reordenado para antes; lê o que um `Release` publicou | entrada de um lock, leitura de flag “pronto” |
| `Release` | em `store`: nada antes dele pode ser reordenado para depois; publica escritas anteriores | saída de um lock, escrita da flag depois dos dados |
| `AcqRel` | em operação de leitura e escrita (`compare_exchange`, `fetch_add`): `Acquire` no caso de carga, `Release` na gravação | CAS de um lock, atualização de ponteiro com publicação |
| `SeqCst` | `Acquire`/`Release` mais uma ordem total única entre todas as operações `SeqCst` | algoritmos que dependem de ordem store-load global entre variáveis |

`Acquire` só sincroniza com um `Release`; `Release` só faz sentido em operação
que escreve. Em `compare_exchange`, a ordem de sucesso aceita `AcqRel`, e a de
falha aceita `Relaxed`, `Acquire` ou `SeqCst`; `Release` na falha não é válido
porque a operação não escreveu.

Em `std::sync::atomic`, `Relaxed` não é “sem atomicidade”: ele ainda impede
leitura rasgada e garante uma ordem de modificação única por variável. O que
ele não oferece é a relação entre variáveis ou a proteção dos dados ao redor.

## Publicação segura na prática

O exemplo abaixo tem dois `AtomicUsize`: um para os dados (aqui reduzidos a um
número para caber no exemplo) e outro como flag de pronto. O produtor escreve
os dados com `Relaxed` e depois publica com `Release`; o consumidor espera com
`Acquire` e só então lê os dados.

<InteractiveCodeSnippet
    src="code/mod20/ordering-release-acquire.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
dados=42
flag=1
total=50
```

Se a flag usasse `Relaxed` dos dois lados, nada impediria o compilador ou a CPU
de reordenar a leitura de `dados` para antes da leitura de `pronto`, e o
consumidor poderia imprimir `dados=0` mesmo vendo a flag ligada. O
`yield_now()` no laço apenas evita queimar CPU enquanto espera; ele não é a
sincronização: quem sincroniza são `Release` e `Acquire`.

```mermaid
sequenceDiagram
    accTitle: Publicação com Release e Acquire
    accDescr: O produtor escreve os dados com Relaxed, publica a flag com Release; o consumidor lê a flag com Acquire e só depois lê os dados com Relaxed, vendo o valor publicado.
    participant P as Produtor
    participant D as dados (AtomicUsize)
    participant F as pronto (AtomicUsize)
    participant C as Consumidor
    P->>D: store(42, Relaxed)
    P->>F: store(1, Release)
    C->>F: load(Acquire) = 1
    Note over P,C: Release + Acquire cria happens-before
    C->>D: load(Relaxed) = 42
```

Para publicar um valor Rust comum entre threads você não precisa reescrever
esse protocolo: `Mutex`, `RwLock`, `OnceLock` e canais já implementam os pares
de sincronização. O padrão é útil para entender o custo e para auditar código
de baixo nível, e é exatamente o que aparece dentro de um lock ou de uma
estrutura lock-free.

## No `armazem`: contadores com `Relaxed`

No laboratório, cada contador de métrica é independente:

```rust showLineNumbers
impl Metricas {
    pub fn registrar_insercao(&self) {
        self.contadores.insercoes.fetch_add(1, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> MetricasSnapshot {
        MetricasSnapshot {
            insercoes: self.contadores.insercoes.load(Ordering::Relaxed),
            leituras: self.contadores.leituras.load(Ordering::Relaxed),
            remocoes: self.contadores.remocoes.load(Ordering::Relaxed),
            erros: self.contadores.erros.load(Ordering::Relaxed),
            importados: self.contadores.importados.load(Ordering::Relaxed),
        }
    }
}
```

Nenhuma escrita depende de outra variável para ser válida: o contador de
inserções pode adiantar ou atrasar em relação ao de leituras sem corromper o
estado. `Relaxed` dá o menor custo e o valor final de cada contador continua
correto. O preço aparece no snapshot: ele pode combinar `insercoes` de um
instante com `erros` de outro. Se a borda precisasse de um retrato atômico
entre todos os campos, precisaria de um lock ou de um esquema de geração, o
que não é necessário para métricas operacionais.

Os shards do store continuam usando `Mutex` comum. O `lock`/`unlock` do
`std::sync::Mutex` já faz a parte de `Acquire`/`Release`; o ganho do sharding
vem de reduzir a disputa pelo mesmo mutex, não de reimplementar o lock.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| usar `Relaxed` para publicar dados não atômicos | o consumidor pode ver a flag e dados antigos | par `store(Release)` + `load(Acquire)` ou `Mutex`/`OnceLock` |
| achar que `AtomicUsize` torna o `Vec` ao lado seguro | data race e UB | colocar o dado sob o mesmo mecanismo de sincronização |
| usar `SeqCst` em todo contador | perde desempenho sem ganhar semântica | `Relaxed` quando só o próprio contador importa |
| usar `Release`/`Acquire` numa única variável e esperar atomicidade entre duas | snapshot inconsistente entre campos | documentar a semântica ou usar lock para o conjunto |
| confundir corrida lógica com data race | teste procura UB e não encontra; bug de contrato fica | pensar na ordem das operações e testar invariantes |

## Resumo

- Atomics eliminam data race sobre a própria variável, mas não ordenam dados
  vizinhos por acidente.
- `Release` publica o que veio antes; `Acquire` adquire o que foi publicado;
  `AcqRel` combina os dois em operações de leitura e escrita.
- `Relaxed` basta para contadores independentes e não basta para uma flag de
  publicação.
- `SeqCst` adiciona uma ordem total global; use quando o algoritmo realmente
  depende dela, não como padrão.
- No `armazem`, as métricas usam `Relaxed`; os shards delegam a sincronização
  ao `Mutex`.

<LessonComplete
    moduleId="rust-advanced-module-2"
    lessonId="1-modelo-memoria-ordering"
/>

Com a ordem de memória clara, o próximo passo é construir atualizações
atômicas com CAS: [Atomics, CAS, ABA e spinlock](./2-atomics-cas-aba-spinlock.md).
