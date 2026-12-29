---
sidebar_position: 8
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 10

Você fechou a trilha básica com um serviço completo: API assíncrona, banco,
validação, logs, métricas, container e pipeline. Esse é o mesmo conjunto de
peças que aparece em um serviço Rust de produção, só em escala menor.

## O que você aprendeu

- Explicar por que um `Future` é lazy e o que o runtime faz.
- Criar tarefas com `tokio::spawn`, combinar com `join!` e `select!`, aplicar
  `timeout` e mover trabalho bloqueante para `spawn_blocking`.
- Reconhecer valores que não são `Send` entre `await`s.
- Montar um `Router` do `axum` com `State`, extractors, fallback e middleware.
- Usar `{id}` no path do `axum` 0.8 e deixar o extractor de body por último.
- Modelar JSON com `serde`, validar no domínio e responder com status coerentes.
- Implementar Problem Details (RFC 9457) com `IntoResponse`.
- Usar `sqlx` com pool, migrations aplicadas pelo `sqlx-cli`, `FromRow`,
  transações e `RETURNING`.
- Mapear erros de banco para 404, 409, 503 e 500 sem vazar detalhes.
- Instrumentar a API com `tracing`, request id, métricas Prometheus e health
  checks.
- Separar liveness de readiness e encerrar com graceful shutdown.
- Construir uma imagem multi-stage, non-root, com cache e healthcheck.
- Publicar a imagem no GHCR pelo GitHub Actions.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que criar um future não executa o trabalho?</summary>

Porque `async fn` devolve uma máquina de estados lazy. O trabalho só acontece
quando um runtime faz `poll`, normalmente por meio de `.await`, `join!` ou
`spawn`.
</details>

<details>
<summary>2. O que <code>#[tokio::main]</code> faz?</summary>

Transforma uma `async fn main` em uma `fn main` comum que cria o runtime do
Tokio e executa a `main` com `block_on`. O runtime multi-thread é o padrão.
</details>

<details>
<summary>3. Quais bounds <code>tokio::spawn</code> exige do future?</summary>

`Send + 'static`. A tarefa pode rodar em outra thread e sobreviver ao escopo
atual, então não pode emprestar dados locais.
</details>

<details>
<summary>4. Qual a diferença entre <code>join!</code> e <code>select!</code>?</summary>

`join!` espera todos os futures e devolve uma tupla com os resultados.
`select!` espera o primeiro que termina e cancela os demais.
</details>

<details>
<summary>5. Por que um <code>MutexGuard</code> de <code>std::sync</code> não atravessa um <code>await</code>?</summary>

Porque ele não é `Send`. O future deixa de ser `Send` e o compilador recusa.
Solte o guard antes do `await` ou use `tokio::sync::Mutex`.
</details>

<details>
<summary>6. Qual é a sintaxe de path no <code>axum</code> 0.8?</summary>

`/itens/{id}`. A sintaxe antiga `/itens/:id` entra em panic na construção do
router.
</details>

<details>
<summary>7. Por que o extractor de body precisa ser o último?</summary>

Porque o corpo da requisição só pode ser consumido uma vez. Os demais
extractors leem partes independentes e podem vir antes.
</details>

<details>
<summary>8. Quando usar 400 e quando usar 422?</summary>

400 para corpo que nem é JSON válido, path ou query inválidos. 422 para JSON
válido que falha na regra de negócio. É uma convenção: documente a sua.
</details>

<details>
<summary>9. Por que o curso usa <code>query_as</code> em vez de <code>query_as!</code>?</summary>

A macro verifica a query em tempo de compilação e exige `DATABASE_URL` e schema
no build. A função em runtime mantém o build independente do banco. O modo
offline (`.sqlx` + `cargo sqlx prepare`) é o próximo passo de quem quiser a
verificação.
</details>

<details>
<summary>10. Qual a diferença entre liveness e readiness?</summary>

Liveness diz se o processo está vivo e não deve depender do banco. Readiness diz
se a instância consegue atender, então consulta dependências e devolve 503
quando elas falham.
</details>

<details>
<summary>11. Por que usar <code>MatchedPath</code> nas métricas?</summary>

Porque o path bruto (`/itens/42`) cria uma série temporal por id. O
`MatchedPath` (`/itens/{id}`) mantém a cardinalidade baixa.
</details>

<details>
<summary>12. Por que a imagem final não leva o toolchain Rust?</summary>

Porque o build acontece no estágio `builder`. O runtime recebe só o binário e as
bibliotecas de sistema, o que reduz tamanho e superfície de ataque.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 6 e rodei os exemplos localmente;
- [ ] completei os passos e o desafio do laboratório (opcional);
- [ ] o domínio não depende de `axum`, `sqlx` nem `tokio`;
- [ ] o `Router` usa `State`, fallback e middleware;
- [ ] a validação responde 422 e erros usam Problem Details;
- [ ] o banco tem migrations versionadas e queries com `bind`;
- [ ] logs JSON, request id, métricas e health checks funcionam;
- [ ] graceful shutdown fecha o pool;
- [ ] a imagem roda non-root e passa no healthcheck;
- [ ] o CI passa em `fmt`, `clippy` e `test`.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `future cannot be sent between threads safely` | guard não `Send` entre `await`s |
| `there is no reactor running` | faltou runtime do Tokio |
| `Path segments must not start with ':'` | use `{id}` no `axum` 0.8 |
| `Handler` não implementado | confira `State`, ordem dos extractors e `Send` |
| `Json` devolve 415 | envie `Content-Type: application/json` |
| `no rows returned by a query` | use `fetch_optional` quando o item pode faltar |
| `database is locked` | WAL, `busy_timeout` e menos conexões |
| métrica com cardinalidade alta | use `MatchedPath` e rótulos fixos |
| container unhealthy | healthcheck precisa de `curl` e rota pronta |
| binário vazio na imagem | `touch` antes do build final |

`rustc --explain E0277` e a documentação do crate mostram a explicação oficial
quando a mensagem não bastar.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito quando
quiser. Informe seu nome completo para gerar o certificado do módulo em PDF, com
a data de conclusão.

<ModuleCertificate
    moduleId="rust-basic-module-10"
    moduleName="Módulo 10: Web, async e deploy"
/>

## Fim da trilha básica

Você terminou os dez módulos. O próximo passo é aplicar o que aprendeu em um
projeto próprio: um serviço pequeno com API, banco, logs e deploy. Depois disso,
a trilha intermediária aprofunda tópicos como concorrência avançada, macros,
`async` em traits e arquitetura.

Se quiser um projeto guiado para fechar a trilha, o
[desafio final](../objetivo.md) propõe uma API de biblioteca com autores, livros
e empréstimos, dividida em milestones e com rubrica de autoavaliação. Ele é
opcional e não bloqueia o certificado.

Consulte também o [certificado do curso](../certificado.md) e a
[ementa](../conteudo.md) para revisar o caminho percorrido.

Até a próxima! 🦀
