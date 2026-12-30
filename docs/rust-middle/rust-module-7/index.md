---
sidebar_position: 0
sidebar_label: Segurança
pagination_label: 'Trilha intermediária: Módulo 07'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Segurança

O `catalogo-api` já tem domínio separado, configuração tipada, Postgres e
importação assíncrona. Falta fechar a fronteira: validar toda entrada, tratar
segredos como segredos, exigir identidade e permissão, revisar dependências e
escrever logs que não vazem senha, token ou dado pessoal.

Este módulo endurece o mesmo serviço em cinco frentes. O laboratório aplica o
checklist em quatro etapas cumulativas contra um Postgres real e fecha com a
verificação de dependências no CI.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="seguranca"
    alt="Ferris protegendo um cadeado diante de uma API cercada por requisições, credenciais e dependências."
    caption="Segurança é uma política verificável, com testes, não uma camada mágica."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/intermediario/mod17`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/mod17)

Os exemplos de `lets-rust-codigo` deste módulo são isolados e não alteram o
workspace do Módulo 10; o Argon2id e o JWT estão nos exemplos executáveis e no
laboratório com schema próprio. A evolução do `catalogo-api` é feita no seu
projeto seguindo a seção **Aplicando no `catalogo-api`** do laboratório, e a
implementação integrada de referência está em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario).

O estado final enxuto dessa evolução, no domínio `catalogo`, está no
workspace acumulado
[`lets-rust-codigo/intermediario/catalogo-api`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/catalogo-api)
([evolução por módulo](https://github.com/Daniel-Dos/lets-rust-codigo/blob/main/intermediario/catalogo-api/docs/evolucao.md)).

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- validar entrada na fronteira, evitar SQL dinâmico inseguro e aplicar menor
  privilégio no Postgres;
- esconder segredos em `Debug`, restringir CORS e responder com headers de
  segurança;
- autenticar com Argon2id e JWT bearer, autorizar por papel e devolver `401`
  ou `403` corretamente;
- auditar dependências com `cargo audit` e `cargo deny` e executar um checklist
  de hardening;
- registrar logs estruturados sem senha, token ou PII e separar log de trilha
  de auditoria.

## Aulas

1. [Validação e menor privilégio](./1-fronteira-entrada.md): DTO na fronteira,
   erros agregados, allowlist de ordenação, binds parametrizados e role da
   aplicação sem DDL.
2. [Segredos, headers e CORS](./2-segredos-headers-cors.md): `SecretBox`,
   variáveis de ambiente, `CorsLayer` por allowlist, headers de segurança e
   `SetSensitiveHeadersLayer`.
3. [Autenticação e autorização](./3-autenticacao-autorizacao.md): Argon2id,
   JWT com `jsonwebtoken`, extractor `Autenticado`, papéis e `401`/`403`.
4. [Auditoria de dependências e hardening](./4-auditoria-hardening.md):
   `cargo audit`, `cargo deny`, `deny.toml`, CI e checklist de produção.
5. [Logs sem segredos nem PII](./5-logs-sem-segredos.md): `#[instrument]`
   com `skip`, campos explícitos, redação, auditoria e testes de log.
6. [Laboratório](./6-laboratorio.md) (opcional): quatro etapas com Postgres
   real, mais `cargo deny check`.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O fluxo é o mesmo do módulo anterior, agora com atores e permissões:

1. Um cliente envia `POST /produtos` ou `POST /login`. O corpo passa por
   desserialização, validação de formato e de regra.
2. O login verifica a senha com Argon2id e emite um JWT curto com `sub`,
   `papel`, `iss`, `aud` e `exp`.
3. O extractor valida a assinatura e as claims. Sem token ou com token inválido
   a resposta é `401`; autenticado sem permissão recebe `403`.
4. Toda escrita autorizada grava a ação em uma trilha de auditoria. O log
   estruturado registra ator, ação e recurso, nunca a senha nem o token.
5. A API usa um role de banco sem DDL, responde com headers restritivos e tem
   CORS limitado às origens conhecidas. As dependências passam por
   `cargo deny` no CI.

## Infraestrutura local

Os exemplos **não rodam no Rust Playground**: usam `axum`, `sqlx` e crates de
segurança que dependem de rede ou de Postgres. Para o laboratório, suba só o
Postgres 17:

```bash showLineNumbers
docker run --name catalogo-pg -d \
  -e POSTGRES_USER=catalogo \
  -e POSTGRES_PASSWORD=catalogo \
  -e POSTGRES_DB=catalogo \
  -p 5432:5432 postgres:17-alpine

export DATABASE_URL=postgres://catalogo:catalogo@localhost:5432/catalogo
export LAB_DATABASE_URL=postgres://lab_app:lab_app@localhost:5432/catalogo
```

O código do laboratório cria o schema `lab_seg` e o role `lab_app`, com
privilégios mínimos, e apaga apenas os registros de teste que ele mesmo usa.
Se o container já existir, use `docker start catalogo-pg`.

## Dependências do módulo

```toml showLineNumbers
[dependencies]
axum = "0.8"
tower-http = { version = "0.7", features = [
    "cors", "set-header", "sensitive-headers",
] }
tower = { version = "0.5", features = ["util"] }
http-body-util = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
argon2 = "0.6"
jsonwebtoken = { version = "12", features = ["rust_crypto"] }
secrecy = "0.10"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["fmt", "env-filter"] }
anyhow = "1"
sqlx = { version = "0.9", default-features = false, features = [
    "runtime-tokio", "postgres", "macros", "migrate", "json",
] }
```

A feature `rust_crypto` do `jsonwebtoken` 12 não é opcional na prática: a
crate não escolhe um provedor criptográfico sozinha e entra em panic na
primeira emissão ou validação se nenhum estiver instalado. Com `rust_crypto`
habilitado, o provedor é registrado automaticamente.

## Pré-requisitos

Os módulos anteriores da trilha
([01](../rust-module-1/index.md), [02](../rust-module-2/index.md),
[03](../rust-module-3/index.md), [04](../rust-module-4/index.md),
[05](../rust-module-5/index.md) e [06](../rust-module-6/index.md)) e o
[Módulo 10 do básico](../../rust-basic/rust-module-10/index.md), onde o
workspace `catalogo` nasceu. Segurança reaproveita a configuração tipada do
Módulo 05, as queries com `sqlx` do Módulo 04 e o `axum` do Módulo 10 do
básico.

## O que vem depois

O módulo 08: Performance e profiling está disponível (veja o
[índice do módulo](../rust-module-8/index.md)) e aplica medição com
`criterion`, profiling, `rayon` e release com LTO sobre o `catalogo-api`.
Depois dele vem o [projeto final opcional](../projeto-final.md), que integra
tudo em um serviço em produção. Consulte também a [ementa](../conteudo.md), a
[estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).
