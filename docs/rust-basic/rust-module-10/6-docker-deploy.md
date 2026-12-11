---
sidebar_position: 6
sidebar_label: Docker e deploy
---

import LessonComplete from '@site/src/components/LessonComplete';

# Docker e deploy

Compilar na sua máquina não garante que o binário roda em outro lugar. Docker
fecha essa lacuna: a imagem carrega o binário, as bibliotecas de sistema e a
configuração de runtime. Nesta aula você monta uma imagem multi-stage, roda como
usuário sem privilégios e publica no GHCR pelo CI.

## Objetivo

Ao final desta aula, você será capaz de:

- separar o estágio de build do estágio de runtime;
- aproveitar cache de dependências com BuildKit;
- gerar uma imagem enxuta, non-root e com healthcheck;
- configurar a aplicação por variáveis de ambiente;
- subir API e banco com `docker compose`;
- publicar a imagem no GHCR em um workflow do GitHub Actions.

## Build em duas etapas

O primeiro estágio tem o toolchain Rust. O segundo tem só o necessário para
executar. O binário é copiado de um para o outro.

```dockerfile showLineNumbers
# syntax=docker/dockerfile:1

FROM rust:1.100-slim-bookworm AS builder
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY crates/catalogo-core/Cargo.toml crates/catalogo-core/Cargo.toml
COPY crates/catalogo-api/Cargo.toml crates/catalogo-api/Cargo.toml

# Compila só as dependências primeiro, com fontes vazias, para aproveitar o cache.
RUN mkdir -p crates/catalogo-core/src crates/catalogo-api/src \
    && echo 'pub fn placeholder() {}' > crates/catalogo-core/src/lib.rs \
    && echo 'fn main() {}' > crates/catalogo-api/src/main.rs

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked -p catalogo-api

COPY crates ./crates

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    touch crates/catalogo-core/src/lib.rs crates/catalogo-api/src/main.rs \
    && cargo build --release --locked -p catalogo-api \
    && cp target/release/catalogo-api /app/catalogo-api

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home app \
    && mkdir -p /data \
    && chown app:app /data

COPY --from=builder /app/catalogo-api /usr/local/bin/catalogo-api

USER app
EXPOSE 8080

ENV APP_ADDR=0.0.0.0:8080 \
    APP_ENV=production \
    DATABASE_URL=sqlite:///data/catalogo.db \
    RUST_LOG=info,tower_http=debug

ENTRYPOINT ["/usr/local/bin/catalogo-api"]
```

Pontos que costumam passar batido:

- `--locked` garante que o build usa o `Cargo.lock` versionado. Gere com
  `cargo generate-lockfile` se ele não existir.
- O primeiro `cargo build` compila as dependências com um `main.rs` vazio. O
  segundo compila o código real e copia o binário para fora do cache.
- `touch` força o Cargo a perceber que os arquivos mudaram. Sem isso, o cache
  pode reutilizar o binário vazio da etapa de dependências.
- `--mount=type=cache` funciona com BuildKit, que é o padrão no Docker moderno.
- `cp target/release/...` precisa acontecer no mesmo `RUN` do build, porque o
  `target` é um cache mount e não faz parte da camada final.

## Imagem enxuta e non-root

O estágio final não tem `rustc`, `cargo` nem o código-fonte. Isso reduz
tamanho e superfície de ataque.

- `ca-certificates` permite validar TLS ao chamar serviços externos.
- `libsqlite3-0` cobre o caso de o binário linkar a biblioteca dinâmica.
- `curl` existe para o healthcheck do compose. Se você usar distroless, troque
  por uma estratégia que não dependa de shell.
- `useradd --system --uid 10001` e `USER app` evitam rodar como root.
- `/data` pertence ao usuário `app`; o volume do SQLite é montado ali.

Não copie `.env`, `target` nem o banco local para a imagem:

```text showLineNumbers
.git
.github
target
**/target
*.db
*.db-shm
*.db-wal
.env
```

## Compose com SQLite e Postgres

O `compose.yaml` sobe a API com volume para o SQLite. O Postgres fica em um
profile opcional, para quando você quiser testar o caminho de produção.

```yaml showLineNumbers
name: catalogo

services:
  api:
    build:
      context: .
      dockerfile: crates/catalogo-api/Dockerfile
    image: catalogo-api:local
    environment:
      APP_ENV: production
      APP_ADDR: 0.0.0.0:8080
      DATABASE_URL: sqlite:///data/catalogo.db
      RUST_LOG: info,tower_http=debug
    ports:
      - "8080:8080"
    volumes:
      - catalogo-data:/data
    healthcheck:
      test: ["CMD", "curl", "-fsS", "http://127.0.0.1:8080/health/ready"]
      interval: 10s
      timeout: 3s
      retries: 5
      start_period: 15s
    restart: unless-stopped

  db:
    image: postgres:17-alpine
    profiles: ["postgres"]
    environment:
      POSTGRES_DB: catalogo
      POSTGRES_USER: catalogo
      POSTGRES_PASSWORD: catalogo
    volumes:
      - catalogo-pg:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U catalogo -d catalogo"]
      interval: 5s
      timeout: 3s
      retries: 10

volumes:
  catalogo-data:
  catalogo-pg:
```

