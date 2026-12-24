---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: arquitetura em camadas no `catalogo-api`

<div className="row">
<div className="col">

**Objetivo:** reorganizar o núcleo do `catalogo-api` em quatro etapas
cumulativas: domínio validado, DTO com `serde`, configuração tipada e
composition root com repositório injetado.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, montando peças de um serviço em camadas sobre uma bancada."
    caption="Quatro etapas executáveis no Playground, do domínio à composição."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Camadas e domínio puro](./1-camadas-dominio.md): tipos, invariantes e
  validação acumulada;
- [Composition root](./2-composition-root.md): porta, adapter e injeção;
- [`serde` avançado](./3-serde-avancado.md): `rename_all`, `alias`,
  `deny_unknown_fields`;
- [Configuração tipada](./4-configuracao-tipada.md): precedência e segredo
  mascarado;
- [Erros por camada](./5-erros-por-camada.md): status e mensagem sem vazar
  causa interna.

Todos os passos rodam no Rust Playground: usam apenas `std`, `serde` e
`serde_json`, sem Tokio, `axum`, `sqlx` ou `config`. Para rodar localmente,
crie uma crate com:

```toml showLineNumbers
[package]
name = "mod5-lab"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

Cada aba é um programa completo e determinístico. O código inicial compila e
roda, mas ainda não atende às tarefas; a **saída esperada** é sempre a da
solução de referência. As abas são cumulativas: resolva na ordem.

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-intermediario-modulo-5" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Domínio puro" default>

  **Objetivo:** validar todos os campos de `NovoProduto` e devolver a lista
  completa de erros antes de criar um `Produto`.

  **Tarefas:**

  1. Substitua os retornos antecipados de `validar` por um `Vec<ErroValidacao>`
     que acumule todas as violações.
  2. Continue parando só quando não houver erros, devolvendo `Ok(())` ou
     `Err(erros)`.
  3. Mantenha `em_produto` chamando `validar()?` e convertendo apenas no caso
     feliz.
  4. Rode os dois casos e confira que o inválido mostra os três erros.

  **Dica:** declare `let mut erros = Vec::new();` no início, troque cada
  `return Err(vec![...])` por `erros.push(...)` e decida no fim com
  `if erros.is_empty() { Ok(()) } else { Err(erros) }`.

  <InteractiveCodeSnippet
      src="code/mod15/lab/passo-1-dominio.rs"
      allowExecute={true}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  produto: SKU-001 | Camiseta | 4990 centavos
  erros: 3
  - sku não pode ser vazio
  - nome não pode ser vazio
  - preço deve ser maior que zero
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod15/lab/passo-1-dominio-solucao.rs"
      allowExecute={true}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-2" label="2 · DTO e serde">

  **Objetivo:** separar o corpo JSON do domínio, aceitar o contrato
  `camelCase` (e o alias legado), rejeitar campos desconhecidos e responder em
  `camelCase`.

  **Tarefas:**

  1. Em `NovoProdutoDto`, anote `rename_all = "camelCase"` e
     `deny_unknown_fields`.
  2. Adicione `alias = "preco_centavos"` no campo `preco_centavos` para manter
     clientes antigos funcionando durante a migração.
  3. Em `ProdutoResposta`, anote `rename_all = "camelCase"` para que a saída
     use `precoCentavos`.
  4. Confira as quatro entradas: camelCase válido, alias legado, campo extra
     rejeitado e domínio inválido acumulando três erros.

  **Dica:** o `rename_all` vale para leitura e escrita; o `alias` só acrescenta
  um nome aceito na leitura, sem mudar o nome serializado. Campos extras só
  falham com `deny_unknown_fields`; sem ele, `"cor"` seria ignorado em silêncio.

  **Dica 2:** o erro de campo desconhecido lista os nomes esperados, incluindo
  o alias; leia a mensagem para confirmar que os dois nomes aparecem.

  <InteractiveCodeSnippet
      src="code/mod15/lab/passo-2-dto-serde.rs"
      allowExecute={true}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  ok: {"sku":"SKU-001","nome":"Camiseta","precoCentavos":4990}
  ok: {"sku":"SKU-002","nome":"Caneca","precoCentavos":2590}
  json inválido: unknown field `cor`, expected one of `sku`, `nome`, `precoCentavos`, `preco_centavos` at line 1 column 61
  inválido: sku não pode ser vazio; nome não pode ser vazio; preço deve ser maior que zero
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod15/lab/passo-2-dto-serde-solucao.rs"
      allowExecute={true}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-3" label="3 · Configuração tipada">

  **Objetivo:** montar a configuração em camadas (defaults, arquivo JSON e
  ambiente), validar tipos e mascarar o segredo no `Debug`.

  **Tarefas:**

  1. Comece o mapa com os defaults serializados de `ConfiguracaoApp` e
     sobrescreva com as chaves do arquivo JSON.
  2. Percorra o mapa de ambiente: só aceite chaves com prefixo `CATALOGO__`;
     remova o prefixo, converta para minúsculas e insira no mapa.
  3. Interprete números e booleanos do ambiente como valores tipados; strings
     continuam string. No fim, desserialize o mapa em `ConfiguracaoApp`.
  4. Troque `database_url: String` por `Segredo(String)` com `Debug` mascarado
     e adicione `deny_unknown_fields` para rejeitar `CATALOGO__MOEDA`.

  **Dica:** `serde_json::from_str::<serde_json::Value>("9090")` devolve um
  número; se a chamada falhar (por exemplo, uma URL), use
  `Value::String(valor.to_owned())`. Para os defaults, converta
  `ConfiguracaoApp::default()` com `serde_json::to_value` (derive `Serialize`
  na struct e em `Segredo`).

  **Dica 2:** com `deny_unknown_fields`, o erro de campo desconhecido aparece
  no `from_value` final, não no arquivo. O campo `database_url` não está no
  JSON nem no ambiente e vem do default.

  <InteractiveCodeSnippet
      src="code/mod15/lab/passo-3-config.rs"
      allowExecute={true}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  env valido: ambiente="producao" porta=9090 pool_max=10 database_url=Segredo(***)
  segredo carregado: true
  campo desconhecido: erro: unknown field `moeda`, expected one of `ambiente`, `porta`, `pool_max`, `database_url`
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod15/lab/passo-3-config-solucao.rs"
      allowExecute={true}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-4" label="4 · Composição">

  **Objetivo:** montar o grafo uma única vez e fazer o handler usar o serviço
  compartilhado, sem criar repositório por requisição.

  **Tarefas:**

  1. Faça `ServicoProdutos::new` receber `Arc<dyn ProdutoRepository>` e
     guardá-lo no campo `repo` (em vez de criar um `RepositorioMemoria` novo).
  2. Em `montar_app`, crie um único `RepositorioMemoria`, converta para
     `Arc<dyn ProdutoRepository>` e passe ao serviço.
  3. Em `criar_produto`, remova a criação local de `ServicoProdutos` e use
     `state.servico`.
  4. Confira: a segunda tentativa com `SKU-001` deve dar 409 e a listagem final
     deve conter `SKU-001` e `SKU-002`.

  **Dica:** o `Arc<dyn ProdutoRepository>` precisa de coerção explícita na
  variável (`let repo: Arc<dyn ProdutoRepository> = Arc::new(...)`) quando o
  tipo concreto é conhecido; dentro de `ServicoProdutos::new` o parâmetro já
  tem o tipo da trait.

  **Dica 2:** o handler devolve `(u16, String)` para simular status e corpo.
  Se o `SKU` duplicado ainda retorna 201, provavelmente cada requisição está
  usando um serviço/repositório diferente.

  <InteractiveCodeSnippet
      src="code/mod15/lab/passo-4-composicao.rs"
      allowExecute={true}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  config: porta=3000 pool_max=5
  criar SKU-001: 201 {"sku":"SKU-001","nome":"Camiseta","precoCentavos":4990}
  criar inválido: 422 {"status":422,"mensagem":"sku não pode ser vazio; nome não pode ser vazio; preço deve ser maior que zero"}
  criar duplicado: 409 {"status":409,"mensagem":"sku ja cadastrado"}
  criar SKU-002: 201 {"sku":"SKU-002","nome":"Caneca","precoCentavos":2590}
  lista: SKU-001, SKU-002
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod15/lab/passo-4-composicao-solucao.rs"
      allowExecute={true}
      allowEdit={false} />

  </details>
  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] cada passo compila sem warnings e roda sem intervenção;
- [ ] a saída é **exatamente** a esperada em execuções repetidas;
- [ ] o passo 1 mostra os três erros de uma vez;
- [ ] ao migrar, `Produto` no `catalogo-core` deixou de derivar `Serialize` e
      `ProdutoResposta` na API assumiu a serialização;
- [ ] o passo 2 aceita `preco_centavos` legado, rejeita `cor` e serializa em
      `camelCase`;
- [ ] o passo 3 mascara `database_url` e rejeita `CATALOGO__MOEDA`;
- [ ] o passo 4 faz o segundo `SKU-001` retornar 409 e lista os dois produtos;
- [ ] o domínio (`Produto`, `NovoProduto`, `ErroValidacao`) não depende de
      `serde` nem de infraestrutura;
- [ ] o handler não constrói repositório nem serviço.

## Erros comuns

| Sintoma | Causa provável | Correção |
| --- | --- | --- |
| só o primeiro erro aparece no passo 1 | `return Err(...)` no meio da validação | acumule em `Vec` e devolva no fim |
| `unknown field cor` não aparece | falta `deny_unknown_fields` | adicione no DTO de entrada |
| `preco_centavos` legado rejeitado | falta `alias` ou `rename_all` errado | use `rename_all = "camelCase"` + `alias` |
| saída ainda em `snake_case` | falta `rename_all` em `ProdutoResposta` | a resposta é outro tipo e precisa do atributo |
| configuração ignora ambiente | chave sem prefixo `CATALOGO__` ou sem `to_value` dos defaults | corrija o prefixo e a ordem das camadas |
| segredo aparece no `Debug` | `Debug` derivado em `String` | encapsule em `Segredo` com `Debug` manual |
| duplicado retorna 201 no passo 4 | serviço/repositório criado por requisição | injete um único repositório no composition root |
| `the trait bound ... not satisfied` no passo 4 | `Arc` concreto não coagiu para `dyn` | anote `let repo: Arc<dyn ProdutoRepository> = ...` |

## Aplicando no `catalogo-api`

No workspace real, o resultado do laboratório vira a seguinte organização:

```text
catalogo/
├── Cargo.toml
└── crates/
    ├── catalogo-core/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── dominio.rs      # Produto, NovoProduto, ErroValidacao
    │       └── porta.rs        # trait ProdutoRepository
    └── catalogo-api/
        ├── Cargo.toml
        └── src/
            ├── main.rs         # composition root
            ├── lib.rs
            ├── config.rs       # AppConfig, Segredo, carregar()
            ├── api.rs          # DTOs, handlers, ApiError e ProblemDetails
            ├── servico.rs      # ServicoProdutos, ErroAplicacao
            └── repo.rs         # PostgresProdutoRepository
