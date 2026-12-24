---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: hardening do `catalogo-api` em quatro etapas

<div className="row">
<div className="col">

**Objetivo:** provar com código e Postgres real que a fronteira valida
entrada, o role da aplicação não tem DDL, segredos e CORS estão configurados,
login e autorização devolvem `401`/`403` corretos, e os logs não vazam senha ou
token enquanto a auditoria grava o fato de negócio.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco aplicando um checklist de segurança ao lado de um banco Postgres e de um medidor de logs."
    caption="Quatro etapas cumulativas, cada uma com um teste observável."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Validação e menor privilégio](./1-fronteira-entrada.md);
- [Segredos, headers e CORS](./2-segredos-headers-cors.md);
- [Autenticação e autorização](./3-autenticacao-autorizacao.md);
- [Auditoria de dependências e hardening](./4-auditoria-hardening.md);
- [Logs sem segredos nem PII](./5-logs-sem-segredos.md).

Suba o Postgres 17 e exporte as URLs:

```bash showLineNumbers
docker run --name catalogo-pg -d \
  -e POSTGRES_USER=catalogo \
  -e POSTGRES_PASSWORD=catalogo \
  -e POSTGRES_DB=catalogo \
  -p 5432:5432 postgres:17-alpine

export DATABASE_URL=postgres://catalogo:catalogo@localhost:5432/catalogo
export LAB_DATABASE_URL=postgres://lab_app:lab_app@localhost:5432/catalogo
```

O desenvolvimento usa um banco de teste descartável. Os valores `catalogo` e
`lab_app` são credenciais locais; em produção, senha e URL vêm do gerenciador
de segredos do ambiente, nunca do repositório.

Crie a crate de exercício com as dependências testadas no módulo:

```bash showLineNumbers
cargo new mod7-lab --bin
cd mod7-lab
```

Substitua o `Cargo.toml` gerado pelo abaixo. O campo `license` é necessário
para o `cargo deny check` no fim do laboratório.

```toml showLineNumbers
[package]
name = "mod7-lab"
version = "0.1.0"
edition = "2024"
license = "MIT"

[dependencies]
anyhow = "1"
tokio = { version = "1", features = [
    "macros", "rt-multi-thread", "sync", "time",
] }
axum = "0.8"
tower-http = { version = "0.7", features = [
    "cors", "set-header", "sensitive-headers",
] }
tower = { version = "0.5", features = ["util"] }
http-body-util = "0.1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
argon2 = "0.6"
jsonwebtoken = { version = "12", features = ["rust_crypto"] }
secrecy = "0.10"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["fmt", "env-filter"] }
sqlx = { version = "0.9", default-features = false, features = [
    "runtime-tokio", "postgres", "macros", "migrate", "json",
] }
```

Copie cada código inicial para `src/bin/passo-N.rs`, complete e rode:

```bash showLineNumbers
cargo run --bin passo-1
cargo run --bin passo-2
cargo run --bin passo-3
cargo run --bin passo-4
```

Os quatro passos recriam o próprio schema, o role e os dados de teste, então
podem rodar várias vezes com a mesma saída. O passo 1 usa o role restrito
`lab_app`; os passos 3 e 4 usam o pool administrativo para criar tabelas e
inserir dados, enquanto a aplicação continua separada do migrador.

