---
sidebar_position: 1
sidebar_label: 1. Fronteiras de crates
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Fronteiras de crates e workspaces em escala

## Objetivo

- entender quando um `mod` basta e quando a fronteira precisa virar crate;
- organizar um workspace com dependências acíclicas e papéis claros;
- reconhecer o que o compilador impede (regra do órfão, coerência de traits,
  dependência circular) e o que depende de disciplina;
- lidar com features e unificação de features sem vazar dependência opcional;
- desenhar o grafo do `armazem` antes de escrever a primeira linha.

<LessonFigure
    name="cargo"
    alt="Ferris ao lado de caixas de Cargo conectadas por setas, representando crates que dependem apenas das camadas abaixo."
    caption="Crate é a unidade que o Cargo compila e cuja API pública o compilador protege."
    size="small"
    align="right"
/>

No módulo intermediário você separou um projeto em módulos e camadas dentro de
uma crate. Isso ajuda na leitura, mas a visibilidade depende do caminho do
módulo: um item `pub` num módulo público fica alcançável por toda a crate (e
fora dela), enquanto um campo privado ou um módulo privado ainda pode expor
detalhes internos por engano. Crate cria uma fronteira de compilação e de API:
o compilador passa a cobrar o `pub` que você escolheu.

## Módulo, crate e workspace

Os três conceitos parecem próximos, mas controlam coisas diferentes, e a
escolha muda o que o compilador consegue proteger:

| Conceito | O que é / o que controla | Quando usar |
| --- | --- | --- |
| `mod` | organização lógica dentro de uma crate | módulo interno, raramente reutilizado isolado |
| crate (lib) | fronteira de compilação e API pública | domínio, porta, adapter, biblioteca publicável |
| crate binária | ponto de entrada e composition root | `armazem-cli`, servidor, ferramentas |
| workspace | resolução de dependências e build em conjunto | conjunto de crates que evoluem juntas |

Um workspace não implica que todas as crates são públicas: `publish = false`
mantém o pacote privado, e o ganho está em compilar/testar tudo junto, fixar
versões compatíveis e compartilhar dependências declaradas em
`[workspace.dependencies]`.

## Dependências acíclicas e o papel de cada crate

O Cargo recusa ciclos de dependência entre crates. Isso é uma vantagem: obriga
você a decidir para onde a informação aponta. A direção saudável no `armazem`
é sempre para dentro:

```mermaid
flowchart TD
    accTitle: Grafo de dependências do workspace armazem
    accDescr: armazem-cli depende de armazem-core e armazem-store; armazem-store depende de armazem-core; armazem-core não depende de nenhuma crate do workspace.
    CLI["armazem-cli<br/>borda, config e comandos"] --> CORE["armazem-core<br/>domínio, erros e porta Armazem"]
    CLI --> STORE["armazem-store<br/>adapter em memória"]
    STORE --> CORE
```

- **`armazem-core`** contém `Chave`, `Valor`, `ErroArmazem` e o trait
  `Armazem`. Não conhece CLI, arquivo, socket nem banco.
- **`armazem-store`** depende do core e implementa `Armazem` com um
  `BTreeMap` protegido por `Mutex`.
- **`armazem-cli`** é o composition root: lê a configuração, escolhe o adapter
  e traduz comandos em chamadas à porta.

Essa direção permite trocar a implementação em memória por WAL e `mmap` em
módulos futuros sem alterar o domínio. Também facilita testes de contrato:
qualquer adapter pode ser testado contra o mesmo conjunto de expectativas.

## O que a fronteira de crate cobra

Algumas regras são garantidas pelo compilador:

- **regra do órfão:** só é possível implementar um trait externo para um tipo
  externo se pelo menos um dos dois for local. Isso evita implementações
  conflitantes entre crates e torna o crate o lugar natural para os traits
  que você define;
- **visibilidade:** `pub(crate)` e itens privados não vazam para outra crate,
  mesmo que o módulo seja `pub`;
- **API congelada:** uma assinatura pública de crate é contrato para todas as
  crates que dependem dela; mudar tipo de parâmetro ou de retorno quebra quem
  compila do outro lado.

Outras decisões continuam sendo disciplina de arquitetura. É possível publicar
um tipo de domínio com campos públicos e expor detalhes que você vai se
arrepender de manter. O crate dá a fronteira; o design define o que passa por
ela.

## Features não são arquitetura grátis

Features do Cargo permitem compilar dependências opcionais, mas são unificadas
no grafo: se duas crates pedem `serde` com features diferentes, o build usa a
união das features. Consequências práticas:

- uma feature nunca deve **remover** comportamento nem mudar o significado de
  uma API pública;
- se uma crate oferece `std` e `alloc`, o código sem `std` precisa compilar
  de verdade, não apenas compilar com a feature ligada por outra crate;
- evite features que selecionam entre dois backends incompatíveis no mesmo
  binário; prefira tipos ou adapters explícitos na composição.

No começo do `armazem` não há features: o sistema é pequeno e a clareza de
dependências vale mais. Quando o WAL e a FFI entrarem, as features entram só
se reduzirem custo de compilação sem criar combinações inválidas.

## Exemplo: a mesma fronteira em um arquivo

O exemplo abaixo simula as três crates com módulos. A regra é a mesma: `cli`
depende de `porta` e `dominio`; o `adaptador` implementa `porta`; o domínio não
menciona o adapter em nenhum momento.

<InteractiveCodeSnippet
    src="code/mod19/fronteira-crates.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
sku-1 = 3 bytes
sku-2 = 4 bytes
removido: sku-1
restantes: sku-2
```

Repare em três pontos:

1. `caso_de_uso::inserir_dois` recebe `&dyn Armazem`: não sabe se o
   armazenamento é memória, arquivo ou remoto.
2. `adaptador::Memoria` importa o domínio e a porta; o domínio não importa o
   adapter. Se a seta apontasse ao contrário, haveria um ciclo.
3. O `main` é o único lugar que conhece os três módulos ao mesmo tempo. Em um
   workspace real, esse papel é da crate `armazem-cli`.

## Erros comuns

| Sintoma | Causa provável | Correção |
| --- | --- | --- |
| `cyclic package dependency` | uma crate de baixo nível importou um tipo de alto nível | mover o tipo compartilhado para a crate mais baixa ou criar uma crate de contrato |
| adapter precisa ser importado por quem chama o domínio | a porta e o adapter estão misturados | deixar o adapter só na composição; casos de uso recebem `&dyn Armazem` |
| feature liga `std` e o crate deixa de compilar em `no_std` | unificação de features escondeu combinações | testar com `--no-default-features` e separar dependências opcionais |
| compilação lenta e rebuilds constantes | workspace grande demais em uma única crate | extrair fronteiras estáveis, não microcrates |
| tipo público expõe `MutexGuard` ou tipo de crate interna | vazamento de detalhe de implementação | devolver valores ou handles, nunca o guard (próxima aula) |

## Resumo

- Crate é fronteira de compilação e de contrato; `mod` é organização interna.
- Dependências do workspace devem apontar para dentro e nunca formar ciclos.
- `armazem-core` define domínio e porta; `armazem-store` implementa; a CLI
  compõe.
- Regra do órfão, visibilidade e assinaturas públicas são cobradas pelo
  compilador; o resto é decisão registrada.
- Features são globais no grafo e precisam ser aditivas e testadas nas
  combinações relevantes.

<LessonComplete
    moduleId="rust-advanced-module-1"
    lessonId="1-fronteiras-crates"
/>

A fronteira existe, mas o que exatamente fica público nela? A próxima aula
trata do [design da API pública e semver](./2-design-api-publica-semver.md).