```

Os DTOs com `serde` moram em `api.rs`; o domínio em `catalogo-core` não importa
`axum`, `sqlx` nem `serde`. A porta fica no núcleo (pode usar `async-trait` para
os métodos assíncronos) e o adapter Postgres implementa a porta em `repo.rs`.
`AppConfig::carregar()` e `Segredo` ficam em `config.rs`. O `main.rs` é o
composition root mostrado na [aula 2](./2-composition-root.md): lê a
configuração, cria o pool, o repositório, o serviço e o router.

Confira que o núcleo não puxou dependência de infraestrutura:

```bash showLineNumbers
# Deve imprimir "nucleo isolado": nenhuma linha com axum, sqlx ou tokio.
cargo tree -p catalogo-core \
  | grep -E 'axum|sqlx|tokio' \
  && echo 'acoplamento indevido' \
  || echo 'nucleo isolado'
```

Pontos de integração no `catalogo-api`:

1. `api.rs`: handlers recebem `State(state): State<AppState>` e
   `Json<NovoProdutoDto>`; devolvem `Result<(StatusCode, Json<ProdutoResposta>),
   ApiError>`. Erros de validação viram `ApiError::Validacao`; conflito do
   repositório vira `ApiError::Conflito`; falha interna vira
   `ApiError::Interno` com log.
2. `servico.rs`: converte DTO em domínio, chama `self.repo` e traduz
   `ErroRepositorio` para `ErroAplicacao`. Não conhece `axum`.
3. `repo.rs`: implementa `ProdutoRepository` com `sqlx` e traduz SQLSTATE
   (`23505` -> duplicado) para `ErroRepositorio`, como no Módulo 04.
4. `config.rs`: define `AppConfig`, `Segredo`, precedência de origens,
   allowlist de `CATALOGO__AMBIENTE` e `deny_unknown_fields`; `main.rs` é o
   único que chama `revelar()`.
5. `main.rs`: `AppConfig::carregar()?`, `PgPoolOptions`, adapter concreto,
   `ServicoProdutos::new`, `AppState`, `Router::with_state`.

Checklist da integração:

- [ ] `cargo tree -p catalogo-core` não lista `axum`, `sqlx`, `tokio` nem
      `serde`;
- [ ] os DTOs `Serialize`/`Deserialize` estão em `api.rs`, não no núcleo;
- [ ] `config/default.toml` e os arquivos por ambiente não contêm segredos
      reais, e `config/local.toml` está no `.gitignore`;
- [ ] `CATALOGO__AMBIENTE` escolhe `desenvolvimento`, `teste` ou `producao`
      por allowlist, e `config/local.toml` não é carregado em produção;
- [ ] `AppConfig` falha na subida quando `DATABASE_URL` falta ou tem tipo
      inválido;
- [ ] `ApiError::Interno` registra a causa no log e devolve `erro interno` no
      corpo;
- [ ] o handler de criação não menciona `PgPool`, `sqlx` nem `AppConfig`.

## Desafio extra (opcional)

1. Troque `RepositorioMemoria` por um fake que falha sempre e verifique que o
   handler devolve 500 genérico e registra a causa no log.
2. Adicione `#[serde(tag = "tipo", rename_all = "snake_case")]` a um enum de
   comandos (`CriarProduto`, `RemoverProduto`) e valide a entrada JSON com
   `deny_unknown_fields`.

<LessonComplete
    moduleId="rust-middle-module-5"
    lessonId="6-laboratorio"
/>

Siga para a [conclusão](./7-conclusao.md), faça o quiz e gere seu certificado.