```mermaid
flowchart TB
    C["Cliente"] --> CORS["CorsLayer (allowlist)"]
    CORS --> SENS["SetSensitiveHeadersLayer"]
    SENS --> SEC["Headers de seguranca"]
    SEC --> R["Router axum"]
    R --> AUTH["Extractor Autenticado"]
    AUTH --> H["Handler com papel e validacao"]
    H --> DB[("Postgres")]
    H --> AUD[("Auditoria")]
    H --> LOG["Log estruturado redigido"]
```

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-intermediario-modulo-7" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Fronteira e banco" default>

  **Objetivo:** validar o DTO com erros agregados, recusar ordenação fora da
  allowlist e provar que o role da aplicação não consegue executar DDL.

  **Tarefas:**

  1. Crie o schema `lab_seg` e a tabela `lab_seg.produtos` com checks de preço
     e estoque.
  2. Crie o role `lab_app` com senha local e conceda apenas `CONNECT`, `USAGE`
     no schema e `SELECT, INSERT, UPDATE, DELETE` na tabela.
  3. Valide um `ProdutoNovoDto` válido e outro com nome longo, preço zero e
     estoque negativo, imprimindo todos os erros.
  4. Tente fazer parse de `preco; DROP TABLE produtos` em `Ordenacao` e
     confirme a rejeição.
  5. Conecte com `LAB_DATABASE_URL`, insira `SKU-100` como `lab_app` e tente
     `CREATE TABLE`; confirme o SQLSTATE `42501`.

  **Dica:** não conceda `CREATE` no schema nem torne `lab_app` dono da tabela.
  O erro de DDL precisa ser verificado pelo código, não apenas impresso.

  <InteractiveCodeSnippet
      src="code/mod17/lab/passo-1-fronteira.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  produto valido: SKU-100 | Teclado | 12990 centavos
  erros de entrada: 3
  - nome deve ter entre 1 e 80 caracteres
  - preco deve ser maior que zero
  - estoque nao pode ser negativo
  ordenacao rejeitada: valor fora da whitelist: preco; DROP TABLE produtos
  sql de ordenacao permitido: ORDER BY preco_centavos ASC
  role lab_app: DML permitido=true
  role lab_app: DDL bloqueado=true
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod17/lab/passo-1-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-2" label="2 · Segredos, CORS e headers">

  **Objetivo:** configurar segredos redigidos, CORS restrito e headers de
  segurança, comprovando o comportamento com requisições em memória.

  **Tarefas:**

  1. Modele `Config` com `SecretBox<String>` para `database_url` e
     `jwt_secret`; exponha valores só por métodos.
  2. Monte um router com `/health`, `CorsLayer` para uma única origem de
     exemplo, métodos e headers permitidos, `SetSensitiveHeadersLayer` e os
     headers de segurança.
  3. Envie `GET /produtos` com `Origin` permitida e confirme o header
     `Access-Control-Allow-Origin` e os headers de segurança.
  4. Envie a mesma requisição com origem desconhecida e confirme a ausência de
     `Access-Control-Allow-Origin`.
  5. Envie o preflight `OPTIONS` da origem permitida e confirme métodos e
     headers permitidos.

  **Dica:** use `tower::ServiceExt::oneshot` para testar sem abrir porta.
  Lembre que CORS não bloqueia a execução no servidor; o teste verifica a
  resposta do navegador, e a autorização real fica para o passo 3.

  <InteractiveCodeSnippet
      src="code/mod17/lab/passo-2-segredos-headers.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  debug oculta segredo: true
  segredos expostos sob demanda: db=true jwt=true
  origem permitida: 200 | allow-origin=https://app.exemplo.com
  headers: nosniff | DENY | no-referrer | no-store | default-src 'none'; frame-ancestors 'none'
  origem bloqueada: sem allow-origin=true
  preflight: 200 | metodos=GET,POST | headers=content-type,authorization
  corpo: []
  ```

  Se a requisição for realmente barrada por CORS no navegador, o cliente
  recebe erro de rede; no servidor, o status continua sendo da rota. Por isso o
  teste verifica a presença ou ausência do header.

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod17/lab/passo-2-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-3" label="3 · Login, JWT e papéis">

  **Objetivo:** cadastrar usuários com Argon2id, emitir JWT no login, validar
  no extractor e distinguir `401`, `403` e `201`.

  **Tarefas:**

  1. Crie `lab_seg.usuarios` e insira `maria` (`admin`) e `joao` (`usuario`)
     com hashes Argon2id gerados a cada execução.
  2. Implemente `POST /login` com `LoginDto`; compare senha com Argon2id e
     devolva `credenciais invalidas` tanto para senha errada quanto para
     usuário inexistente, verificando um hash falso nesse último caso.
  3. Emita JWT HS256 com `sub`, `papel`, `iss`, `aud` e `exp` de 1 hora.
  4. Implemente o extractor `Autenticado` e proteja `GET /produtos` e
     `POST /produtos`; apenas admin pode criar produto.
  5. Teste: login dos dois usuários, senha errada, usuário inexistente, sem
     token, usuário comum tentando criar, admin criando, token adulterado e
     listagem autenticada.

  **Dica:** o `POST /produtos` usa `#[serde(rename_all = "camelCase")]` para
  aceitar `precoCentavos`. Sem isso o campo falta e o `axum` devolve `422`
  antes de chegar à verificação de papel. Altere só um caractere da assinatura
  do token para gerar o caso adulterado.

  <InteractiveCodeSnippet
      src="code/mod17/lab/passo-3-auth.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  login admin: 200
  login usuario: 200
  senha errada: 401 | credenciais invalidas
  usuario inexistente: 401 | credenciais invalidas
  produto sem token: 401 | token ausente
  produto com usuario comum: 403 | permissao insuficiente
  produto com admin: 201 | {"criado_por":"maria","nome":"Webcam","sku":"SKU-300"}
  token adulterado: 401 | token invalido
  admin listou: 200 | usuario=maria papel=admin
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod17/lab/passo-3-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-4" label="4 · Logs redigidos e auditoria">

  **Objetivo:** registrar log estruturado e auditoria sem expor senha nem
  token, e provar isso por asserção sobre a saída capturada.

  **Tarefas:**

  1. Crie `lab_seg.auditoria` com `ator`, `acao`, `recurso`, `resultado` e
     `criado_em`.
  2. Instrumente `criar_produto` com `#[tracing::instrument(skip(...))]`,
     deixando no span apenas campos seguros.
  3. Grave uma linha de auditoria para sucesso (`SKU-200`) e uma para
     rejeição (`SKU-201` com preço zero).
  4. Capture os logs do `tracing_subscriber` em memória, imprima os eventos e
     verifique que a senha e o token sentinela não aparecem.
  5. Consulte a auditoria e imprima os dois eventos na ordem de inserção.

  **Dica:** `skip(pool, senha, token, preco_centavos)` remove argumentos do
  span; `usuario`, `sku` e o motivo categorizado ficam. Crie o schema e a
  tabela checando `information_schema`/`to_regclass` em vez de rodar
  `CREATE SCHEMA IF NOT EXISTS` a cada execução.

  <InteractiveCodeSnippet
      src="code/mod17/lab/passo-4-auditoria.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  debug redigido: true
  registro sucesso: sucesso
  registro rejeitado: rejeitado
  INFO criar_produto{usuario="maria" sku="SKU-200"}: produto criado
   WARN criar_produto{usuario="maria" sku="SKU-201"}: produto rejeitado motivo="preco invalido"
  log contem senha: false
  log contem token: false
  auditoria: 2 eventos
  - maria | produto.criado | SKU-200 | sucesso
  - maria | produto.rejeitado | SKU-201 | rejeitado
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod17/lab/passo-4-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>
</Tabs>

