---
sidebar_position: 5
sidebar_label: 5. Erros por camada
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Erros por camada

## Objetivo

- classificar erros de domínio, aplicação, infraestrutura e apresentação;
- mapear cada categoria para status HTTP e Problem Details (RFC 9457);
- implementar `IntoResponse` para o erro da API;
- registrar a causa interna sem devolvê-la ao cliente.

<LessonFigure
    name="erros"
    alt="Ferris diante de um painel de erros, distinguindo mensagens de camadas diferentes antes de responder ao cliente."
    caption="O cliente recebe contrato; o log recebe o diagnóstico completo."
    size="small"
    align="right"
/>

Quando tudo vira `String` ou `anyhow::Error` no handler, o cliente recebe
`500` para qualquer coisa e o log perde o contexto. Erros também têm camada:
uma regra violada não é a mesma coisa que uma conexão recusada, e o cliente
precisa distinguir.

## Uma falha, quatro leituras

| Camada | Tipo | Exemplo | Quem trata |
| --- | --- | --- | --- |
| Domínio | `ErroValidacao` | `sku` vazio, preço zero | aplicação, agrupando em 422 |
| Aplicação | `ErroAplicacao` | validação, conflito, infraestrutura | apresentação |
| Infraestrutura | `ErroRepositorio` / `sqlx::Error` | SKU duplicado, banco fora | adapter traduz antes de subir |
| Apresentação | `ApiError` / `ProblemDetails` | status, corpo JSON | `IntoResponse` |

A regra de ouro: **cada camada traduz os erros que conhece e não deixa detalhes
da camada de baixo vazarem para a de cima**. O adapter converte SQLSTATE em
`ErroRepositorio`; o serviço converte em `ErroAplicacao`; a API converte em
status e corpo.

<InteractiveCodeSnippet
    src="code/mod15/erros-camada.rs"
    allowExecute={true}
    allowEdit={false} />

Saída:

```text
422 {"type":"https://lets-rust.dev/problems/validacao","title":"Dados inválidos","status":422,"detail":"um ou mais campos são inválidos","erros":[{"campo":"sku","mensagem":"sku não pode ser vazio"},{"campo":"nome","mensagem":"nome não pode ser vazio"},{"campo":"precoCentavos","mensagem":"preço deve ser maior que zero"}]}
404 {"type":"https://lets-rust.dev/problems/nao-encontrado","title":"Não encontrado","status":404,"detail":"produto SKU-999 não existe"}
409 {"type":"https://lets-rust.dev/problems/conflito","title":"Conflito","status":409,"detail":"sku já cadastrado"}
500 {"type":"https://lets-rust.dev/problems/interno","title":"Erro interno","status":500,"detail":"erro interno"}
```

Observe a diferença entre o erro interno e os demais: `Infraestrutura` carrega
a mensagem real para o log, mas `para_http` descarta esse texto e devolve
`"erro interno"` no corpo. O cliente não vê host, senha, SQL nem nome de
constraint.

## Mapeamento de status

| Situação | Status | Corpo |
| --- | --- | --- |
| JSON malformado | 400 Bad Request | detalhe sintático seguro, sem stack trace |
| `Content-Type` ausente ou errado | 415 Unsupported Media Type | explique o tipo aceito |
| Recurso não encontrado | 404 Not Found | `detail` curto com o identificador |
| Duplicidade/conflito de negócio | 409 Conflict | mensagem de domínio, sem SQL |
| Campo inválido (regra de negócio) | 422 Unprocessable Entity | lista de campos e mensagens |
| Falha interna (banco, config, bug) | 500 Internal Server Error | mensagem genérica; causa no log |
| Dependência temporariamente indisponível | 503 Service Unavailable | genérica; considere `Retry-After` |

A escolha entre 400 e 422 é uma convenção do seu contrato: 400 para sintaxe
(JSON quebrado, tipo errado), 422 para JSON bem formado que viola regra de
negócio. O importante é ser consistente e documentar.

## `IntoResponse` em `axum`

<InteractiveCodeSnippet
    src="code/mod15/api-error.rs"
    allowExecute={false}
    allowEdit={false} />

Saída local (o mesmo corpo, agora com header `Content-Type:
application/problem+json`):

```text
422 {"type":"https://lets-rust.dev/problems/validacao","title":"Dados inválidos","status":422,"detail":"um ou mais campos são inválidos","erros":[{"campo":"sku","mensagem":"sku não pode ser vazio"},{"campo":"nome","mensagem":"nome não pode ser vazio"},{"campo":"precoCentavos","mensagem":"preço deve ser maior que zero"}]}
404 {"type":"https://lets-rust.dev/problems/nao-encontrado","title":"Não encontrado","status":404,"detail":"produto não existe"}
409 {"type":"https://lets-rust.dev/problems/conflito","title":"Conflito","status":409,"detail":"sku já cadastrado"}
500 {"type":"https://lets-rust.dev/problems/interno","title":"Erro interno","status":500,"detail":"erro interno"}
```

Detalhes que importam:

- `IntoResponse` centraliza status, JSON e header; o handler só devolve
  `Result<Json<ProdutoResposta>, ApiError>` e usa `?`.
- `thiserror` gera `Display` e `Error`; `#[source]` preserva a cadeia para o
  log (`{:?}` ou `{:#}`), mas o corpo enviado é fixo.
- `ProblemDetails` segue RFC 9457: `type` é uma URI de referência do problema,
  `title` é curto e estável, `status` repete o HTTP, `detail` é específico
  desta ocorrência e `erros` é uma extensão para validação.
- `#[serde(rename = "type")]` resolve a palavra reservada em Rust; `status`
  vem de `status.as_u16()` para nunca divergir do HTTP.
- `#[serde(skip_serializing_if = "Vec::is_empty")]` omite `erros` nos casos que
  não são de validação.
- O header `Content-Type` deve ser `application/problem+json`, o media type da
  RFC 9457, e não `application/json`.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| todo erro vira 500 | handler só tem `Box<dyn Error>` | modele enum de aplicação/API e mapeie variantes |
| `sqlx::Error` aparece no corpo | `#[from]` direto no erro HTTP | converta na fronteira e responda mensagem fixa |
| causa interna perdida | `Interno(String)` descartado sem log | preserve `#[source]` e registre com `tracing::error!` |
| `ApiError` não é `Send` | `Box<dyn Error>` sem `Send + Sync` | use `Box<dyn Error + Send + Sync>` |
| campos de `erros` sempre presentes | falta `skip_serializing_if` | oculte lista vazia |
| `Content-Type` errado | retornou só `Json<ProblemDetails>` | ajuste o header para `application/problem+json` |
| 422 para JSON quebrado | tratou erro de extractor como validação | separe rejeição de JSON (`JsonRejection`) de regra |

## Resumo

- Cada camada traduz seu erro: domínio, aplicação, infraestrutura e
  apresentação têm tipos e responsabilidades distintas.
- Status diferentes comunicam situações diferentes; 500 é para falha interna,
  nunca para regra de negócio.
- Implemente `IntoResponse` no erro da API e use `thiserror` para `Display`/`Error`.
- Logue a causa completa no servidor e devolva Problem Details sem detalhes
  internos, com `Content-Type: application/problem+json`.

<LessonComplete
    moduleId="rust-middle-module-5"
    lessonId="5-erros-por-camada"
/>

No [laboratório](./6-laboratorio.md) opcional você junta domínio, DTO, serde,
configuração e composição em quatro etapas executáveis no Playground.
