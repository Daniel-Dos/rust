---
sidebar_position: 4
sidebar_label: 4. Transações, isolamento e RETURNING
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Transações, isolamento e `RETURNING`

## Objetivo

- agrupar operações com `begin`, `commit` e rollback automático no drop;
- evitar segunda viagem ao banco com `RETURNING`;
- escolher o nível de isolamento e tratar conflitos de serialização.

<LessonFigure
    name="match"
    alt="Ferris segurando um par de peças que se encaixam, representando um pedido e a baixa de estoque confirmados juntos."
    caption="Ou as duas mudanças valem, ou nenhuma delas fica no banco."
    size="small"
    align="right"
/>

Criar um pedido envolve duas escritas: baixar o estoque do produto e inserir a
linha em `pedidos`. Se a API cair entre as duas, o estoque fica baixado sem
pedido; se a segunda falhar, o estoque vazou. Uma transação transforma as duas
escritas em uma unidade atômica.

## `begin`, `commit` e rollback no drop

`pool.begin().await?` adquire uma conexão do pool e abre uma transação. Tudo
que recebe `&mut *tx` como executor roda dentro dela. `tx.commit().await?`
confirma. Se o `tx` sair de escopo sem commit, o `Drop` executa `ROLLBACK`.

Esse detalhe do `Drop` é o que torna o `?` seguro: em qualquer erro anterior
ao commit, a função retorna, o `tx` é descartado e o banco desfaz o que foi
feito. Não é preciso um `if erro { rollback() }` manual.

## `RETURNING` e `UPDATE` condicional

<InteractiveCodeSnippet
    src="code/mod14/transacao-estoque.rs"
    allowExecute={false}
    allowEdit={false} />

Partindo dos produtos de exemplo (estoque 10, 5 e 0), a saída é:

```text
ok: pedido 1, estoque restante 7
erro: estoque insuficiente para SKU-003
pedidos de SKU-003: 0
```

Dois padrões aparecem juntos:

- **`UPDATE` condicional:** `WHERE sku = $2 AND estoque >= $1` já falha quando
  não há estoque. O `RETURNING estoque` devolve o valor atualizado na mesma
  viagem; se nenhuma linha casou, `fetch_optional` devolve `None`.
- **`INSERT ... RETURNING id`:** o banco gera a chave identity e devolve o
  valor sem precisar de um segundo `SELECT lastval()`.

O teste com `SKU-003` mostra o rollback funcionando: o `UPDATE` não alterou
nada, o `?`/`bail!` encerrou antes do `INSERT`, e a contagem de pedidos daquele
SKU continua zero.

## `FOR UPDATE`: travar a linha até o commit

O `UPDATE` condicional resolve o caso de uma linha só. Quando é preciso ler,
decidir em Rust e depois escrever, a linha pode mudar entre a leitura e a
escrita. `SELECT ... FOR UPDATE` adquire um lock de linha até o fim da
transação; outra transação que tente o mesmo `FOR UPDATE` espera (ou falha
com `NOWAIT`).

```rust showLineNumbers
// Dentro de uma transação já iniciada:
let estoque: Option<i32> = sqlx::query_scalar!(
    "SELECT estoque FROM produtos WHERE sku = $1 FOR UPDATE",
    sku
)
.fetch_optional(&mut *tx)
.await?;
```

Regras práticas para não criar deadlock (`40P01`):

- adquira locks sempre na mesma ordem (por exemplo, SKUs em ordem alfabética);
- mantenha a transação curta e nunca faça chamada HTTP dentro dela;
- em filas de trabalho, `FOR UPDATE SKIP LOCKED` deixa cada worker pegar uma
  linha livre sem esperar pelas outras.

## Níveis de isolamento

O Postgres roda em `READ COMMITTED` por padrão. O nível define quais
anomalias de concorrência podem aparecer entre duas transações:

| Nível | Dirty read | Non-repeatable read | Phantom | Write skew |
| --- | --- | --- | --- | --- |
| `READ COMMITTED` | não | possível | possível | possível |
| `REPEATABLE READ` | não | não | não (no Postgres) | possível |
| `SERIALIZABLE` | não | não | não | não |

No Postgres, `READ UNCOMMITTED` se comporta como `READ COMMITTED`. Em
`REPEATABLE READ`, a transação vê um snapshot fixo tirado na primeira
consulta; em `SERIALIZABLE`, o banco usa SSI para detectar conflitos que
quebrariam a serialidade, incluindo write skew, e aborta uma das transações
com SQLSTATE `40001` (`serialization_failure`).

Para escolher o nível, use `begin_with` com o comando `BEGIN` completo:

<InteractiveCodeSnippet
    src="code/mod14/isolamento-serializavel.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
nivel: serializable
SKU-002: 5 em estoque
```

Se usar `SET TRANSACTION ISOLATION LEVEL SERIALIZABLE` sem `BEGIN`, não há
transação aberta. O `begin_with` substitui o `BEGIN` padrão pelo comando
informado, então o comando precisa iniciar a transação: `BEGIN ISOLATION
LEVEL SERIALIZABLE`.

### Tratando `40001`: retry da transação inteira

Um abort de serialização não significa bug no código: significa que outra
transação venceu a corrida. O tratamento é repetir **a transação inteira**,
com um limite de tentativas (por exemplo, três) e um pequeno backoff. Nunca
repita só a query que falhou: o snapshot e as decisões anteriores precisam ser
refeitos. O mesmo vale para deadlock (`40P01`).

```rust showLineNumbers
fn conflito_de_concorrencia(erro: &sqlx::Error) -> bool {
    matches!(
        erro.as_database_error().and_then(|db| db.code()).as_deref(),
        Some("40001") | Some("40P01")
    )
}
```

Use `conflito_de_concorrencia(&erro)` para decidir se tenta de novo; qualquer
outro erro sobe como falha normal.

### Rollback parcial com `SAVEPOINT`

Dentro de uma transação, um `SAVEPOINT nome` marca um ponto de retorno.
`ROLLBACK TO SAVEPOINT nome` desfaz só o que veio depois dele, mantendo o
resto da transação viva. É útil em importações em lote: uma linha inválida
não precisa abortar o lote inteiro. Use com moderação; na maioria dos casos,
uma transação por operação já resolve.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `current transaction is aborted` | erro SQL capturado e ignorado sem rollback | trate o erro ou use `SAVEPOINT` |
| dados sumiram após a função retornar | faltou `tx.commit().await?` | commite antes de sair do escopo |
| `could not serialize access` (`40001`) | conflito em `REPEATABLE READ` ou `SERIALIZABLE` | repita a transação inteira com limite |
| `deadlock detected` (`40P01`) | locks em ordem diferente | ordene os locks e encurte a transação |
| pool esgotado com o banco ocioso | chamada externa dentro da transação | mova a chamada para fora do `tx` |
| `FOR UPDATE cannot be applied to the nullable side` | lock em lado externo de `OUTER JOIN` | trave a tabela principal ou reescreva a consulta |

## Resumo

- `begin`/`commit` agrupam escritas; o drop sem commit faz rollback.
- `RETURNING` devolve valores gerados pelo banco na mesma viagem.
- `FOR UPDATE` trava a linha; cuide da ordem dos locks para evitar deadlock.
- `SERIALIZABLE` evita anomalias, mas cobra retry em `40001`; repita a
  transação inteira, não apenas a query.

<LessonComplete
    moduleId="rust-middle-module-4"
    lessonId="4-transacoes-isolamento"
/>

Falta transformar erros do banco em respostas HTTP úteis sem vazar detalhes:
[Upserts, constraints e erros](./5-upserts-erros.md).
