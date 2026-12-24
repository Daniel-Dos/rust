---
sidebar_position: 2
sidebar_label: 2. Composition root
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Composition root

## Objetivo

- inverter a dependência do serviço em relação ao banco com uma trait (porta);
- injetar a implementação concreta em vez de instanciá-la dentro da regra;
- concentrar a montagem do grafo em um único ponto (composition root);
- explicar por que `Arc<dyn Trait>` aparece no estado do `axum`.

<LessonFigure
    name="match"
    alt="Ferris encaixando duas peças complementares, representando a infraestrutura ligada à porta do domínio."
    caption="O serviço depende do contrato; o main escolhe a peça concreta."
    size="small"
    align="right"
/>

Um serviço que faz `let repo = PostgresProdutoRepository::new(pool);` dentro
do caso de uso fica impossível de testar sem banco e troca de banco só com
edição espalhada. A inversão de dependência resolve isso: o caso de uso declara
**o que precisa** (uma trait), e outro lugar fornece **quem faz** (o adapter).

## Porta e adapter

- **Porta:** trait `ProdutoRepository`, definida perto de quem usa, com os
  métodos que o serviço precisa (`listar`, `inserir`). Não menciona SQL.
- **Adapter:** `PostgresProdutoRepository`, que implementa a porta usando
  `sqlx` e traduz erros do banco para erros do repositório.
- **Serviço:** `ServicoProdutos` recebe `Arc<dyn ProdutoRepository>` e contém
  só orquestração e regras de aplicação.
- **Composition root:** o `main` (ou uma função `montar_app`) é o único lugar
  que conhece as implementações concretas e decide qual injetar.

No snippet executável abaixo, a porta é síncrona para caber no Playground. No
`catalogo-api` real os métodos são `async`; para manter `Arc<dyn Trait>`
objetável, use o crate `async-trait` ou prefira genéricos estáticos quando não
precisar trocar a implementação em tempo de execução.

<InteractiveCodeSnippet
    src="code/mod15/injecao-manual.rs"
    allowExecute={true}
    allowEdit={false} />

Saída:

```text
cadastrado: SKU-002
total: 2
SKU-001 | Camiseta | 4990 centavos
SKU-002 | Caneca | 2590 centavos
conflito: sku duplicado: SKU-002
```

O `RepositorioMemoria` implementa a mesma porta que o adapter Postgres. Trocar
um pelo outro é mudar **uma linha** no composition root. Os testes do serviço
usam o repositório em memória; os testes do adapter usam o Postgres.

## O composition root no `catalogo-api`

O `main` não contém regra: ele lê configuração, cria pool, adapter, serviço,
estado e router, nessa ordem.

<InteractiveCodeSnippet
    src="code/mod15/main-catalogo-api.rs"
    allowExecute={false}
    allowEdit={false} />

Pontos para observar:

- `AppConfig::carregar()` escolhe o arquivo por `CATALOGO__AMBIENTE` e
  converte arquivos e ambiente em um tipo validado (aula 4). Se faltar campo
  obrigatório ou vier valor inválido, a API nem sobe.
- `PostgresProdutoRepository::new(pool)` é a única menção ao adapter concreto.
  O serviço recebe `Arc<dyn ProdutoRepository>`; a coerção de `Arc` acontece
  na chamada.
- `AppState { servico }` é clonado barato a cada requisição: o `Arc` compartilha
  o mesmo serviço e o mesmo pool.
- `Router::with_state` exige estado `Clone + Send + Sync + 'static`; por isso
  `Arc<dyn ProdutoRepository + Send + Sync>` é o padrão em serviços web.

Os módulos ficam em `catalogo-api/src/lib.rs` (para testes e para o binário
consumir) e o `main.rs` só faz a composição. O handler em `api.rs` recebe
`State(state): State<AppState>` e chama `state.servico.cadastrar(dto)`; não
conhece `sqlx` nem pool.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `cannot be shared between threads safely` | trait sem `Send + Sync` em `Arc<dyn ...>` | declare `trait ProdutoRepository: Send + Sync` |
| `the trait ... is not dyn compatible` | método genérico ou sem `&self` na porta | simplifique a assinatura ou use `async-trait` |
| cada handler cria o próprio repositório | montagem dentro do caso de uso | construa uma vez no composition root |
| `AppState` não implementa `Clone` | campo sem `Arc` ou struct sem derive | compartilhe serviços com `Arc` e derive `Clone` |
| teste do serviço exige Postgres | serviço depende do adapter concreto | dependa da trait e injete um fake |
| dependência circular entre módulos | domínio importando infraestrutura | mova a porta para dentro e o adapter para fora |

## Resumo

- Portas são traits que expressam a necessidade do caso de uso; adapters são as
  implementações de infraestrutura.
- O serviço recebe a porta, nunca constrói o adapter.
- O composition root é o único lugar com `new` das implementações concretas.
- `Arc<dyn Trait + Send + Sync>` permite compartilhar o serviço entre handlers
  `axum` e trocar a implementação em testes.

<LessonComplete
    moduleId="rust-middle-module-5"
    lessonId="2-composition-root"
/>

Com as peças montadas, é hora de dominar o contrato JSON que cruza a borda:
[`serde` avançado](./3-serde-avancado.md).
