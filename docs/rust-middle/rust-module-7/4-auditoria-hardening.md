---
sidebar_position: 4
sidebar_label: 4. Auditoria e hardening
---

import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Auditoria de dependências e hardening

## Objetivo

- diferenciar `cargo audit` de `cargo deny` e usar cada um no momento certo;
- configurar `deny.toml` com advisories, bans, licenses e sources;
- rodar `cargo deny check` no CI e falhar o build quando a política quebrar;
- aplicar um checklist de hardening que vai além das dependências.

<LessonFigure
    name="seguranca"
    alt="Ferris auditando uma pilha de caixas de dependências com uma lupa e um checklist de segurança."
    caption="Dependência entra no seu binário: licença, origem e vulnerabilidade também são sua responsabilidade."
    size="small"
    align="right"
/>

O Módulo 08 do básico já apresentou `cargo audit` como verificação rápida de
vulnerabilidades conhecidas. Aqui a auditoria vira política de build. O
`cargo audit` consulta o RustSec Advisory Database usando o `Cargo.lock` e
aponta crates afetados por advisories. O `cargo deny` faz isso e mais três
verificações no mesmo comando: crates proibidos ou duplicados, licenças fora da
allowlist e fontes que não sejam o registro aprovado.

| Ferramenta | Verifica | Quando usar |
| --- | --- | --- |
| `cargo audit` | advisories do RustSec em `Cargo.lock` | checagem rápida local ou pipeline simples |
| `cargo deny` | advisories, bans, licenses e sources | política completa de supply chain no CI |

## `deny.toml` na prática

O arquivo fica na raiz do workspace e é lido pelo `cargo deny`. Os quatro
blocos abaixo cobrem o mínimo para um serviço:

```toml showLineNumbers
[graph]
targets = ["x86_64-unknown-linux-gnu"]
all-features = true

[advisories]
unmaintained = "all"
unsound = "all"
ignore = []

[bans]
multiple-versions = "warn"
wildcards = "deny"

[licenses]
confidence-threshold = 0.93
allow = [
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "MIT",
    "Unicode-3.0",
    "Zlib",
]

[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["https://github.com/rust-lang/crates.io-index"]
```

O que cada bloco controla:

- **advisories:** falha em vulnerabilidade conhecida e em crate sem manutenção
  ou com código inseguro (`unmaintained = "all"`, `unsound = "all"`). Um
  `ignore` só entra com justificativa, responsável e prazo para remover; sem
  isso a lista vira desculpa permanente.
- **bans:** `wildcards = "deny"` recusa dependência com versão `*`, que pode
  mudar sem revisão. `multiple-versions = "warn"` avisa quando duas versões do
  mesmo crate aparecem na árvore; no início é aviso, em bases maduras pode
  virar `deny` com `skip` justificado. Você também pode banir um crate
  específico, por exemplo `deny = [{ crate = "openssl", use-instead = "rustls" }]`.
- **licenses:** permite apenas licenças compatíveis com a política do produto.
  `confidence-threshold` evita aceitar licença inferida com pouca certeza. O
  próprio crate do workspace precisa declarar `license` no `Cargo.toml`; sem
  isso o check de licença acusa `unlicensed` para o pacote raiz.
- **sources:** só aceita crates do registro configurado. Um Git fork ou
  registro privado precisa de allowlist explícita e revisão, o que dificulta
  dependência trazida por engano.

Instale e rode localmente:

```bash showLineNumbers
cargo install cargo-audit --locked
cargo install cargo-deny --locked
cargo audit
cargo deny check
```

A saída resumida de uma árvore aprovada termina com uma linha por check:

```text
advisories ok, bans ok, licenses ok, sources ok
```

Use `cargo deny check advisories`, `cargo deny check licenses` ou outro nome
para rodar só um dos checks enquanto ajusta a configuração. `cargo deny init`
gera um arquivo de partida; revise as opções em vez de aceitar tudo sem ler.

## Pipeline no CI

O check precisa rodar em todo pull request e push para a branch principal. O
workflow mínimo usa a action oficial e o `Cargo.lock` versionado:

```yaml showLineNumbers
name: seguranca

on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read

jobs:
  deny:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: EmbarkStudios/cargo-deny-action@v2.1.5
        with:
          command: check
```

