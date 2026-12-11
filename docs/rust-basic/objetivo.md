---
sidebar_position: 20
sidebar_label: Desafio final
---

import SystemDesignDiagram from '@site/src/components/SystemDesignDiagram';

# Desafio final (opcional)

:::info[Opcional]
Este desafio não é exigido para o certificado do curso e não entra na contagem
de aulas. Faça quando terminar os dez módulos, ou antes, se quiser praticar sem
esperar.
:::

No Módulo 10 você viu as peças de um serviço como o `catalogo-api`. Agora o
objetivo é percorrer o caminho inverso: receber um problema, decidir a
arquitetura, dividir o trabalho em etapas e entregar um serviço completo com as
próprias mãos.

O domínio é outro de propósito. Uma biblioteca tem regras que o catálogo não
tinha (disponibilidade, empréstimo ativo, devolução), então você não consegue
copiar o laboratório: precisa modelar de novo.

## O problema

Uma biblioteca de bairro quer substituir a planilha de empréstimos por uma API
HTTP. O sistema controla três recursos:

- **autores**: quem escreveu cada livro;
- **livros**: o acervo, identificado por ISBN;
- **empréstimos**: quem levou qual livro e quando devolveu.

A API precisa permitir cadastrar e consultar autores e livros, registrar
empréstimos apenas de livros disponíveis e registrar devoluções. O banco é
SQLite por padrão, e o serviço deve rodar em container com logs, métricas e
health checks.

O que torna o exercício interessante não é o CRUD. É o que acontece entre a
requisição e o banco:

- um livro não pode ter dois empréstimos ativos ao mesmo tempo;
- duas requisições simultâneas de empréstimo não podem ambas ter sucesso;
- um ISBN repetido precisa ser recusado, não sobrescrito;
- apagar um autor com livros, ou um livro com histórico, precisa ser recusado;
- o erro precisa chegar ao cliente com o status e o corpo certos.

## Visão geral do sistema

O diagrama mostra o caminho de uma requisição e as peças que você vai montar.
Cliente, API em camadas, banco e observabilidade no mesmo processo.

<SystemDesignDiagram
    size="full"
    caption="Cliente HTTP, API axum em camadas, SQLite e observabilidade no mesmo processo."
    alt="Diagrama de system design com o cliente HTTP enviando requisições para a API axum, que passa por rotas, serviço e repositório até o SQLite. Tracing, métricas e health checks observam o processo."
/>

## Arquitetura em camadas

O projeto é um workspace com dois crates: `biblioteca-core` (domínio puro) e
`biblioteca-api` (HTTP, banco e operação). Dentro da API, o código é dividido
por responsabilidade.

| Camada | Arquivo | Responsabilidade | Pode depender de |
| --- | --- | --- | --- |
| `main` | `src/main.rs` | ler configuração, criar pool, iniciar telemetria, montar o router e encerrar com graceful shutdown | todas as camadas, `tokio`, `sqlx` |
| `app` | `src/app.rs` | montar o `Router`, registrar `State`, middlewares e fallback | `routes`, `tower`, `axum` |
| `routes` | `src/routes/` | um arquivo por recurso (`autores`, `livros`, `emprestimos`, `health`), com handlers, extractors, status HTTP e conversão de erro de serviço em resposta | `dto`, `service`, `axum` |
| `service` | `src/service/` | um arquivo por recurso, com regras de negócio, orquestração, limites de transação e decisões de conflito | `core`, `repo` |
| `repo` | `src/repo/` | um arquivo por recurso, com SQL `sqlx`, `FromRow`, binds, paginação e transações | `sqlx`, `core` |
| `dto` | `src/dto/` | `mod.rs`, `paginacao.rs` e um arquivo por recurso, com tipos de entrada e saída usando `serde` e conversão para tipos do core | `core`, `serde` |
| `core` | `crates/biblioteca-core` | entidades, erros de domínio e validação pura | `thiserror`, `chrono` |

A dependência anda em uma direção: `main` conhece `app`, que conhece `routes`,
que conhece `service`, que conhece `repo`. O `core` não conhece nenhuma camada
da API. Ele não sabe o que é `axum`, `sqlx`, `StatusCode`, `Json` nem `serde`.
Responde apenas perguntas como "este ISBN é válido?" e "este livro está
disponível?".

