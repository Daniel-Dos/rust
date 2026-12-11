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
