---
sidebar_position: 2
sidebar_label: HTTP com axum
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# HTTP com `axum`

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

`axum` é uma biblioteca de HTTP construída sobre o `tower` e o `hyper`. Ela não
esconde o modelo de serviços: um `Router` é um serviço que recebe uma
requisição e devolve uma resposta. Handlers são funções async, extractors leem
a requisição e o tipo de retorno vira a resposta.

</div>
<div className="col col--5 text--center">

<LessonFigure
    name="axum"
    alt="Ferris de óculos diante de um servidor HTTP, cercado pelos nomes Tokio, Axum, async/await, tasks, concorrência e sqlx."
    caption="axum cuida do HTTP sobre o Tokio. Banco e sqlx entram na aula 4."
    size="small"
/>

</div>
</div>

## Objetivo

Ao final desta aula, você será capaz de:

- montar um `Router` com rotas por método e fallback;
- criar um `AppState` e explicar o que é clonado a cada requisição;
- usar `State` e `with_state` entendendo `Router<S>` e `Router<()>`;
- extrair path, query e body com os extractors corretos;
- respeitar a ordem dos extractors, deixando o body por último;
- adicionar middleware com `tower-http` e `from_fn`;
- reconhecer os erros mais comuns de roteamento e de tipos de handler.

## O mínimo

Um handler é uma função `async` que devolve algo que implementa `IntoResponse`.
Um `&'static str`, `StatusCode`, `Json<T>` e tuplas como
`(StatusCode, Json<T>)` já implementam esse trait.

<InteractiveCodeSnippet
    src="code/mod10/axum-hello.rs"
    allowExecute={false}
    allowEdit={false} />

`axum::serve` recebe um `TcpListener` do Tokio e o `Router`. Não existe um
`app.run()` separado: o servidor é o futuro que você coloca na `main`.

:::info[Como rodar os exemplos]
Os exemplos desta aula usam crates externas, então não rodam no Playground. Por
isso os blocos aparecem com `allowExecute={false}`. Crie um projeto local e
copie cada arquivo para `src/main.rs`:

```bash showLineNumbers
cargo new catalogo
cd catalogo
```

```toml showLineNumbers
# Cargo.toml
[package]
name = "catalogo"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow = "1.0"
axum = "0.8"
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1", features = ["full"] }

# necessário apenas na seção de fallback e middleware
tower-http = { version = "0.7", features = ["trace"] }
```

Copie cada arquivo `.rs` para `src/main.rs` e rode `cargo run`. As versões
exatas do curso estão no [laboratório](./7-laboratorio.md): `axum = "0.8.9"`,
`tokio = "1.54.1"`, `serde = "1.0.230"`.
:::

## Rotas

Um router é montado em chamadas encadeadas. Este é um recorte do exemplo que
aparece na íntegra mais adiante; os handlers ainda não estão definidos aqui:

```rust showLineNumbers
let app = Router::new()
    .route("/itens", get(listar).post(criar))
    .route("/itens/{id}", get(buscar).put(atualizar).delete(remover))
    .with_state(state);
```

- `get(listar).post(criar)` devolve um `MethodRouter`: o mesmo path atende
  métodos diferentes, cada um com seu handler.
- `/itens/{id}` usa chaves no path. No `axum` 0.8, a sintaxe antiga com
  dois-pontos (`/itens/:id`) entra em panic na construção do router.
- Rotas com o path repetido são mescladas; métodos repetidos no mesmo path
  entram em panic.
- `.with_state(state)` vem depois de todas as rotas. A próxima seção explica
  por quê.

## Estado compartilhado (`AppState`)

No `hello`, o handler não precisa de nada além do próprio código. No CRUD,
todos os handlers leem e escrevem o mesmo `HashMap`. Ele não pode ser uma
variável local: o handler é uma função que só recebe extractors, sem parâmetro
livre para dados compartilhados. A saída seria um `static` global, que funciona
mas esconde a dependência, atrapalha o teste e obriga todo valor a viver para
sempre. O `axum` resolve isso com um struct de estado que o router carrega e
entrega a cada handler:

<InteractiveCodeSnippet
    src="code/mod10/axum-estado.rs"
    allowExecute={false}
    allowEdit={false} />

### `#[derive(Clone)]` e `Arc`

`with_state` exige `Clone + Send + Sync + 'static`. `Clone` não é detalhe: **o
estado é clonado para cada requisição**, porque cada handler recebe um valor
próprio. O `#[derive(Clone)]` faz esse clone campo a campo.

Se o campo fosse um `HashMap<i64, Item>` direto, cada requisição copiaria o
mapa inteiro, o que é caro e inútil, já que todos querem ver o mesmo mapa.
Envolvendo em `Arc`, o clone passa a copiar só um ponteiro e um contador de
referências:

| Operação | Custo |
| --- | --- |
| `clone` do `AppState` | copia os campos, ou seja, os `Arc` |
| `clone` do `Arc` | incrementa um contador (barato) |
| `clone` do `HashMap` | copia todas as entradas (caro, e não acontece) |

Então a frase certa é: **o `AppState` é clonado; o `Arc` evita clonar o
conteúdo pesado**. Não é “derive `Clone` **ou** use `Arc`”. Você precisa do
`Clone`, e o `Arc` é o que torna o `Clone` barato. Se todos os campos já forem
baratos de clonar (números, `&'static str`, outros `Arc`), dá para dispensar o
`Arc` externo.

`Send + Sync + 'static` também não é opcional: o estado é compartilhado entre
threads do runtime. Um `Rc`, um `RefCell` ou um empréstimo com lifetime curto
não passam nesses bounds.

### O pattern `State(state): State<AppState>`

`State<S>` é uma tuple struct de um campo público (`pub struct State<S>(pub S)`).
O parâmetro do handler tem tipo `State<AppState>` e o pattern `State(state)`
desestrutura, entregando o `AppState` na variável `state`. Sem o pattern, você
teria o wrapper e acessaria `state.0`.

`State` implementa `FromRequestParts`: ele lê a requisição **sem consumir o
corpo**. Por isso pode vir antes de qualquer extractor que consome o corpo,
como `Json`, `Form`, `Bytes`. `Json` implementa `FromRequest` e precisa ser o
**último** parâmetro. Entre `State`, `Path` e `Query` a ordem é livre; a
convenção é deixar `State` primeiro para o leitor achar o estado rápido.

### Por que o estado tem `Arc<RwLock<...>>`

O `HashMap` precisa ser mutável (o `POST` insere) e compartilhado, então:
`Arc` para compartilhar e `RwLock` para permitir várias leituras simultâneas e
uma escrita por vez. `read()` e `write()` são `async` e devolvem um guard.

Por que `tokio::sync::RwLock` e não `std::sync::RwLock`? Pela mesma razão da
[aula 1](./1-async-tokio.md): o guard do `std` não é `Send`, então ele não pode
atravessar um `await`. Neste exemplo nenhum guard atravessa `await`. Com
`std::sync::RwLock`, o código compilaria. O lock do Tokio entra porque ele
permite segurar o guard durante um `await` (por exemplo, consultar o banco
dentro da seção crítica) sem quebrar o `Send` do future. O preço é que
`read()`/`write()` podem suspender a tarefa. Se a seção crítica é só memória,
como aqui, o lock do `std` é mais simples e mais rápido; segure o guard pelo
menor tempo possível nos dois casos.

### `with_state` e `Router<S>`

O tipo do router carrega o estado que ainda falta:

- `Router<AppState>` significa “um router que ainda **precisa** de um
  `AppState`”. É o que você tem depois de registrar handlers que pedem
  `State<AppState>`.
- `Router<()>` significa “não falta estado”. É o único formato aceito por
  `axum::serve` (e por `.into_make_service()`).

`Router::new()` começa sem estado definido; o compilador infere `S` a partir dos
handlers. `.with_state(state)` fornece o valor e devolve `Router<()>`. Por isso,
ele vem depois de todas as rotas. Chamar antes inverte a ordem e produz um
router que ainda espera estado, com erro só na hora de servir (mensagem
resumida):

```text
error[E0277]: the trait bound `for<'a> Router<AppState>:
              tower_service::Service<IncomingStream<'a, TcpListener>>` is not satisfied
```

Em código maior, o padrão é uma função que monta as rotas e devolve
`Router<AppState>`, chamando `.with_state(...)` só na `main`, depois de juntar
os routers com `merge`/`nest`.

:::info[Subestados com `FromRef` e dados por requisição com `Extension`]
Quando um handler precisa só de parte do estado (por exemplo, apenas o pool),
você pode extrair um subestado: `State<MeuPool>` com
`impl FromRef<AppState> for MeuPool`, ou `#[derive(FromRef)]`, que, como
`#[axum::debug_handler]`, exige a feature `macros` do `axum`.

Já `Extension<T>` serve para dados **por requisição**, inseridos por middleware
(usuário autenticado, request id). A diferença: `State` é global e checado em
compilação; `Extension` é dinâmico e falha em runtime se ninguém inseriu o
valor. Prefira `State` quando o dado é global.
:::

## `POST` e o extractor `Json`

O próximo estágio adiciona a criação via JSON. Substitua o `src/main.rs` pelo
arquivo abaixo:

<InteractiveCodeSnippet
    src="code/mod10/axum-criar.rs"
    allowExecute={false}
    allowEdit={false} />

O mesmo `Json<T>` aparece dos dois lados do handler:

- **como extractor**, `Json<NovoItem>` desserializa o corpo. Ele exige
  `Content-Type: application/json`, consome o corpo e por isso é o último
  parâmetro. `NovoItem` precisa de `Deserialize`.
- **como resposta**, `Json<Item>` serializa o valor e define
  `Content-Type: application/json`. `Item` precisa de `Serialize`.

`(StatusCode, Json<Item>)` é uma tupla que implementa `IntoResponse`: o status
vem primeiro e o corpo depois. Devolver `200` com o item criado também
funcionaria, mas `201 Created` comunica o que aconteceu.

Repare em três detalhes do arquivo:

- `Item` deriva `Serialize`, não `Deserialize`: ele só sai como resposta.
  `NovoItem` é o contrário: é o contrato de entrada, sem `id`.
- `#[serde(rename_all = "camelCase")]` faz o JSON usar `precoCentavos`
  enquanto o Rust usa `preco_centavos`. Sem isso, o `curl` do laboratório não
  casaria com o campo.
- `proximo_id` é um `Arc<AtomicI64>`: gerar id não precisa do `RwLock`, porque
  `fetch_add` é atômico e devolve o valor anterior. `Ordering::Relaxed` basta:
  só precisamos que cada chamada devolva um número diferente, não uma ordem
  global entre threads. O `Arc` existe porque o `AppState` é clonado; sem ele,
  o contador não seria compartilhado entre as cópias.

## O CRUD completo

O último estágio acrescenta `Path`, `Query`, `PUT` e `DELETE`:

<InteractiveCodeSnippet
    src="code/mod10/axum-crud.rs"
    allowExecute={false}
    allowEdit={false} />

O que mudou:

- `Path<i64>` extrai o `{id}` do path já convertido. Se o segmento não for um
  `i64`, o `axum` responde `400` antes de chamar o handler.
- `Result<Json<Item>, StatusCode>` é a resposta: `Result<T, E>` implementa
  `IntoResponse` quando os dois lados implementam. O `Ok` vira `200` com JSON;
  o `Err` vira o status cru, sem corpo. `buscar` usa `.ok_or(...)` para
  transformar a ausência em `404`.
- `remover` devolve `StatusCode` direto: `204 No Content` quando apagou,
  `404` quando o id não existia. `StatusCode` sozinho já é uma resposta.
- `Query<Limite>` desserializa a query string. `Option<usize>` aceita o campo
  ausente e devolve `None` sem precisar de `#[serde(default)]`: o serde trata
  `Option` assim por padrão. Só `limite` aqui; `offset` fica no desafio do
  laboratório.
- `.route("/itens/{id}", get(buscar).put(atualizar).delete(remover))` cobre os
  três métodos do mesmo recurso.

O handler continua fino: recebe a entrada, conversa com o estado e monta a
resposta. Ele não monta SQL. Na [aula 4](./4-sqlx-banco.md), o `HashMap` vira
um repositório com `sqlx` e o handler passa a chamar esse repositório; as
rotas e os tipos de resposta permanecem iguais.

Para conferir o comportamento:

```bash showLineNumbers
curl -i -X POST http://127.0.0.1:3000/itens \
  -H 'content-type: application/json' \
  -d '{"nome":"Caneta","precoCentavos":250}'
curl -i http://127.0.0.1:3000/itens
curl -i http://127.0.0.1:3000/itens/1
curl -i -X PUT http://127.0.0.1:3000/itens/1 \
  -H 'content-type: application/json' \
  -d '{"nome":"Caneta azul","precoCentavos":300}'
curl -i -X DELETE http://127.0.0.1:3000/itens/1
```

O `POST` responde `201` e devolve o item com o `id` gerado:

```text
{"id":1,"nome":"Caneta","precoCentavos":250}
```

### Extractors

| Extractor | Lê | Exemplo |
| --- | --- | --- |
| `Path<T>` | segmentos do path | `/itens/{id}` |
| `Query<T>` | query string | `?limite=10` |
| `State<T>` | estado do router | `AppState`, pool |
| `Json<T>` | corpo JSON | `POST /itens` |
| `HeaderMap` | cabeçalhos | `Authorization` |
| `Extension<T>` | extensões da requisição | valores inseridos por middleware |

O corpo só pode ser consumido uma vez. Por isso, no máximo **um** extractor de
body pode aparecer, e ele deve ser o último parâmetro do handler. Os demais
extractors leem partes independentes e podem vir em qualquer ordem antes dele.

## `fallback` e middleware

Este exemplo reúne `fallback`, `TraceLayer` e um middleware próprio. Ele roda
sozinho. Copie para `src/main.rs`:

<InteractiveCodeSnippet
    src="code/mod10/axum-middleware.rs"
    allowExecute={false}
    allowEdit={false} />

