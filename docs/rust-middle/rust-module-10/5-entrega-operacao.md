---
sidebar_position: 5
sidebar_label: 5. Entrega contínua e operação
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Entrega contínua e operação

## Objetivo

- separar integração contínua de entrega contínua e explicar o que cada uma
  garante;
- publicar uma imagem versionada no GHCR a partir de uma tag, com digest
  rastreável;
- usar environments, secrets e OIDC para que o deploy não dependa de chave de
  longa duração;
- rodar migração operacional com `sqlx migrate` de forma compatível com o
  código em execução;
- executar smoke test depois do deploy e acionar rollback quando ele falha.

<LessonFigure
    name="cargo"
    alt="Ferris empilhando contêineres numerados em uma esteira que passa por um portão de liberação marcado como produção."
    caption="Entrega contínua é a mesma esteira para todo mundo: tag, imagem, migração, deploy e verificação."
    size="small"
    align="right"
/>

O Módulo 09 do básico mostrou como gerar uma imagem Docker e publicá-la no
GHCR. Aqui a imagem deixa de ser o fim do processo e passa a ser uma peça de
uma esteira: a tag dispara build, a imagem recebe digest, a migração roda antes
do deploy, o ambiente pede aprovação, o smoke test confirma a saúde e, se
falhar, a versão anterior volta.

A diferença entre integrar e entregar é a pergunta que cada etapa responde.
Integração contínua responde "a mudança está correta?". Entrega contínua
responde "esta versão específica pode substituir a que está rodando, e como
volto atrás se a resposta for não?". A resposta vem de rastreabilidade e de um
procedimento de reversão testado, não de confiança.

## O caminho de uma versão

```mermaid
flowchart LR
    T["Tag vX.Y.Z"] --> B["Build e testes"]
    B --> I["Imagem com digest"]
    I --> R["Push no GHCR"]
    R --> M["Migracao operacional"]
    M --> D["Deploy em ambiente protegido"]
    D --> S["Smoke test e readiness"]
    S -- "ok" --> P["Versao ativa"]
    S -- "falha" --> RB["Rollback para digest anterior"]
```

Cada seta só avança quando a anterior deu certo. O que interessa observar:

- a imagem é construída **uma vez** e promovida entre ambientes, não
  reconstruída por ambiente;
- a migração é um passo próprio, separado do deploy das réplicas;
- o deploy acontece em um environment do GitHub Actions, com regra de
  aprovação, quando for produção;
- o smoke test é um portão: se ele falhar, o rollback é automático ou a
  liberação é interrompida, nunca "verificamos depois".

## Release, tag e versão

O ponto de partida é uma tag no commit aprovado na `main`. O número da tag deve
casar com a versão do binário. Em Rust, o `Cargo.toml` declara `version`, e o
binário pode expô-la:

```rust showLineNumbers
fn versao() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
```

Um teste simples na aula de qualidade e um endpoint `/version` garantem que a
imagem em produção é a que você pensa que é. A tag `v1.4.0` dispara o workflow
de entrega; o commit que ela aponta já passou por `fmt`, `clippy`, testes,
cobertura e auditoria no pull request. Reexecutar a suíte inteira na tag é
aceitável e comum, mas o número da versão não deve ser alterado pelo pipeline:
o `Cargo.toml` é a fonte da verdade e o workflow apenas confere a igualdade.

## Build e publicação da imagem

Reaproveite a imagem multi-stage do Módulo 10 do básico, com duas adaptações
para entrega: o build aproveita o cache do Buildx e a imagem recebe metadados
de origem. O job precisa de permissões específicas para publicar no GHCR:

```yaml showLineNumbers
permissions:
  contents: read

jobs:
  publicar:
    runs-on: ubuntu-latest
    timeout-minutes: 30
    permissions:
      contents: read
      packages: write
    steps:
      - uses: actions/checkout@v4

      - name: Configura Buildx
        uses: docker/setup-buildx-action@v3

      - name: Login no GHCR
        uses: docker/login-action@v3
        with:
          registry: ghcr.io
          username: ${{ github.actor }}
          password: ${{ secrets.GITHUB_TOKEN }}

      - name: Construir e publicar
        uses: docker/build-push-action@v6
        with:
          push: true
          tags: |
            ghcr.io/${{ github.repository }}/catalogo-api:${{ github.ref_name }}
            ghcr.io/${{ github.repository }}/catalogo-api:sha-${{ github.sha }}
          labels: |
            org.opencontainers.image.revision=${{ github.sha }}
            org.opencontainers.image.version=${{ github.ref_name }}
          cache-from: type=gha
          cache-to: type=gha,mode=max
          provenance: true
```

Três pontos práticos:

- **`GITHUB_TOKEN`** é efêmero e emitido pelo próprio runner. Ele substitui um
  PAT de longa duração para publicar no GHCR e só tem o escopo declarado
  (`packages: write` no job).
- **Digest** é o identificador imutável da imagem. A tag pode apontar para outra
  imagem amanhã; o digest não. O deploy de produção deve referenciar
  `ghcr.io/.../catalogo-api@sha256:...`, e não apenas a tag.