Isso não é preciosismo. É o que permite testar as regras sem subir servidor nem
banco, trocar o SQLite por Postgres sem reescrever a validação e explicar um erro
409 olhando um único arquivo. Se tudo fica em `main.rs`, cada teste precisa de
HTTP e banco, e cada mudança de regra arrisca quebrar a rota.

:::tip[Não deixe tudo em um arquivo]
Um `main.rs` com 800 linhas compila, mas não passa nos critérios de arquitetura
da rubrica. Separe desde o primeiro commit, mesmo que cada arquivo tenha poucas
funções.
:::

## Mapa de arquivos

A forma exata pode variar. Os nomes das camadas, não.

```text showLineNumbers
desafio-final-rust/
├── .github/
│   └── workflows/
│       └── ci.yml
├── crates/
│   ├── biblioteca-core/
│   │   ├── src/
│   │   │   ├── autor.rs
│   │   │   ├── emprestimo.rs
│   │   │   ├── erro.rs
│   │   │   ├── livro.rs
│   │   │   ├── validacao.rs
│   │   │   └── lib.rs
│   │   └── Cargo.toml
│   └── biblioteca-api/
│       ├── migrations/
│       │   ├── 0001_autores.sql
│       │   ├── 0002_livros.sql
│       │   └── 0003_emprestimos.sql
│       ├── src/
│       │   ├── main.rs
│       │   ├── app.rs
│       │   ├── config.rs
│       │   ├── db.rs
│       │   ├── error.rs
│       │   ├── state.rs
│       │   ├── telemetry.rs
│       │   ├── dto/
│       │   │   ├── mod.rs
│       │   │   ├── paginacao.rs
│       │   │   ├── autor.rs
│       │   │   ├── livro.rs
│       │   │   └── emprestimo.rs
│       │   ├── routes/
│       │   │   ├── mod.rs
│       │   │   ├── autores.rs
│       │   │   ├── livros.rs
│       │   │   ├── emprestimos.rs
│       │   │   └── health.rs
│       │   ├── service/
│       │   │   ├── mod.rs
│       │   │   ├── autor.rs
│       │   │   ├── livro.rs
│       │   │   └── emprestimo.rs
│       │   └── repo/
│       │       ├── mod.rs
│       │       ├── autor.rs
│       │       ├── livro.rs
│       │       └── emprestimo.rs
│       ├── tests/
│       │   ├── common/
│       │   │   └── mod.rs
│       │   ├── autores.rs
│       │   ├── livros.rs
│       │   └── emprestimos.rs
│       └── Cargo.toml
├── docs/
│   ├── adr/
│   │   ├── 0001-workspace-e-camadas.md
│   │   ├── 0002-sqlite-e-sqlx.md
│   │   ├── 0003-emprestimo-transacional.md
│   │   └── 0004-erros-e-problem-details.md
│   ├── arquitetura.md
│   ├── requisitos.md
│   └── rubrica.md
├── .dockerignore
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── compose.yaml
├── Dockerfile
├── README.md
├── LICENSE
└── rust-toolchain.toml
```

`config`, `db`, `error`, `state` e `telemetry` são módulos de apoio. Não são
camadas novas: existem para tirar ruído de `main` e `app`, e continuam
respeitando a direção das dependências.

## Requisitos funcionais e regras de negócio

### Recursos

| Recurso | Campos principais | Observações |
| --- | --- | --- |
| Autor | `id`, `nome` | `nome` obrigatório, com espaços removidos nas pontas, no máximo 120 caracteres |
| Livro | `id`, `titulo`, `isbn`, `ano`, `autor_id`, `disponivel` | `titulo` obrigatório, com espaços removidos, no máximo 200 caracteres; `ano` entre 1500 e o ano atual; `disponivel` derivado da ausência de empréstimo ativo |
| Empréstimo | `id`, `livro_id`, `livro_titulo`, `leitor`, `emprestado_em`, `devolucao_prevista`, `devolvido_em`, `status` | `status` derivado de `devolvido_em`; `devolucao_prevista` no futuro e no máximo 60 dias à frente |

