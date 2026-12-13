---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: validação no `catalogo-core`

<div className="row">
<div className="col">

**Objetivo:** criar as macros `validar_campos!` e `validar_ou_erro!` no
`catalogo-core`, acumular **todas** as violações de um cadastro de produto e
devolver uma mensagem única para a borda HTTP.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 3;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, manipulando etiquetas e formulários de validação de produtos."
    caption="Quatro abas, cada uma trocando uma peça da validação."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Fundamentos de macro_rules!](./1-macro-rules.md): braços e fragmentos;
- [Repetição e higiene](./2-repeticao-higiene.md): `$( ... ),+` e `$crate`;
- [Exportação e manutenção](./3-exportacao-manutencao.md): `#[macro_export]`.

As abas são cumulativas: a solução de uma é o ponto de partida da próxima. Em
todas, a saída é determinística e o programa não depende de tempo, rede ou
aleatoriedade. Para rodar localmente, `cargo new validacao` e cole o passo em
`src/main.rs`; o Tokio e o `serde` não são necessários aqui.

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-intermediario-modulo-3" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Uma macro" default>

  **Tarefas:**

  1. Troque a função `obrigatorio` por uma macro
     `obrigatorio!("campo", valor)`.
  2. Use `$campo:literal` para nomear o campo na mensagem e `$valor:expr` para
     aceitar qualquer expressão com `trim`.
  3. Mantenha a saída idêntica: o objetivo é refatorar sem mudar comportamento.

  **Dica:** a macro devolve `Result<String, String>`; dentro dela, `$valor.trim()`
  é expandido no local da chamada, então qualquer `&str` ou `&String` serve.

  <InteractiveCodeSnippet
      src="code/mod13/lab/passo-1-macro.rs"
      allowExecute={true}
      allowEdit={true} />

  **Saída esperada:**

  ```text
  erro: sku: campo obrigatorio
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod13/lab/passo-1-macro-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>
  </TabItem>

  <TabItem value="passo-2" label="2 · Repetição">

  **Tarefas:**

  1. Crie `validar_campos!` com um único braço e repetição `$( ... ),+`.
  2. Receba pares `"campo" => valor` e devolva `Vec<String>` com **todos** os
     erros, em vez de parar no primeiro.
  3. Aceite vírgula final com `$(,)?`.

  **Dica:** o `Vec` de erros é criado fora da repetição e preenchido dentro
  dela. Se você mover o `let mut erros` para dentro do `$( ... )+`, cada
  iteração cria um vetor novo e só o último sobrevive.

  <InteractiveCodeSnippet
      src="code/mod13/lab/passo-2-repeticao.rs"
      allowExecute={true}
      allowEdit={true} />

  **Saída esperada:**

  ```text
  erro: sku: campo obrigatorio
  erro: nome: campo obrigatorio
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod13/lab/passo-2-repeticao-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>
  </TabItem>

  <TabItem value="passo-3" label="3 · Exportação">

  **Tarefas:**

  1. Mova `validar_campos!` para um `mod dominio` e marque com
     `#[macro_export]`.
  2. Crie `validar_ou_erro!` que chama `$crate::validar_campos!` e devolve
     `Result<(), String>`, juntando os erros com `join("; ")`.
  3. Troque a impressão linha a linha por uma única mensagem `400: ...`.

  **Dica:** `#[macro_export]` publica a macro na **raiz** do crate, não dentro
  de `dominio`. Por isso a chamada é `crate::validar_campos!` (ou
  `$crate::validar_campos!` de dentro de outra macro).

  <InteractiveCodeSnippet
      src="code/mod13/lab/passo-3-exportacao.rs"
      allowExecute={true}
      allowEdit={true} />

  **Saída esperada:**

  ```text
  400: sku: campo obrigatorio; nome: campo obrigatorio
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod13/lab/passo-3-exportacao-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>
  </TabItem>

  <TabItem value="passo-4" label="4 · Borda HTTP">

  **Tarefas:**

  1. Escreva `criar_produto(sku, nome, preco_centavos)` devolvendo
     `Result<Produto, (u16, String)>`.
  2. Use `validar_ou_erro!` e mapeie campo vazio para `400`.
  3. Valide o preço entre `1` e `9_999_999` e mapeie o fora de faixa para `422`.
  4. Imprima status e mensagem dos três casos de teste.

  **Dica:** `map_err(|erro| (400, erro))?` converte o `Err(String)` no par que
  o handler devolve. Não repita as regras no handler: ele só traduz o
  `Result` em resposta HTTP.

  <InteractiveCodeSnippet
      src="code/mod13/lab/passo-4-http.rs"
      allowExecute={true}
      allowEdit={true} />

  **Saída esperada:**

  ```text
  400: sku: campo obrigatorio
  422: preco fora da faixa: 0
  201: SKU-001 / Camiseta / 4990 centavos
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod13/lab/passo-4-http-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>
  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] cada passo compila e roda no Playground sem warnings;
- [ ] a saída é **exatamente** a esperada da aba, em execuções repetidas;
- [ ] `obrigatorio!` usa `$campo:literal` e `$valor:expr`;
- [ ] `validar_campos!` acumula todos os erros, não apenas o primeiro;
- [ ] `validar_ou_erro!` usa `$crate::` para achar a outra macro;
- [ ] o `Vec` de erros é criado fora da repetição;
- [ ] `criar_produto` distingue `400` de `422`.

## Erros comuns

| Sintoma | Causa provável | Correção |
| --- | --- | --- |
| Só o primeiro erro aparece | parou no primeiro `Err` | acumule em `Vec` |
| `Vec` sempre com um item | `let` dentro da repetição | inicialize fora do `$( ... )` |
| `macro not found` em `dominio` | exportação coloca na raiz | `crate::` |
| Vírgula final não compila | falta `$(,)?` | adicione o grupo opcional |
| `trim` não encontrado | fragmento casou tipo sem o método | receba `expr` e documente o requisito |
| Erro apontando tokens gerados | mensagem da expansão | simplifique o braço |

## Aplicando no `catalogo-api`

No serviço, o handler só converte o `Result` em resposta:

```rust showLineNumbers
use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;

#[derive(Deserialize)]
struct NovoProduto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

async fn criar_produto(Json(entrada): Json<NovoProduto>) -> impl IntoResponse {
    // `Produto` do `catalogo-core` deriva `Serialize`.
    match catalogo_core::criar_produto(entrada.sku, entrada.nome, entrada.preco_centavos) {
        Ok(produto) => (StatusCode::CREATED, Json(produto)).into_response(),
        Err((status, mensagem)) => (
            StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST),
            mensagem,
        )
            .into_response(),
    }
}
```

A macro mora no `catalogo-core`, junto das regras; a API não repete validação.
É a diferença entre eliminar boilerplate e esconder regra de negócio.

## Desafio extra (opcional)

1. Acrescente `validar_campos_opcional!`, que ignora campos `None` e valida só
   os presentes.
2. Faça `obrigatorio!` devolver o valor já com `trim` em vez de `String` crua,
   mantendo os testes.
3. Reescreva `validar_campos!` como função genérica que recebe
   `&[(&str, &str)]`. Compare legibilidade e mensagem de erro com a versão
   macro e decida qual fica no `catalogo-core`.

<LessonComplete
    moduleId="rust-middle-module-3"
    lessonId="6-laboratorio"
/>

Siga para a [conclusão](./7-conclusao.md), faça o quiz e gere seu certificado.