- **Cache do Buildx** (`type=gha`) reduz o tempo de build sem publicar camada
  intermediária com segredo. Nunca passe segredo em `ARG` de build; o histórico
  da imagem preserva `ARG`.

O `provenance: true` anexa atestação de origem ao manifesto, útil para saber
qual commit e qual workflow produziram a imagem. O passo de deploy pode fazer
o `docker pull` pelo digest antes de trocar a versão ativa.

## Environments, secrets e OIDC

O deploy de produção não deve ser apenas mais um job que roda em qualquer
push. No GitHub, um **environment** agrupa regras de proteção: revisores
obrigatórios, branches permitidas, espera e secrets próprios daquele ambiente.
No job, basta declarar:

```yaml showLineNumbers
  deploy:
    runs-on: ubuntu-latest
    needs: publicar
    if: startsWith(github.ref, 'refs/tags/v')
    environment:
      name: producao
      url: https://catalogo.exemplo.com
    timeout-minutes: 20
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@v4

      - name: Autentica na nuvem com OIDC
        uses: aws-actions/configure-aws-credentials@v4
        with:
          role-to-assume: arn:aws:iam::123456789012:role/catalogo-deploy
          aws-region: sa-east-1

      - name: Resolve o digest publicado
        id: imagem
        run: |
          echo "digest=$(docker buildx imagetools inspect \
            ghcr.io/${{ github.repository }}/catalogo-api:${{ github.ref_name }} \
            --format '{{json .Manifest.Digest}}' | tr -d '\"')" >> "$GITHUB_OUTPUT"

      - name: Aplica a nova revisao
        run: ./scripts/deploy.sh \
          "ghcr.io/${{ github.repository }}/catalogo-api@${{ steps.imagem.outputs.digest }}"
```

`environment: producao` faz o GitHub pedir a aprovação configurada antes de
expor os secrets do ambiente. Ainda assim, a escolha mais segura para nuvem é
**OIDC**: em vez de guardar `AWS_ACCESS_KEY_ID` e `AWS_SECRET_ACCESS_KEY` como
secret, o job pede um token OIDC ao GitHub (`id-token: write`) e troca por uma
credencial temporária assumindo uma role. O provedor de identidade confia no
token do repositório e no ambiente, e a credencial expira em minutos.

Duas regras fecham o desenho:

- secrets de produção ficam só no environment `producao`, nunca no environment
  de homologação nem em repositório de fork;
- o job de deploy não recebe `packages: write`, e o job de build não recebe
  `id-token: write`; cada um tem só a permissão que usa.

:::info[Alternativa sem nuvem]
Se o destino for um servidor próprio, o mesmo desenho vale trocando a role OIDC
por uma chave SSH ou um token de registry. O que não muda é separar credencial
por ambiente, pedir aprovação e nunca deixar segredo de produção acessível a
pull request não confiável.
:::

## Migração operacional com `sqlx`

Autoria de migrations não é o foco deste módulo; o que importa aqui é como a
migração entra na entrega sem derrubar a versão que já está rodando. O
`sqlx-cli` traz os comandos operacionais:

```bash showLineNumbers
# consulta o estado das migrations aplicadas e pendentes
sqlx migrate info --source migrations

# aplica apenas as pendentes
sqlx migrate run --source migrations
```

Em um job de CI, `sqlx migrate info --source migrations` mostra o que está
aplicado no banco de destino antes do deploy e serve de diagnóstico quando uma
migração fica pendente. O `sqlx migrate run` deve rodar em um passo próprio,
uma vez por entrega, antes de trocar as réplicas. Se o build usar `query!` ou
`query_as!` macro, a pasta `.sqlx` com o cache offline precisa estar
atualizada; `cargo sqlx prepare --check --workspace` valida isso sem apontar
para um banco, e o CI de qualidade pode rodá-lo com `SQLX_OFFLINE=true`.

A regra de ouro é compatibilidade para a frente e para trás durante a janela de
deploy. O código novo precisa funcionar no schema antigo, e o código antigo
precisa continuar funcionando no schema novo. Na prática, isso vira o padrão
expandir e contrair:

1. migração adiciona coluna nova, nullable ou com default, sem remover nada;
2. deploy do código que escreve nas duas formas ou lê a nova com fallback;
3. depois que todas as réplicas rodam a versão nova, uma nova migração remove
   a coluna antiga, em outra entrega.

Renomear ou dropar coluna no mesmo deploy que muda o código quebra a versão
anterior e torna o rollback impossível sem restaurar banco. Evite migração
destrutiva no mesmo passo do deploy. No Postgres, a maior parte do DDL é
transacional, mas `CREATE INDEX` sem `CONCURRENTLY` bloqueia escritas em tabela
grande; decida isso na autoria, não no pipeline.

Se o deploy roda em várias réplicas e a migração é executada no start da
aplicação, duas réplicas podem competir. Rodar a migração como passo único
antes de atualizar as réplicas evita a corrida. Para bancos grandes que pedem
zero downtime, trate o passo de migração lento como trabalho separado, fora da
janela normal de deploy.