O `Cargo.lock` deve estar commitado para a aplicação. Sem lockfile, o resultado
muda a cada execução e o advisory não fica reproduzível. Em builds de release,
use `cargo build --locked` para garantir que o binário saiu exatamente das
versões auditadas. Atualizações de dependência (Dependabot, Renovate ou
`cargo update`) entram como PR normal e passam pelo mesmo check; quando uma
atualização corrige uma vulnerabilidade, trate como prioridade.

```mermaid
flowchart LR
    L["Cargo.lock"] --> C["cargo deny check"]
    D["deny.toml"] --> C
    C --> A["advisories"]
    C --> B["bans"]
    C --> LIC["licenses"]
    C --> S["sources"]
    A --> R{"todos ok?"}
    B --> R
    LIC --> R
    S --> R
    R -->|"sim"| M["merge liberado"]
    R -->|"nao"| F["CI falha e abre correcao"]
```

## Checklist de hardening

Auditoria de dependências é um item do checklist, não o checklist inteiro.
Para o `catalogo-api` em produção, revise pelo menos:

- [ ] entrada validada na fronteira, com `DefaultBodyLimit` reduzido onde cabe;
- [ ] queries com binds e ordenação por allowlist; nenhuma string externa vira
      SQL;
- [ ] role da aplicação sem DDL, sem ser dono do schema, com senha rotacionável;
- [ ] segredos fora do repositório, em `SecretBox`, expostos só no ponto de uso;
- [ ] senhas com Argon2id e salt por senha; JWT com expiração curta e chaves
      fortes;
- [ ] `401` para credencial inválida e `403` para falta de permissão;
- [ ] CORS por allowlist e headers de segurança em todas as respostas;
- [ ] TLS terminado no proxy, HSTS configurado lá, e nenhum tráfego sensível
      em HTTP puro;
- [ ] respostas de erro genéricas em `500`, sem stack trace, SQL ou path;
- [ ] rate limit e timeout de requisição configurados no proxy ou na aplicação;
- [ ] logs estruturados sem senha, token, cookie ou PII; trilha de auditoria
      separada e com retenção definida;
- [ ] container roda como usuário sem privilégio, com sistema de arquivos
      somente leitura quando possível;
- [ ] `cargo deny check` no CI e `Cargo.lock` versionado;
- [ ] plano de rotação de segredos e de resposta a incidente escrito.

Nenhum item isolado garante segurança. O valor está em transformar cada um em
um teste ou uma verificação automática que falha quando alguém regride.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `unlicensed` para o pacote do workspace | falta `license` no `Cargo.toml` | declare a licença ou trate o crate privado na política |
| CI passa com advisory novo | lockfile fora do repositório ou check não roda em PR | versione `Cargo.lock` e rode `cargo deny check` em `pull_request` |
| `licenses FAILED` após adicionar crate | licença nova fora da allowlist | avalie a licença e decida consciente, sem liberar `*` |
| `wildcards` ou `bans` falhando | dependência com versão aberta ou crate banido | fixe versão compatível ou substitua o crate |
| `ignore` eterno em `advisories` | exceção sem prazo | registre motivo, responsável e data de revisão |
| binário de release diferente do auditado | build usou resolução nova | `cargo build --locked` e lockfile commitado |
| segredo em Dockerfile ou build arg | valor embutido em camada de imagem | injete em runtime por secret manager ou variável protegida |

## Resumo

- `cargo audit` consulta advisories do RustSec; `cargo deny` adiciona bans,
  licenças e fontes em uma política única.
- `deny.toml` cobre `advisories`, `bans`, `licenses` e `sources`; exceções têm
  dono e prazo.
- O check roda no CI em todo PR, com `Cargo.lock` versionado e `--locked` no
  build de release.
- Hardening é um checklist vivo: cada item deve virar teste, camada ou
  verificação automática.

<LessonComplete
    moduleId="rust-middle-module-7"
    lessonId="4-auditoria-hardening"
/>

A política de dependências está no CI. Falta garantir que os logs não virem
uma cópia não autorizada dos dados: [Logs sem segredos nem
PII](./5-logs-sem-segredos.md).