### Endpoints

| Método | Rota | O que faz | Sucesso |
| --- | --- | --- | --- |
| `GET` | `/autores` | lista autores com paginação | 200 |
| `POST` | `/autores` | cria autor | 201 |
| `GET` | `/autores/{id}` | busca autor por id | 200 |
| `DELETE` | `/autores/{id}` | remove autor sem livros | 204 |
| `GET` | `/livros` | lista livros com filtros de autor, disponibilidade e busca | 200 |
| `POST` | `/livros` | cria livro | 201 |
| `GET` | `/livros/{id}` | busca livro por id | 200 |
| `PUT` | `/livros/{id}` | atualiza livro | 200 |
| `DELETE` | `/livros/{id}` | remove livro sem empréstimos | 204 |
| `GET` | `/emprestimos` | lista empréstimos por status e livro | 200 |
| `POST` | `/emprestimos` | registra empréstimo de livro disponível | 201 |
| `GET` | `/emprestimos/{id}` | busca empréstimo por id | 200 |
| `POST` | `/emprestimos/{id}/devolucao` | registra devolução | 200 |

Os filtros usam os nomes do contrato JSON: `GET /livros?autorId=&disponivel=&q=&limite=&offset=`
e `GET /emprestimos?status=ativo|devolvido&livroId=&limite=&offset=`. Além
dessas rotas, a API expõe `/health/live`, `/health/ready` e `/metrics`.

Listagens paginadas usam `limite` e `offset` e devolvem um array JSON, sem
envelope:

```json showLineNumbers
[
  { "id": 1, "nome": "Machado de Assis" }
]
```

`limite` tem padrão 20 e máximo 100; `offset` tem padrão 0. Lista vazia é `[]`.
Valores inválidos na query devolvem 400, não 422.

### Regras

1. **ISBN único.** Normalize antes de gravar (remova hífens e espaços) e aceite
   ISBN com 10 ou 13 dígitos. ISBN repetido devolve 409, mesmo que o restante do
   corpo seja válido.
2. **Autor existente.** Criar ou atualizar livro com `autorId` inexistente é
   violação de regra: devolva 422 com o campo no corpo do erro. Livro, autor ou
   empréstimo inexistente no path devolve 404.
3. **Disponibilidade derivada.** Um livro está disponível quando não tem
   empréstimo ativo. Não guarde um booleano `disponivel` que possa divergir do
   histórico; calcule na consulta ou mantenha a invariante dentro da mesma
   transação.
4. **Um empréstimo ativo por livro.** O segundo `POST /emprestimos` para o
   mesmo livro devolve 409. Duas requisições simultâneas não podem ambas
   retornar 201. Garanta isso no banco (índice único parcial em `livro_id`
   quando `devolvido_em` é nulo) e trate a violação como conflito.
5. **Regras do empréstimo.** O livro precisa existir (404) e estar disponível
   (409). O `leitor` é obrigatório, com espaços removidos e no máximo 120
   caracteres. A `devolucaoPrevista` precisa estar no futuro e no máximo 60 dias
   à frente; fora disso, 422.
6. **Devolução** só é permitida para empréstimo ativo e preenche `devolvido_em`
   com o instante UTC. Devolver um empréstimo já devolvido devolve 409.
   Empréstimo inexistente devolve 404.
7. **Remoção com dependência.** Apagar autor que tem livros devolve 409. Apagar
   livro com qualquer empréstimo, ativo ou devolvido, devolve 409. O histórico
   não pode desaparecer por acidente.
8. **Validação** cobre campos vazios, tamanho máximo, ano fora da faixa, ISBN
   com formato inválido, `leitor` vazio e data de devolução inválida. Falha de
   validação devolve 422 com a lista de campos problemáticos.
9. **Erros padronizados.** Use `application/problem+json` (RFC 9457), como no
   Módulo 10: `type`, `title`, `status`, `detail` e, opcionalmente, `instance`.
   Falhas de validação podem incluir `errors` com os campos problemáticos. Não
   vaze mensagem de banco para o cliente.

### Status HTTP