## Smoke test pós-deploy

O smoke test confirma que a versão nova está de pé e respondendo ao mínimo. Ele
não substitui testes; só responde "o processo subiu, serve HTTP e alcança as
dependências essenciais?". O exemplo usa apenas a biblioteca padrão para
funcionar em imagens mínimas sem `curl`:

<InteractiveCodeSnippet
    src="code/mod30/smoke-test.rs"
    allowExecute={false}
    allowEdit={false} />

Compile e rode apontando para a URL do ambiente:

```bash showLineNumbers
cargo run --bin aula-smoke-test -- https://catalogo.exemplo.com
```

Saída esperada com o serviço saudável:

```text
smoke ok: HTTP/1.1 200 OK
```

O smoke test termina com código `0` em sucesso e `1` em falha, o que permite
usá-lo direto no workflow depois do deploy. No exemplo abaixo, `scripts/smoke.sh`
é um invólucro fino que chama o binário compilado e repassa o código de saída.
Vá além de checar o status `200`:
`/health` deve refletir readiness real, com conexão ao Postgres essencial e sem
exigir o Redis opcional, como você viu no Módulo 09. Um health check que sempre
devolve `200` transforma o smoke test em teatro.

O workflow encadeia a verificação:

```yaml showLineNumbers
      - name: Smoke test
        id: smoke
        run: |
          for tentativa in 1 2 3 4 5; do
            if ./scripts/smoke.sh "https://catalogo.exemplo.com"; then
              exit 0
            fi
            sleep 5
          done
          exit 1
```

As repetições cobrem o tempo entre o deploy e a instância ficar pronta. Se
mesmo assim falhar, o próximo passo é o rollback, não um retry infinito.

## Rollback

Rollback só é confiável quando a versão anterior ainda pode rodar contra o
schema atual. O procedimento mínimo tem três partes:

- **guardar o digest ativo:** antes de trocar, registre o digest da revisão
  atual em um arquivo ou variável de ambiente do ambiente;
- **voltar para o digest anterior:** reaplique a revisão antiga apontando para
  o digest salvo, nunca para a tag, que pode ter mudado;
- **verificar de novo:** rode o smoke test na versão restaurada.

Em workflow, isso pode ser um passo no `if: failure()` do job de deploy ou um
workflow manual com `workflow_dispatch` que recebe o digest de destino. O
importante é que o rollback não dependa de alguém lembrar o hash nem de
rebuildar a imagem. Se a versão nova aplicou uma migração destrutiva e
incompatível, o rollback do binário não resolve; por isso a migração compatível
é parte do desenho de reversão, não um detalhe de banco.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| produção roda commit diferente da tag | imagem reconstruída por ambiente | construa uma vez e promova por digest |
| deploy feito por tag que mudou | tag mutável usada em produção | referencie `@sha256:...` no deploy |
| secret de produção exposto em PR | environment sem regra de proteção | restrinja branch, revisor e ambiente |
| chave da nuvem vaza | credencial de longa duração em secret | use OIDC com `id-token: write` e role |
| job de build com permissão demais | `permissions: write-all` no topo | declare permissão mínima por job |
| deploy passa e API sai do ar | smoke test ausente ou health sempre `200` | smoke real em `/health` e repetição curta |
| rollback falha | tag sobrescrita ou schema incompatível | salve digest anterior e mantenha migração compatível |
| migração derruba a versão antiga | renomear ou dropar coluna no mesmo deploy | expandir e contrair em entregas separadas |
| duas réplicas migram ao mesmo tempo | migração no start de cada réplica | rode `sqlx migrate run` uma vez antes do deploy |
| CI compila mas falha na imagem | `SQLX_OFFLINE` sem `.sqlx` atualizado | `cargo sqlx prepare --check` no pipeline |
| cache de build contém segredo | segredo passado em `ARG` | injete em runtime, nunca no build |

## Resumo

- Integração contínua prova que a mudança está correta; entrega contínua prova
  que a versão pode substituir a ativa e que há reversão segura.
- A imagem é construída uma vez, identificada por digest e promovida entre
  ambientes; o número de versão vem do `Cargo.toml` e da tag.
- Environment protege o deploy com aprovação e secrets próprios; OIDC substitui
  credencial de longa duração na nuvem; cada job recebe a permissão mínima.
- `sqlx migrate info` e `sqlx migrate run` entram como passo operacional único
  antes das réplicas; o schema evoluí com expandir e contrair para permitir
  rollback.
- Smoke test verifica readiness real depois do deploy; falha aciona rollback
  para o digest anterior, que precisa continuar compatível com o banco.
- O pipeline termina com versão ativa, verificada e reversível, não apenas com
  código compilado.

Você fechou as cinco aulas. Aplique o conjunto nas quatro etapas do
[laboratório](./6-laboratorio.md) e siga para a [conclusão](./7-conclusao.md)
com quiz e certificado.

<LessonComplete
    moduleId="rust-middle-module-10"
    lessonId="5-entrega-operacao"
/>
