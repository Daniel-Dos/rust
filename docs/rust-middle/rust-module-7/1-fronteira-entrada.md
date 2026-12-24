---
sidebar_position: 1
sidebar_label: 1. Fronteira de entrada
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Validação e menor privilégio

## Objetivo

- tratar o corpo HTTP como dado não confiável até passar por validação;
- validar formato e regra em um DTO, devolvendo erros agregados;
- impedir SQL dinâmico inseguro com binds e allowlist de ordenação;
- limitar o tamanho do corpo aceito pelo `axum`;
- conectar a aplicação ao Postgres com um role sem DDL.

<LessonFigure
    name="seguranca"
    alt="Ferris validando uma requisição na entrada de um portão antes que ela chegue ao banco de dados."
    caption="A fronteira de entrada é o primeiro lugar para rejeitar dados inválidos."
    size="small"
    align="right"
/>

Um cliente pode enviar campo faltando, texto gigante, número negativo, JSON
com chave desconhecida ou uma string maliciosa dentro de um parâmetro de
ordenação. O servidor não deve tentar adivinhar a intenção: ele valida, rejeita
cedo e responde com erro claro, sem detalhes internos. Depois da validação, o
banco ainda precisa ser acessado com privilégios mínimos, porque um erro em
outra camada não pode virar acesso total ao banco.

## Validação na fronteira

Separe o tipo que chega pela rede do tipo que o domínio aceita. O DTO pode
falhar na desserialização (`400` ou `422` no `axum`) e, depois, na validação de
regra:

- `serde` cuida do formato: campo obrigatório, tipo, `rename_all = "camelCase"`.
  Com `#[serde(deny_unknown_fields)]`, chaves desconhecidas viram erro em vez
  de serem ignoradas;
- a validação de regra cobre limites de tamanho, caracteres permitidos e faixas
  numéricas. Conte caracteres com `chars().count()` quando o limite for de
  texto para pessoas; para identificadores ASCII, `len()` em bytes coincide
  com o número de caracteres;
- acumule todos os erros em um `Vec` para devolver tudo de uma vez em `422`, em
  vez de obrigar o cliente a corrigir um campo por requisição;
- mensagens de erro são para o cliente, não para o operador. Não inclua SQL,
  caminho de arquivo, nome de tabela ou `Debug` de structs internas.

O `axum` já limita corpos de `Bytes`, `String`, `Json` e `Form` a 2 MiB por
padrão via `DefaultBodyLimit`. Para uma API de catálogo, reduza o limite nas
rotas de escrita com `DefaultBodyLimit::max(64 * 1024)` em vez de desligá-lo.

## SQL parametrizado e allowlist

Valores nunca entram no texto da query. Use binds (`$1`, `$2`) com `sqlx`:

```rust showLineNumbers
sqlx::query("SELECT sku, nome FROM produtos WHERE sku = $1")
    .bind(&sku)
    .fetch_optional(&pool)
    .await?;
```

O que **não pode** ser bind são identificadores, nomes de coluna e direção de
ordenação (`ORDER BY`, `ASC`/`DESC`). A solução é receber o texto externo,
converter em um enum fechado e só então obter um fragmento fixo:

<InteractiveCodeSnippet
    src="code/mod17/entrada-validada.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
produto valido: SKU-100 | Teclado | 12990 centavos | estoque 12
erros: 4
- sku aceita apenas A-Z, 0-9 e hifen
- nome excede 80 caracteres
- preco deve ser maior que zero
- estoque nao pode ser negativo
ordenacao rejeitada: ordenacao invalida: "preco; DROP TABLE produtos"
consulta: SELECT sku, nome FROM produtos ORDER BY preco_centavos ASC LIMIT $1 OFFSET $2
```

O trecho importante é `Ordenacao::sql`: ele devolve apenas literais fixos. O
valor `preco; DROP TABLE produtos` nunca chega ao formatador da query, porque
`FromStr` recusa antes. Os limites (`$1`, `$2`) continuam como binds.

## Menor privilégio no banco

Separar o role que migra o schema do role que atende requisições reduz o
impacto de um erro de validação ou de uma injeção:

| Role | Uso | Permissões |
| --- | --- | --- |
| dono/migrador | `sqlx migrate` no deploy | DDL no schema, alteração de tabelas |
| `lab_app` | runtime da API | `CONNECT`, `USAGE` no schema, `SELECT/INSERT/UPDATE/DELETE` nas tabelas necessárias |
| leitura (opcional) | relatórios | apenas `SELECT` em views ou tabelas específicas |

No Postgres, conceder `USAGE` no schema não concede DDL; o `CREATE TABLE` só
funciona se o role tiver `CREATE` no schema ou for dono. O passo 1 do
laboratório comprova isso: `lab_app` insere em `lab_seg.produtos` e recebe o
SQLSTATE `42501` ao tentar criar uma tabela.

```mermaid
flowchart LR
    subgraph Confiavel["Zona confiavel"]
        A["axum"] -->|"DTO validado"| D["Dominio"]
        D -->|"binds $1, $2"| P[("Postgres")]
    end
    U["Cliente externo"] -->|"HTTPS"| A
    U -.->|"400/422"| A
    M["Role migrador"] -.->|"DDL apenas no deploy"| P
    D -.->|"role app: sem DDL"| P
```

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `ORDER BY` montado com texto do cliente | identificador não pode ser bind | converta em enum com allowlist e devolva literal fixo |
| query interpola `WHERE nome = '{nome}'` | concatenação de string | use bind `$1` |
| limite de 80 bytes aceita cortes estranhos | validação com `len()` em texto UTF-8 | use `chars().count()` |
| corpo grande derruba a API | `Json` aceita até 2 MiB por padrão | reduza com `DefaultBodyLimit::max(...)` |
| app consegue `DROP TABLE` | role da aplicação é dono do schema | separe migrador e runtime e revogue DDL |
| erro interno aparece na resposta | `Debug` do erro enviado ao cliente | mapeie para mensagem genérica e registre o detalhe no log |

## Resumo

- Valide na fronteira com DTO e regras explícitas; agregue erros em `422`.
- Valores vão em binds; ordenação e direção vêm de um enum com allowlist.
- Reduza o limite de corpo quando o endpoint não precisa de 2 MiB.
- O role da aplicação não deve ser dono do schema nem ter DDL.

<LessonComplete
    moduleId="rust-middle-module-7"
    lessonId="1-fronteira-entrada"
/>

A entrada está validada. O próximo passo é não vazar segredos e controlar o
que o navegador pode fazer com a API: [Segredos, headers e
CORS](./2-segredos-headers-cors.md).
