---
sidebar_position: 5
sidebar_label: 5. Upserts, constraints e erros
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Upserts, constraints e erros

## Objetivo

- inserir ou atualizar em uma única operação com `ON CONFLICT`;
- reconhecer os SQLSTATEs e constraints que aparecem no dia a dia;
- mapear `sqlx::Error` para status HTTP sem expor SQL ou mensagem interna.

<LessonFigure
    name="erros"
    alt="Ferris diante de um aviso de erro, lembrando que o banco deve trazer diagnóstico e a API deve traduzir."
    caption="Erro de banco é informação interna; resposta HTTP é contrato."
    size="small"
    align="right"
/>

Um importador de catálogo frequentemente recebe um produto que já existe:
precisa atualizar, não falhar. A operação de **upsert** evita `SELECT` seguido
de `INSERT` ou `UPDATE` e resolve a corrida entre duas importações no próprio
banco.

## `ON CONFLICT`: inserir ou atualizar

```sql showLineNumbers
INSERT INTO produtos (sku, nome, preco_centavos, estoque)
VALUES ($1, $2, $3, $4)
ON CONFLICT (sku) DO UPDATE
SET nome = EXCLUDED.nome,
    preco_centavos = EXCLUDED.preco_centavos,
    estoque = EXCLUDED.estoque;
```

O alvo `(sku)` precisa casar com uma constraint única ou chave primária. Os
valores que teriam sido inseridos ficam disponíveis como `EXCLUDED`. Use
`ON CONFLICT (sku) DO NOTHING` quando o objetivo é só não falhar em duplicata
(por exemplo, reprocessar uma mensagem de fila de forma idempotente).

Dentro de `DO UPDATE`, se a tabela tiver uma coluna `atualizado_em`, um `WHERE`
como `produtos.atualizado_em < EXCLUDED.atualizado_em` evita sobrescrever um
registro mais novo. Ele também cuida de um detalhe útil: se a linha existir
mas for mais nova, o `DO UPDATE` não escreve nada.

## O que o Postgres devolve quando recusa

Cada violação tem um SQLSTATE. Reconhecer os principais evita abrir o log do
banco para descobrir o óbvio:

| SQLSTATE | Nome | Exemplo no catálogo | Status HTTP típico |
| --- | --- | --- | --- |
| `23505` | `unique_violation` | SKU duplicado, chave primária | 409 Conflict |
| `23503` | `foreign_key_violation` | pedido com SKU inexistente | 422 ou 409 |
| `23514` | `check_violation` | preço zero, estoque negativo | 422 Unprocessable Entity |
| `23502` | `not_null_violation` | campo obrigatório ausente | 400 ou 422 |
| `40001` | `serialization_failure` | conflito em transação serializável | 503, com retry |
| `40P01` | `deadlock_detected` | locks em ordem diferente | 503, com retry |
| `55P03` | `lock_not_available` | `NOWAIT` sem lock livre | 503 ou 409 |

O `sqlx` expõe esses dados em `sqlx::Error::Database`. `code()` devolve o
SQLSTATE e `constraint()` devolve o nome da constraint que falhou (o Postgres
é o driver que preenche `constraint()` e `table()`). Há também os atalhos
`is_unique_violation()`, `is_foreign_key_violation()` e `is_check_violation()`
em `DatabaseError`, úteis quando você não precisa distinguir duas constraints
do mesmo tipo.

Nomear as constraints na migration (`produtos_pkey` é o padrão da chave
primária; `produtos_preco_positivo` foi escolhido por você) é o que permite o
mapeamento preciso abaixo:

<InteractiveCodeSnippet
    src="code/mod14/upsert-erros.rs"
    allowExecute={false}
    allowEdit={false} />

Partindo do seed de exemplo, a saída é:

```text
upsert: ok
insert duplicado: 409 sku ja cadastrado
preco zero: 422 preco deve ser positivo
estoque negativo: 422 estoque nao pode ser negativo
pedido sku-999: 422 sku inexistente
SKU-001: 5490 centavos
```

O upsert de `SKU-001` atualizou o preço de 4990 para 5490. As demais
operações falharam com erros diferentes do banco, e cada uma virou um par
`(status, mensagem)` próprio. O valor de `EXCLUDED` no `DO UPDATE` é o que
seria inserido; por isso o preço novo aparece na linha final.

## Mapeando na borda HTTP

O repositório devolve um erro de domínio ou o `(status, mensagem)` já
traduzido. O handler só converte para `StatusCode` e serializa:

```rust showLineNumbers
use axum::{http::StatusCode, response::IntoResponse, Json};

async fn criar_produto(
    state: AppState,
    Json(entrada): Json<NovoProduto>,
) -> impl IntoResponse {
    match state.repo.salvar_produto(entrada).await {
        Ok(produto) => (StatusCode::CREATED, Json(produto)).into_response(),
        Err(erro) => {
            let (status, mensagem) = mapear_erro(erro);
            let status = StatusCode::from_u16(status)
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            (status, mensagem).into_response()
        }
    }
}
```

Nunca devolva `erro.to_string()` para o cliente: a mensagem do Postgres pode
conter nome de tabela, coluna, constraint e trecho de SQL. Logue o erro
completo no servidor com `tracing::error!` e devolva uma mensagem curta e
estável, como `"sku ja cadastrado"`.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `there is no unique or exclusion constraint matching` | alvo do `ON CONFLICT` sem unique | adicione a constraint ou ajuste o alvo |
| `23505` não identifica qual campo | constraint sem nome próprio | nomeie constraints na migration |
| upsert sobrescreve dado novo | falta condição no `DO UPDATE` | compare timestamps no `WHERE` |
| `409` para tudo | mapeou todo erro de banco como conflito | diferencie SQLSTATE e constraint |
| mensagem interna vazou | devolveu `sqlx::Error` ao cliente | mapeie para mensagem fixa e logue o resto |
| `55P03` aparece como erro 500 | `NOWAIT` sem tratamento | trate como indisponibilidade ou conflito |

## Resumo

- `ON CONFLICT` resolve inserir-ou-atualizar em uma operação atômica; use
  `DO NOTHING` quando a duplicata é aceitável.
- SQLSTATE e nome da constraint são a chave para transformar falha do banco
  em resposta de domínio.
- O handler HTTP traduz o resultado, mas quem conhece as regras é o
  repositório; a mensagem ao cliente nunca expõe detalhes do Postgres.

<LessonComplete
    moduleId="rust-middle-module-4"
    lessonId="5-upserts-erros"
/>

No [laboratório](./6-laboratorio.md) opcional você junta pool, migrations,
queries verificadas, transação e mapeamento de erros no `catalogo-api`.