## Validação final de dependências

Copie o `deny.toml` da [aula 4](./4-auditoria-hardening.md) para a raiz da
crate, garanta o campo `license = "MIT"` no `Cargo.toml` e rode:

```bash showLineNumbers
cargo generate-lockfile
cargo deny check
```

O resultado esperado é que os quatro checks passem:

```text
advisories ok, bans ok, licenses ok, sources ok
```

Se o `cargo-deny` avisar sobre licenças permitidas que não apareceram na árvore
(`license-not-encountered`), isso é apenas configuração folgada; o comando
continua passando. Um `FAILED` em licença, advisory ou source precisa ser
resolvido antes do merge.

## Critérios de aceite

- [ ] cada passo compila sem warnings e roda sem intervenção;
- [ ] a saída é exatamente a esperada em execuções repetidas;
- [ ] o passo 1 prova que `lab_app` faz DML e recebe `42501` no DDL;
- [ ] o passo 2 não devolve `Access-Control-Allow-Origin` para origem fora da
      allowlist e devolve os headers de segurança;
- [ ] o passo 3 devolve `401` para ausência/adulteração e `403` para papel
      insuficiente, sem confundir os códigos;
- [ ] o passo 4 grava 2 eventos de auditoria e a saída capturada não contém a
      senha nem o token sentinela;
