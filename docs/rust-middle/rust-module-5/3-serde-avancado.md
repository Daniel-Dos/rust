---
sidebar_position: 3
sidebar_label: 3. serde avançado
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# `serde` avançado

## Objetivo

- controlar nomes de campos com `rename_all`, `rename` e `alias`;
- compor respostas com `flatten` e omitir campos opcionais com
  `skip_serializing_if`;
- rejeitar campos desconhecidos na borda com `deny_unknown_fields`;
- validar e normalizar na desserialização com `try_from`;
- usar o mesmo tipo em JSON, TOML ou outro formato sem alterar o domínio.

<LessonFigure
    name="cargo"
    alt="Ferris carregando uma caixa de ferramentas de formatos, com etiquetas JSON e TOML saindo da caixa."
    caption="Os atributos descrevem o contrato; o formato é só o transporte."
    size="small"
    align="right"
/>

`serde` não é só `#[derive(Serialize, Deserialize)]`. É a camada onde o
contrato público do `catalogo-api` encontra os tipos internos. Renomear,
aceitar nomes legados, esconder campos vazios e validar durante a leitura evita
DTOs duplicados e mensagens genéricas.

## Renomes, aliases e campos opcionais

<InteractiveCodeSnippet
    src="code/mod15/serde-flatten.rs"
    allowExecute={true}
    allowEdit={false} />

Saída:

```text
NovoProdutoDto { sku: "SKU-001", nome: "Camiseta", preco_centavos: 4990, estoque: Some(10) }
{"sku":"SKU-001","nome":"Camiseta","precoCentavos":4990,"estoque":10}
{"itens":[{"sku":"SKU-001","nome":"Camiseta","precoCentavos":4990,"estoque":10}],"total":1}
erro: unknown field `cor`, expected one of `sku`, `nome`, `precoCentavos`, `preco_centavos`, `estoque` at line 1 column 59
```

O que cada atributo faz:

- `rename_all = "camelCase"` renomeia **todos** os campos na serialização e
  na desserialização. O campo Rust continua `preco_centavos`.
- `alias = "preco_centavos"` aceita o nome legado na leitura. A saída continua
  usando o nome atual. Use durante migração de clientes e remova depois.
- `default` preenche o campo quando ele falta no JSON; combinado com `Option`
  ou uma função, cobre campos opcionais.
- `skip_serializing_if = "Option::is_none"` omite o campo quando `None`; sem
  isso ele sairia como `null`.
- `deny_unknown_fields` transforma campo extra em erro. É a escolha certa para
  entrada de API: pega erro de digitação como `precoSentavos` em vez de ignorar.
- `flatten` embute os campos de `Pagina<T>` no objeto de `RespostaProdutos` sem
  criar um objeto aninhado. O corpo fica `{"itens":[...],"total":1,...}`.

Atenção a uma incompatibilidade documentada: `flatten` **não** funciona junto
com `deny_unknown_fields` no tipo que contém o campo achatado nem no próprio
campo. Quando precisar dos dois, valide o objeto externo manualmente ou troque
`flatten` por um campo aninhado.

## Validação na desserialização com `try_from`

<InteractiveCodeSnippet
    src="code/mod15/serde-try-from.rs"
    allowExecute={true}
    allowEdit={false} />

Saída:

```text
ok: SKU-123 | Camiseta | 4990
json: {"sku":"SKU-123","nome":"Camiseta","precoCentavos":4990}
erro: sku deve ter o formato SKU-NNN; nome não pode ser vazio; preço deve ser maior que zero
```

- `#[serde(try_from = "String")]` em `Sku` faz o derive desserializar um
  `String` e chamar `Sku::try_from`. O `Error` do `TryFrom` precisa implementar
  `Display`; a mensagem dele aparece no erro do `serde`.
- `#[serde(into = "String")]` faz o caminho inverso na serialização e exige
  `Clone` e `From<Sku> for String`.
- `#[serde(try_from = "NovoProdutoRaw")]` em `NovoProduto` valida o DTO
  inteiro de uma vez, acumulando os erros e devolvendo uma mensagem única.
  `NovoProdutoRaw` é interno: não aparece no domínio nem na API.

Assim o handler não precisa de uma função separada de validação: um JSON
inválido nem chega a virar DTO válido. O erro ainda é de contrato (400/422),
não um erro de negócio que precisa de banco.

## Um contrato, vários formatos

<InteractiveCodeSnippet
    src="code/mod15/serde-formatos.rs"
    allowExecute={false}
    allowEdit={false} />

Saída local:

```text
json:
{
  "database_url": "postgres://catalogo:catalogo@localhost:5432/catalogo",
  "pool_max": 5,
  "porta": 8080
}
toml:
database_url = "postgres://catalogo:catalogo@localhost:5432/catalogo"
pool_max = 5
porta = 8080

lido: ConfigServico { database_url: "postgres://db/catalogo", pool_max: 10, porta: 3000 }
```

`Serialize` e `Deserialize` não sabem se o transporte é JSON, TOML ou YAML. O
mesmo derive e os mesmos atributos valem para todos, mas alguns formatos têm
limitações (TOML não representa `null`, por exemplo). Por isso a escolha de
renomear para camelCase deve considerar o consumidor: um arquivo TOML costuma
preferir `snake_case`, enquanto uma API JSON usa `camelCase`. Se os dois
públicos existirem, use DTOs separados em vez de forçar um meio-termo.

### Enums com tag

Para enums de comando (por exemplo, `Criar` e `Remover`), `serde` oferece
representações diferentes. Prefira uma tag explícita, como
`#[serde(tag = "tipo", rename_all = "snake_case")]`, que gera
`{"tipo":"criar", ...}` e devolve erro apontando o campo. `untagged` tenta todas
as variantes em ordem, tem custo e costuma devolver apenas "data did not match
any variant", o que dificulta o diagnóstico.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `missing field precoCentavos` | cliente mandou `preco_centavos` ou vice-versa | alinhe `rename_all` e adicione `alias` na migração |
| `unknown field cor` | `deny_unknown_fields` ativo | remova o campo extra ou trate no contrato |
| erro ao combinar `flatten` com `deny_unknown_fields` | restrição do `serde` | escolha um dos dois ou valide manualmente |
| `the trait Display is not implemented` no `try_from` | tipo de erro sem `Display` | implemente `Display`/`thiserror::Error` no erro |
| `untagged` não diz qual variante falhou | erro genérico do formato | use tag interna ou adjacente e valide explicitamente |
| campo `None` aparece como `null` | falta `skip_serializing_if` | adicione o atributo ou aceite `null` no contrato |

## Resumo

- `rename_all`, `rename`, `alias`, `default` e `skip_serializing_if` ajustam o
  contrato sem mudar os nomes internos.
- `deny_unknown_fields` protege entradas de API; não combine com `flatten`.
- `try_from`/`into` validam e normalizam na fronteira; o erro precisa de
  `Display`.
- `serde` é independente de formato; decida renomes pensando no consumidor de
  cada formato e prefira enums com tag explícita.

<LessonComplete
    moduleId="rust-middle-module-5"
    lessonId="3-serde-avancado"
/>

O contrato está sob controle; agora tire a configuração e os segredos do
código: [Configuração tipada](./4-configuracao-tipada.md).