Comandos:

```bash showLineNumbers
docker compose up --build
docker compose --profile postgres up
docker compose down
docker compose down -v
```

`down -v` apaga os volumes e, com eles, o banco. Use com cuidado.

O Postgres do compose não é usado pela API por padrão. Para trocar, habilite a
feature `postgres` no `Cargo.toml`, troque `SqlitePool` por `PgPool` e ajuste as
queries (`$1` em vez de `?`) e a migration. O profile existe para você praticar
o caminho de produção sem quebrar o laboratório local.

## Configuração por ambiente

A imagem não deve carregar configuração específica de um ambiente. Use variáveis:

| Variável | Uso | Padrão |
| --- | --- | --- |
| `APP_ADDR` | endereço de escuta | `0.0.0.0:8080` |
| `DATABASE_URL` | conexão do banco | `sqlite://catalogo.db` |
| `RUST_LOG` | filtro de logs | `info` |
| `APP_ENV` | formato dos logs | `development` |

Segredos vêm do orquestrador (Kubernetes Secret, AWS Secrets Manager, Docker
Secret), nunca do `Dockerfile` nem do repositório.

## CI para GHCR

```yaml showLineNumbers
name: CI

on:
  push:
    branches: [main]
  pull_request:

jobs:
  qualidade:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all -- --check
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: cargo test --workspace

  imagem:
    needs: qualidade
    if: github.event_name == 'push'
    runs-on: ubuntu-latest
    permissions:
      contents: read
      packages: write
    steps:
      - uses: actions/checkout@v4
      - uses: docker/setup-buildx-action@v3
      - uses: docker/login-action@v3
        with:
          registry: ghcr.io
          username: ${{ github.actor }}
          password: ${{ secrets.GITHUB_TOKEN }}
      - uses: docker/metadata-action@v5
        id: meta
        with:
          images: ghcr.io/${{ github.repository }}/catalogo-api
          tags: |
            type=sha
            type=raw,value=latest
      - uses: docker/build-push-action@v6
        with:
          context: .
          file: crates/catalogo-api/Dockerfile
          push: true
          tags: ${{ steps.meta.outputs.tags }}
          labels: ${{ steps.meta.outputs.labels }}
          cache-from: type=gha
          cache-to: type=gha,mode=max
```

O job `imagem` só roda em push para `main`, depois que os testes passam. O
`GITHUB_TOKEN` precisa de `packages: write` para publicar no GHCR. Em pull
request, o job não roda; para validar a imagem sem publicar, adicione um passo
de build separado com `push: false`.

## Checklist de deploy

- [ ] a imagem roda como usuário sem privilégios;
- [ ] o binário foi compilado com `--release --locked`;
- [ ] healthcheck aponta para `/health/ready`;
- [ ] a aplicação trata `SIGTERM` com graceful shutdown;
- [ ] logs saem em JSON em produção;
- [ ] `/metrics` está exposto apenas para a rede interna ou protegido;
- [ ] migrations rodam uma vez, não em todas as réplicas ao mesmo tempo;
- [ ] segredos vêm do ambiente, não da imagem;
- [ ] a imagem está fixada por tag imutável ou digest;
- [ ] o CI publica somente depois de `fmt`, `clippy` e `test`.

## Erros comuns

| Erro | Sintoma | Correção |
| --- | --- | --- |
| Copiar `target` do host | binário da arquitetura errada | compile dentro da imagem |
| Sem `--locked` | versões diferentes no build | use `Cargo.lock` |
| Rodar como root | risco de segurança | `USER app` |
| Falta `ca-certificates` | erro de TLS | instale no runtime |
| Healthcheck sem `curl` | container sempre unhealthy | instale `curl` ou use outro método |
| `localhost` no compose | API não encontra o banco | use o nome do serviço |
| Build lento em toda mudança | cache mal configurado | copie manifests antes do código |
| Container sai sem log | binário vazio do estágio de cache | `touch` antes do build final |

## Resumo

- Multi-stage separa toolchain de runtime e reduz a imagem.
- Cache de dependências acelera o build; `touch` evita reutilizar o binário
  vazio.
- A imagem final roda non-root, com healthcheck e configuração por env.
- Compose sobe a API com volume SQLite e oferece Postgres em profile.
- O CI testa, constrói e publica no GHCR com permissão mínima.
- Deploy seguro depende de healthcheck, graceful shutdown, logs JSON e
  migrations controladas.

<LessonComplete
    moduleId="rust-basic-module-10"
    lessonId="6-docker-deploy"
/>

No [laboratório](./7-laboratorio.md) você junta todas as peças em um workspace
completo.