| Status | Quando |
| --- | --- |
| 200 | leitura, atualização e devolução concluídas |
| 201 | autor, livro ou empréstimo criado, com `Location` |
| 204 | remoção concluída |
| 400 | JSON sintaticamente inválido, path ou query com tipo errado |
| 404 | id inexistente no path |
| 409 | ISBN duplicado, livro indisponível, segundo empréstimo ativo, devolução repetida ou remoção com dependência |
| 415 | `Content-Type` diferente de `application/json` |
| 422 | JSON válido que viola uma regra de domínio |
| 500 | falha inesperada, sem detalhe interno na resposta |
| 503 | readiness falhando por causa do banco |

## Requisitos técnicos

- **Workspace** com `resolver = "3"`, `edition = "2024"` e
  `rust-version = "1.100"`, com a toolchain fixada em `rust-toolchain.toml`.
  Dois crates: `biblioteca-core` e `biblioteca-api`.
- **Configuração por ambiente**: `APP_ADDR` (padrão `0.0.0.0:8080`),
  `DATABASE_URL` e `RUST_LOG`, lidas em `config.rs`.
- **axum 0.8** com `State`, extractors na ordem correta e paths no formato
  `/livros/{id}`.
- **sqlx 0.9** com SQLite, `runtime-tokio`, `migrate` e `chrono`. Queries em
  runtime com `bind` são suficientes; não é obrigatório usar as macros de
  verificação.
- **SQLite configurado**: `foreign_keys(true)`, WAL, `busy_timeout`, chaves
  estrangeiras com `ON DELETE RESTRICT` e pool pequeno (por exemplo, 5
  conexões). Datas gravadas como texto RFC 3339.
- **Migrations versionadas** em `0001_autores.sql`, `0002_livros.sql` e
  `0003_emprestimos.sql`, aplicadas no startup e no setup dos testes.
- **Paginação por `limite` e `offset`** em todas as listagens, com resposta em
  array JSON.
- **Transações** em empréstimo e devolução: verificar, gravar e confirmar no
  mesmo commit.
- **Testes** unitários no core e de integração em `tests/`, com
  `tests/common/mod.rs` e um arquivo por recurso (`autores.rs`, `livros.rs`,
  `emprestimos.rs`). Inclua o caso de duas requisições concorrentes.
- **Core isolado**: depende apenas de `thiserror` e `chrono`; os DTOs com
  `serde` ficam em `biblioteca-api/src/dto/`.
- **tracing** com logs JSON, span por requisição e `x-request-id` propagado.
- **Métricas** Prometheus em `/metrics`, com contador e histograma por rota
  usando `MatchedPath` para não estourar a cardinalidade.
- **Health checks** separados: `/health/live` não consulta o banco;
  `/health/ready` consulta e devolve 503 quando falha.
- **Docker** multi-stage, imagem final sem toolchain, usuário non-root e
  `HEALTHCHECK`.
- **compose.yaml** com volume para o SQLite. Postgres é extra, não requisito.
- **CI** no GitHub Actions rodando `cargo fmt --all -- --check`,
  `cargo clippy --all-targets -- -D warnings` e `cargo test --workspace`.
- **README** com problema, decisões, variáveis de ambiente, como rodar, lista de
  endpoints e limitações conhecidas. Registre as decisões principais em
  `docs/adr/`.

## Milestones

Não tente entregar tudo de uma vez. Cada milestone termina com o projeto
compilando, testado e documentado. Se você parar no 3, já tem algo apresentável.

### 1. Fundação

- [ ] criar o workspace e os dois crates;
- [ ] escrever as migrations `0001_autores.sql`, `0002_livros.sql` e
      `0003_emprestimos.sql`, com chaves estrangeiras e índices;
- [ ] configurar `APP_ADDR`, `DATABASE_URL` e `RUST_LOG` por variável de
      ambiente;
- [ ] criar o pool com as opções do SQLite e rodar as migrations no startup;
- [ ] montar `AppState`, `app::router` e as rotas de health;
- [ ] definir o enum de erro da API e a resposta em Problem Details;
- [ ] subir com `cargo run -p biblioteca-api` e confirmar 200 nos dois health
      checks.