`fallback` responde quando nenhuma rota casa. Sem ele, o `axum` devolve `404`
com corpo vazio. O handler de fallback é um handler comum: pode receber
extractors e devolver qualquer `IntoResponse`.

Middleware no `axum` é um `tower::Layer`. O `tower-http` traz peças prontas,
como `TraceLayer` (feature `trace`), `CompressionLayer` e as camadas de request
id usadas na [aula 5](./5-observabilidade.md). Para lógica própria,
`axum::middleware::from_fn` recebe `async fn(Request, Next) -> Response`: você
chama `next.run(req).await` e devolve a resposta.

Detalhes que costumam morder:

- **Ordem**: em `Router::new().layer(a).layer(b)`, `b` é a camada mais externa.
  Ela vê a requisição antes e a resposta depois de `a`. Se um middleware lê o
  request id gerado por outro, ele precisa estar por fora.
- **Momento**: `.layer` só se aplica às rotas **já adicionadas**. Rotas
  registradas depois dele não recebem o middleware. Adicione rotas primeiro,
  chame `.layer` por último. (No exemplo, o `fallback` também passa pela
  camada.)
- **`route_layer`**: igual a `layer`, mas só roda quando a requisição casa com
  uma rota. É o que você quer para autorização, que não deve transformar um
  `404` em `401`. Ele entra em panic se nenhuma rota foi declarada antes.
- **Várias camadas**: com três ou mais, `tower::ServiceBuilder` mantém a ordem
  legível em vez de uma pilha de `.layer(...)`.

O `println!` do exemplo mede o tempo no `stdout`. Em produção o log de
requisição é o `TraceLayer` com `tracing`, configurado na
[aula 5](./5-observabilidade.md); o `from_fn` fica para o que é específico da
sua aplicação.

## Erros comuns

| Erro | Mensagem ou sintoma | Correção |
| --- | --- | --- |
| Usar `:id` no path | panic na construção do router | use `/{id}` |
| Esquecer `with_state` ou chamá-lo antes das rotas | `Router<AppState>` não implementa `Service<IncomingStream>` | forneça o estado depois de todas as rotas |
| Estado sem `Clone`/`Send`/`Sync` | bounds de `with_state` não satisfeitos | derive `Clone` e use `Arc` para o conteúdo |
| `Json` antes de outro extractor | `fn(Json<..>, ...): Handler<_, _>` não satisfeito | deixe o body por último |
| Dois extractors de body | `Handler` não satisfeito; o corpo só pode ser lido uma vez | use apenas um |
| Guard de `std::sync::Mutex`/`RwLock` atravessando `await` | `future is not Send` | solte o guard antes do `await` **ou** use `tokio::sync::Mutex`/`RwLock` |
| `#[axum::debug_handler]` sem a feature `macros` | `E0433: cannot find debug_handler in axum` | habilite `features = ["macros"]` ou remova o atributo |
| Rota com método errado | `405 Method Not Allowed` | confira `get`, `post`, `put` e `delete` |

O `axum` também tem o atributo `#[axum::debug_handler]`, que melhora a mensagem
quando um handler não satisfaz os bounds. O compilador chega a sugerir o
atributo quando você erra a ordem dos extractors. Ele vem do crate `axum-macros`
e só existe com a feature `macros`:

```toml showLineNumbers
axum = { version = "0.8", features = ["macros"] }
```

Com `axum = "0.8"` puro, o compilador responde `E0433: cannot find
debug_handler in axum`. O mesmo vale para `#[derive(FromRef)]`. Use durante o
desenvolvimento e remova se não quiser o custo de compilação extra. O
laboratório não habilita a feature.

## Resumo

- `Router` associa método e path a handlers async; no `axum` 0.8 o path usa
  `{param}`.
- Handlers devolvem `impl IntoResponse`; tuplas definem status e corpo, e
  `Result<T, E>` vira resposta quando os dois lados implementam `IntoResponse`.
- `AppState` precisa ser `Clone + Send + Sync + 'static` e é clonado a cada
  requisição; campos em `Arc` tornam esse clone barato.
- `State(state)` desestrutura o extractor; `State` vem antes do extractor de
  body.
- `Router<S>` é o router que ainda falta estado; `with_state` o converte em
  `Router<()>`, o único que vai para `serve`.
- `Json<T>` lê e escreve JSON; `fallback` cobre rotas desconhecidas; `layer`
  vale para as rotas já declaradas e `route_layer` só para rotas que casaram.
- `#[axum::debug_handler]` e `#[derive(FromRef)]` exigem a feature `macros`.

<LessonComplete
    moduleId="rust-basic-module-10"
    lessonId="2-axum-http"
/>

Na próxima aula você define o contrato JSON e traduz erros para respostas HTTP:
[JSON, validação e erros HTTP](./3-json-validacao.md).
