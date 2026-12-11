---
sidebar_position: 3
sidebar_label: JSON, validação e erros
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# JSON, validação e erros HTTP

Uma API não devolve só dados: ela devolve um contrato. O cliente precisa saber
qual corpo enviar, o que significa cada status e como interpretar um erro. Nesta
aula você define esse contrato com `serde`, valida antes de persistir e
transforma falhas em respostas previsíveis.

## Objetivo

Ao final desta aula, você será capaz de:

- mapear nomes de campos com `#[serde(rename_all)]`;
- separar o DTO de entrada do tipo de domínio;
- validar campos e devolver todos os erros de uma vez;
- escolher entre 400, 404, 409, 415, 422 e 500;
- implementar `IntoResponse` para um erro da aplicação;
- responder erros no formato Problem Details (RFC 9457) sem vazar detalhes
  internos.

## `serde` no corpo

<InteractiveCodeSnippet
    src="code/mod10/serde-json.rs"
    allowExecute={true}
    allowEdit={true} />

Os atributos usados:

- `#[serde(rename_all = "camelCase")]` aceita `precoCentavos` no JSON e mantém
  `preco_centavos` no Rust.
- `#[serde(deny_unknown_fields)]` recusa campos desconhecidos. Isso pega erro de
  digitação do cliente, mas quebra quando o cliente começa a enviar um campo
  novo. Decida por contrato: estrito ou tolerante.
- `#[serde(skip_serializing_if = "Option::is_none")]` omite o campo quando ele é
  `None`; sem isso, o JSON traz `"descricao": null`.
- `#[serde(rename = "type")]` resolve a palavra reservada `type` no Problem
  Details.

O `axum` usa `serde_json` por baixo do `Json<T>`. Se o `Content-Type` não for
`application/json`, o extractor rejeita antes de chamar o handler.

Os `unwrap()` do exemplo são didáticos. No handler, uma falha de serialização ou
de parsing vira `JsonRejection` ou `ApiError`, não um panic.

## DTO não é domínio

Não use o mesmo tipo para o corpo HTTP e para o registro persistido. O DTO
`NovoItem` representa o que o cliente pode enviar. O tipo `Item` representa o
que já existe no banco, com `id` e campos calculados.

```rust showLineNumbers
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NovoItem {
    pub nome: String,
    pub preco_centavos: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: i64,
    pub nome: String,
    pub preco_centavos: i64,
}
```

Separar os tipos evita que o cliente envie `id` na criação e deixa você evoluir
a resposta sem quebrar a entrada.

## Validação

Valide no construtor ou em um método do domínio, não no handler. O handler
apenas converte o erro de validação em resposta HTTP.

```rust showLineNumbers
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErroValidacao {
    #[error("nome não pode ser vazio")]
    NomeVazio,
    #[error("nome deve ter no máximo 120 caracteres")]
    NomeLongo,
    #[error("preço deve ser maior que zero")]
    PrecoInvalido,
}

impl NovoItem {
    pub fn validar(&self) -> Result<(), Vec<ErroValidacao>> {
        let mut erros = Vec::new();
        if self.nome.trim().is_empty() {
            erros.push(ErroValidacao::NomeVazio);
        }
        if self.nome.trim().chars().count() > 120 {
            erros.push(ErroValidacao::NomeLongo);
        }
        if self.preco_centavos <= 0 {
            erros.push(ErroValidacao::PrecoInvalido);
        }
        if erros.is_empty() { Ok(()) } else { Err(erros) }
    }
}
```

Devolver `Vec<ErroValidacao>` permite que o cliente corrija tudo de uma vez, em
vez de descobrir um campo por requisição. O `chars().count()` conta caracteres,
não bytes, o que importa para acentos e emoji.

## Status codes

| Status | Quando usar |
| --- | --- |
| `200 OK` | leitura ou atualização com corpo |
| `201 Created` | criação; envie `Location` com a URL do recurso |
| `204 No Content` | sucesso sem corpo, como `DELETE` |
| `400 Bad Request` | JSON malformado, path ou query inválidos |
| `404 Not Found` | recurso inexistente |
| `409 Conflict` | violação de unicidade ou estado conflitante |
| `415 Unsupported Media Type` | `Content-Type` diferente de JSON |
| `422 Unprocessable Entity` | JSON válido, mas regra de negócio violada |
| `500 Internal Server Error` | falha inesperada; não exponha detalhes |
| `503 Service Unavailable` | dependência indisponível, como o pool esgotado |

A distinção entre 400 e 422 é uma convenção. O importante é ser consistente e
documentar. Neste curso: 400 para o corpo que nem é JSON válido, 422 para JSON
válido que não passa na validação.

O `axum` já aplica esses status nas rejeições do `Json`:

- `JsonSyntaxError`: 400;
- `JsonDataError`: 422;
- `MissingJsonContentType`: 415;
- falha ao ler bytes: o status do `BytesRejection`.

## `IntoResponse` e Problem Details

<InteractiveCodeSnippet
    src="code/mod10/axum-erros.rs"
    allowExecute={false}
    allowEdit={false} />

O formato Problem Details é definido na
[RFC 9457](https://www.rfc-editor.org/rfc/rfc9457). Os campos `type`, `title` e
`status` são os principais; `detail` e `instance` são opcionais. O
`Content-Type` precisa ser `application/problem+json`, e não `application/json`.

```json showLineNumbers
{
  "type": "https://lets-rust.dev/problems/422",
  "title": "Validação falhou",
  "status": 422,
  "detail": "nome não pode ser vazio; preço deve ser maior que zero"
}
```

Pontos de atenção:

- O erro de banco deve ser logado, mas a resposta 500 não pode conter SQL,
  credenciais ou stack trace.
- 409 pode vir de uma violação de unicidade (`is_unique_violation`) ou de uma
  regra explícita.
- 503 é melhor que 500 quando o pool esgotou ou o banco está fora.
- O handler pode devolver `Result<T, ApiError>`; o `?` converte
  `JsonRejection` e `sqlx::Error` se você implementar `From`.

## Erros comuns

| Erro | Consequência | Correção |
| --- | --- | --- |
| Devolver `String` com 200 em falha | cliente não detecta erro | use `StatusCode` e um corpo de erro |
| Usar 500 para validação | cliente não sabe corrigir | use 422 |
| Ignorar `JsonRejection` | resposta padrão em texto, fora do contrato | trate com `From` e `IntoResponse` |
| Expor `sqlx::Error` no corpo | vazamento de detalhes internos | logue e devolva mensagem genérica |
| `Option` sem `skip_serializing_if` | `null` em vez de campo ausente | ajuste o atributo |
| `deny_unknown_fields` sem pensar | cliente novo quebra | decida e documente o contrato |
| Content-Type errado | 415 antes do handler | envie `application/json` |

## Resumo

- `serde` mapeia nomes e controla campos opcionais e desconhecidos.
- DTO de entrada e tipo de domínio devem ser tipos diferentes.
- Valide no domínio e devolva todos os erros de uma vez.
- 400, 404, 409, 415, 422, 500 e 503 têm significados distintos.
- `IntoResponse` centraliza a tradução de erro para HTTP.
- Problem Details usa `application/problem+json` e evita vazar detalhes.

<LessonComplete
    moduleId="rust-basic-module-10"
    lessonId="3-json-validacao"
/>

Na próxima aula você troca o `HashMap` em memória por um banco SQLite:
[Banco de dados com `sqlx`](./4-sqlx-banco.md).