- [ ] os dados de teste são limpos ou recriados antes de cada execução;
- [ ] `cargo deny check` termina com os quatro checks ok.

## Erros comuns

| Sintoma | Causa provável | Correção |
| --- | --- | --- |
| `password authentication failed for user "lab_app"` | role não foi criada ou senha diferente | rode o passo 1 com `DATABASE_URL` administrativo antes |
| `permission denied for schema lab_seg` | grant de `USAGE` ausente | conceda `USAGE` a `lab_app` no passo 1 |
| `permission denied for table produtos` | grants de DML ausentes | conceda `SELECT, INSERT, UPDATE, DELETE` |
| `DML permitido=false` | linha `SKU-100` já existia | o passo 1 limpa os SKUs de teste antes de inserir |
| `produto com usuario comum` retorna `422` | corpo JSON não bate com o DTO | use `precoCentavos` ou `rename_all = "camelCase"` |
| `CryptoProvider` em panic | `jsonwebtoken` sem feature de criptografia | habilite `rust_crypto` no `Cargo.toml` |
| log contém senha | `#[instrument]` sem `skip` | remova senha e token do span |
| `cargo deny` falha em licença | `license` ausente no pacote raiz | declare `license = "MIT"` ou ajuste a política |

## Aplicando no `catalogo-api`

No workspace real, cada passo vira parte de um módulo do serviço:

```text
catalogo/
├── deny.toml                 # politica de advisories, bans, licencas e sources
├── Cargo.lock                # versionado para auditoria reproduzivel
└── crates/
    ├── catalogo-core/        # validacao de dominio, DTOs e regras
    └── catalogo-api/
        ├── src/
        │   ├── main.rs       # composition root e camadas do router
        │   ├── api/
        │   │   ├── auth.rs   # login, Argon2id, JWT e extractor
        │   │   ├── produtos.rs
        │   │   └── erros.rs  # resposta generica + log correlacionado
        │   ├── config.rs     # segredos em SecretBox
        │   └── repo.rs       # queries com binds e role sem DDL
        └── migrations/       # DDL aplicado pelo role migrador
```

Checklist de integração:

- [ ] `POST /produtos` valida DTO antes de chamar o repositório e usa
      `DefaultBodyLimit` adequado;
- [ ] queries usam binds; nenhuma ordenação externa é concatenada em SQL;
- [ ] `DATABASE_URL` de runtime usa role sem DDL; migrations usam outro role;
- [ ] `Config` usa `SecretBox`; `Debug` da configuração nunca mostra segredo;
- [ ] `CorsLayer` lista origens conhecidas e os headers de segurança cobrem
      também respostas de erro;
- [ ] `POST /login` responde igual para usuário inexistente e senha errada;
- [ ] `401` e `403` têm significados distintos e testados;
- [ ] logs usam `skip` e não imprimem header `Authorization`, cookie ou corpo;
- [ ] auditoria fica em tabela separada, com leitura restrita;
- [ ] `cargo deny check` roda no CI e o build de release usa `--locked`.

## Desafio extra (opcional)

1. Adicione um extractor `Admin` que envolva `Autenticado` e devolva `403`
   automaticamente, migrando `criar_produto` para usá-lo.
2. Escreva um teste de integração que capture logs JSON com `MakeWriter` e
   falhe se aparecer qualquer header `Authorization` ou `Cookie`.
3. Adicione `tower_http::limit::RequestBodyLimitLayer` com um limite menor para
   as rotas de escrita e teste a resposta `413 Payload Too Large`.

<LessonComplete
    moduleId="rust-middle-module-7"
    lessonId="6-laboratorio"
/>

O módulo fecha com revisão, quiz e certificado: [Conclusão](./7-conclusao.md).