**Pronto quando:** o banco é criado do zero, as migrations rodam duas vezes sem
erro e `/health/live` e `/health/ready` respondem.

### 2. Autores e livros

- [ ] criar `dto/` com `paginacao.rs` e um arquivo por recurso, com tipos de
      criação, atualização, resposta e paginação;
- [ ] implementar criação, listagem, busca e remoção de autores com 201, 200,
      204 e 404;
- [ ] implementar o CRUD de livros com validação e ISBN normalizado;
- [ ] mapear ISBN duplicado para 409 e autor inexistente para 422;
- [ ] bloquear remoção de autor com livros e de livro com empréstimos;
- [ ] implementar filtros (`autorId`, `disponivel`, `q`) e paginação
      (`limite`, `offset`) no SQL, com resposta em array;
- [ ] cobrir os caminhos felizes e os erros com testes de integração em
      `tests/autores.rs` e `tests/livros.rs`.

**Pronto quando:** nenhum handler, serviço ou repositório tem `unwrap` ou
`expect`, todos os status da tabela estão cobertos por teste e a listagem não
carrega a tabela inteira em memória.

### 3. Empréstimos

- [ ] criar a tabela de empréstimos e o índice único parcial que impede dois
      empréstimos ativos para o mesmo livro;
- [ ] implementar `POST /emprestimos` em transação: verificar existência,
      validar leitor e `devolucaoPrevista`, verificar disponibilidade, inserir
      e confirmar;
- [ ] mapear livro inexistente para 404 e indisponível para 409, incluindo a
      violação de unicidade;
- [ ] implementar `GET /emprestimos/{id}` e a listagem com filtros
      `status=ativo|devolvido` e `livroId`, com `limite` e `offset`;
- [ ] implementar a devolução em transação, com 404 e 409 para os casos certos;
- [ ] refletir a disponibilidade e o `status` derivado nas respostas;
- [ ] escrever testes em `tests/emprestimos.rs`, incluindo um teste de
      concorrência que dispara dois empréstimos e exige um 201 e um 409.

**Pronto quando:** o teste de concorrência passa de forma repetível e não existe
janela entre a checagem e a inserção.

### 4. Produção

- [ ] configurar `tracing` com logs JSON, span por requisição e request id;
- [ ] instrumentar contador, histograma e erros por rota;
- [ ] expor `/metrics` e separar liveness de readiness;
- [ ] implementar graceful shutdown e fechar o pool ao receber `SIGTERM`;
- [ ] escrever o `Dockerfile` multi-stage, non-root e com healthcheck;
- [ ] escrever o `compose.yaml` com volume e healthcheck;
- [ ] criar o workflow de CI com `fmt`, `clippy` e `test`;
- [ ] completar o README com endpoints, exemplos de `curl` e decisões.

**Pronto quando:** `docker compose up` deixa o serviço healthy, o CI passa no
GitHub e o container não roda como root.

### 5. Extra (opcional)

Escolha um ou dois, sem quebrar o que já funciona:

- autenticação por API key ou JWT nas rotas de escrita;
- rate limit por IP com `tower` ou `tower-governor`;
- OpenAPI com `utoipa` e Swagger UI em `/docs`;
- suporte a Postgres com queries compatíveis e teste no CI;
- soft delete com auditoria de remoções;
- teste de carga com `k6` ou `oha`, com números no README.

**Pronto quando:** o extra está documentado, testado e não altera o
comportamento dos milestones anteriores.

## Critérios de aceite

- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`
      e `cargo test --workspace` passam;
- [ ] todos os endpoints da tabela existem e devolvem os status combinados,
      com `Location` nas criações;
- [ ] listagens usam `limite` e `offset` e devolvem array JSON, sem envelope;
- [ ] `dto`, `routes`, `service` e `repo` têm um arquivo por recurso;
- [ ] ISBN duplicado é recusado pelo banco, não só por uma checagem em Rust;
- [ ] dois empréstimos concorrentes do mesmo livro resultam em um 201 e um 409;
- [ ] o `core` não importa `axum`, `sqlx`, `tokio` nem `serde`;
- [ ] as migrations criam o schema completo a partir de um banco vazio;
- [ ] erros usam `application/problem+json` e não expõem SQL nem `backtrace`;
- [ ] liveness não depende do banco e readiness devolve 503 quando ele cai;
- [ ] a imagem roda como usuário sem privilégios e passa no healthcheck;
- [ ] o README permite rodar o projeto sem perguntar nada a quem escreveu;
- [ ] os ADRs registram as decisões principais em `docs/adr/`;
- [ ] a tag `v1.0` aponta para um commit com CI verde.

## Rubrica de autoavaliação

Dê 0, 1 ou 2 em cada critério, multiplique pelo peso e some. O máximo é 26.
Seja honesto: a rubrica serve para decidir o que revisar, não para ganhar ponto.

| Critério | Peso | 0 | 1 | 2 |
| --- | --- | --- | --- | --- |
| Funcionalidade | 3 | faltam rotas ou regras | rotas principais funcionam | todos os fluxos e status funcionam |
| Arquitetura | 2 | tudo em `main.rs` | camadas existem, mas vazam | cada camada e cada recurso têm arquivo próprio e responsabilidade clara |
| Erros HTTP | 2 | status genéricos ou 500 para tudo | maioria correta | 400, 404, 409, 415, 422 e 503 nos casos certos |
| Banco e integridade | 2 | sem FK nem constraint | constraints parciais | unicidade, FK e transações garantem as regras |
| Testes | 2 | sem testes ou só caminho feliz | cobre os principais casos | cobre erros, concorrência e bordas |
| Observabilidade e deploy | 1 | sem logs ou container | logs ou container, não ambos | logs, métricas, health, Docker e CI |
| Documentação | 1 | README mínimo | como rodar | decisões, ADRs, endpoints, exemplos e limitações |

**Como ler a nota:**

- **0 a 12:** volte aos milestones 1 e 2. O problema é base, não polimento.
- **13 a 19:** projeto adequado. Revise os critérios com nota 0 e 1.
- **20 a 24:** bom domínio do conteúdo. Considere um extra do milestone 5.
- **25 a 26:** pronto para usar como portfólio e para ajudar outras pessoas.

## Como entregar

1. Crie um repositório próprio a partir da branch `starter` da solução de
   referência, ou comece do zero com a mesma estrutura.
2. Escreva o README: problema, decisões de arquitetura, variáveis de ambiente,
   como rodar, endpoints com exemplos de `curl` e limitações.
3. Garanta que o CI está verde e marque a entrega com a tag `v1.0`.
4. Opcional: publique o link na
   [Discussion do repositório do curso](https://github.com/Daniel-Dos/rust/discussions)
   ou abra uma [issue](https://github.com/Daniel-Dos/rust/issues) com o título
   `Desafio final: seu nome`. Não cole o código inteiro; link e um resumo bastam.

Não existe prazo nem envio obrigatório. O desafio é seu.

## Solução de referência

:::warning[Spoiler]
Tente chegar pelo menos ao milestone 3 antes de abrir a solução. Ler a
arquitetura pronta antes de modelar tira justamente a parte que ensina.
:::

- Repositório: [Daniel-Dos/desafio-final-rust](https://github.com/Daniel-Dos/desafio-final-rust)
- Branch inicial: [starter](https://github.com/Daniel-Dos/desafio-final-rust/tree/starter)
- Documentação da solução:
  - [arquitetura](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/docs/arquitetura.md)
  - [requisitos](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/docs/requisitos.md)
  - [rubrica](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/docs/rubrica.md)
  - [decisões (ADRs)](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/docs/adr)

<details>
<summary>O que a solução de referência mostra</summary>

A solução completa usa o mesmo workspace de dois crates, as sete camadas desta
página, migrations com índice único parcial, empréstimo e devolução em
transação, Problem Details, testes de integração com SQLite, tracing com
request id, métricas Prometheus, Docker non-root, compose e CI. Use como
comparação depois de implementar, não como ponto de partida.

</details>

## Como continuar

Com o desafio concluído, você já cobriu o conteúdo da trilha básica em um
projeto maior que o laboratório. O próximo passo é a
[trilha intermediária](../rust-middle/estrutura.md), que aprofunda `async` com
`tokio`, macros, performance, arquitetura e persistência. A
[ementa intermediária](../rust-middle/conteudo.md) lista os tópicos planejados.

Se preferir consolidar antes de avançar, revise o
[certificado do curso](./certificado.md) e a [ementa da trilha básica](./conteudo.md).
Também vale reler o [laboratório do Módulo 10](./rust-module-10/7-laboratorio.md)
depois do desafio: muita coisa que passou batido na primeira leitura fica clara
na segunda.

## FAQ

## Como executar

Execute the challenge final a partir do repositório `desafio-final-rust`:

### Requisitos prévios
- [Rust 1.100](https://www.rust-lang.org/tools/install) e [Cargo]
- [Docker](https://docs.docker.com/engine/install/) e [Docker Compose] (opcional, milestone 4)
- [Git]

### Passo a passo

1. **Clone o repositório:**
   ```bash
   git clone https://github.com/Daniel-Dos/desafio-final-rust.git
   cd desafio-final-rust
   ```

2. **Execute o ambiente de desenvolvimento:**
   ```bash
   # Modo rápido (SQLite em memória):
   cargo run --all

   # Com Docker (milestones completos):
   docker compose up -d
   ```

3. **Rodando os testes:**
   ```bash
   cargo check --workspace
   cargo test --workspace
   ```

4. **Validando os marcos (milestones):**
   O desafio está dividido em 5 marcos. Cada um tem critérios de aceite próprios.
   - **Milestone 1:** Fundação - workspace, core, migrations, pool e health check
   - **Milestone 2:** Autores e livros - DTOs, CRUD, validação, erros, filtros e paginação
   - **Milestone 3:** Empréstimos - transação, disponibilidade, devolução e conflitos
   - **Milestone 4:** Produção - observabilidade, Docker, compose e CI
   - **Milestone 5:** Extra opcional - auth, rate limit, OpenAPI ou Postgres

5. **Critérios de aceite finais:**
   - `cargo fmt --all -- --check` passa
   - `cargo clippy --all-targets -- -D warnings` passa
   - `cargo test --workspace` passa (75 testes em 9 suites)
   - `docker build` e `docker compose up` funcionam
   - CI do GitHub Actions fica verde
   - Nenhum handler tem SQL ou regra de negócio diretamente
   - O core não depende de `axum`, `sqlx`, `tokio` nem `serde`

### Estrutura do repositório

O desafio final usa um workspace Rust com duas crates:

```
biblioteca-core (lib) - domínio puro: Autor, Livro, Emprestimo, validação, erros
biblioteca-api (bin) - API HTTP: axum 0.8, sqlx 0.9, tokio 1.54.1, SQLite
```

A crate `biblioteca-core` não depende de `axum`, `sqlx`, `tokio` nem `serde`.
A crate `biblioteca-api` orquestra as camadas: `main` → `app` → `routes/` → `service/` → `repo/` → SQLx.

<details>
<summary>Preciso usar SQLite ou posso usar Postgres?</summary>

SQLite é o padrão e basta para o desafio. Postgres é um extra do milestone 5.
Se trocar, cuidado com placeholders (`?` no SQLite, `$1` no Postgres) e com o
tipo de timestamp.
</details>

<details>
<summary>Posso usar outro framework no lugar do axum?</summary>

Pode, mas o desafio foi desenhado para o `axum` 0.8, que é o que o curso ensina.
Com outro framework, mantenha as camadas e os critérios de aceite; a solução de
referência não vai bater arquivo a arquivo.
</details>

<details>
<summary>Docker é obrigatório?</summary>

Faz parte do milestone 4 e dos critérios de aceite. Se o ambiente não tiver
Docker, entregue o `Dockerfile` e o `compose.yaml` revisados e registre no
README que a execução foi validada fora do container. O desafio inteiro é
opcional de qualquer forma.
</details>

<details>
<summary>Quanto tempo leva?</summary>

Entre 40 e 60 horas para quem já terminou o Módulo 10, distribuídas em duas a
quatro semanas. Os milestones 1 a 3 concentram a maior parte do aprendizado;
o 4 é operação e o 5 é extra.
</details>
