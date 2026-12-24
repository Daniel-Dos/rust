---
sidebar_position: 4
sidebar_label: 4. Configuração tipada
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Configuração tipada

## Objetivo

- modelar a configuração em uma struct validada na subida da aplicação;
- definir precedência previsível entre defaults, arquivos por ambiente,
  sobrescrita local e variáveis de ambiente;
- escolher o arquivo de ambiente com uma allowlist validada antes de montar o
  builder;
- usar `config` 0.15 com `Config::builder().add_source(...)`;
- manter segredos fora do repositório e fora dos logs.

<LessonFigure
    name="seguranca"
    alt="Ferris protegendo um cadeado e arquivos de configuração, com variáveis de ambiente ao redor."
    caption="Configuração validada cedo evita falha tardia; segredo nunca vai para o log."
    size="small"
    align="right"
/>

`std::env::var("DATABASE_URL")` espalhado pelo código tem três problemas:
falha no meio de uma requisição, não valida tipos e vaza segredo em qualquer
`Debug`. A configuração deve ser carregada **uma vez**, na subida, e virar um
tipo com campos explícitos.

## Precedência e tipos

O crate `config` 0.15 junta origens em uma árvore chave/valor e depois
desserializa essa árvore em uma struct com `serde`. A ordem recomendada é:

| Ordem | Origem | Exemplo | Observação |
| --- | --- | --- | --- |
| 1 | defaults do código (`serde(default = "...")`) | `pool_max = 5` | base segura para desenvolvimento |
| 2 | arquivo base | `config/default.toml` | valores compartilhados e versionados |
| 3 | arquivo do ambiente escolhido | `config/{ambiente}.toml` | `desenvolvimento`, `teste` ou `producao` |
| 4 | sobrescrita local | `config/local.toml` | opcional, ignorado no Git e fora de produção |
| 5 | variáveis de ambiente | `CATALOGO__PORTA=9090` | sobrescreve arquivos |

Chamadas `add_source` posteriores sobrescrevem as anteriores. Os defaults de
`ConfigBuilder` vêm primeiro; se você usar `set_default`/`set_override`, eles
têm posições próprias, mas o fluxo com `add_source` é mais claro e é a API
recomendada na 0.15.

```toml showLineNumbers
# config/default.toml
porta = 3000
pool_max = 5
pool_timeout_ms = 3000
```

```bash showLineNumbers
# Ambiente: prefixo CATALOGO + separador __ para campos aninhados.
export CATALOGO__DATABASE_URL='postgres://catalogo:senha@localhost:5432/catalogo'
export CATALOGO__PORTA=8080
export CATALOGO__POOL_MAX=10
```

Com `Environment::with_prefix("CATALOGO").separator("__")`, o separador do
prefixo também passa a ser `__` (ele usa o separador configurado quando não há
`prefix_separator` explícito). Por isso a variável é `CATALOGO__PORTA`, e não
`CATALOGO_PORTA`. Em estruturas aninhadas, `CATALOGO__POOL__MAX` vira
`pool.max`.

## Arquivos por ambiente e como escolher

O arquivo de ambiente não é escolhido por adivinhação nem por uma string livre:
`CATALOGO__AMBIENTE` é lido **antes** do builder, validado contra o enum
`Ambiente` e convertido em um caminho fixo por `Ambiente::arquivo()`.

```text
config/
├── default.toml          # base versionada
├── desenvolvimento.toml  # versionado
├── teste.toml            # versionado
├── producao.toml         # versionado, só valores não sensíveis
└── local.toml            # sobrescrita de máquina, gitignored
```

```toml showLineNumbers
# config/desenvolvimento.toml (versionado)
ambiente = "desenvolvimento"
porta = 3000
database_url = "postgres://catalogo:catalogo@localhost:5432/catalogo"
```

```toml showLineNumbers
# config/producao.toml (versionado, sem senha real)
ambiente = "producao"
porta = 8080
pool_max = 20
pool_timeout_ms = 5000
database_url = "postgres://catalogo@db.exemplo/catalogo"
```

```bash showLineNumbers
# Sem CATALOGO__AMBIENTE: desenvolvimento.
cargo run

# Carrega config/producao.toml; a URL completa com credenciais vem do ambiente.
CATALOGO__AMBIENTE=producao \
  CATALOGO__DATABASE_URL='postgres://catalogo:senha@db.exemplo/catalogo' \
  cargo run

# teste carrega config/teste.toml; a variável de porta vence o arquivo.
CATALOGO__AMBIENTE=teste CATALOGO__PORTA=9090 cargo run
```

A allowlist é uma proteção de caminho e de operação. O valor digitado nunca é
concatenado em `config/{valor}.toml`, então `CATALOGO__AMBIENTE=../segredo`
não vira leitura de arquivo arbitrário; e um erro de digitação como `prod`
falha na subida com `ambiente desconhecido`, em vez de carregar silenciosamente
o ambiente errado.

`config/local.toml` é opcional, fica no `.gitignore` e só é adicionado ao
builder quando o ambiente não é `producao`. Em produção, o bloco que leria esse
arquivo nem é executado: ajustes de máquina não podem alterar o serviço.

## Carregando em um tipo

<InteractiveCodeSnippet
    src="code/mod15/config-tipada.rs"
    allowExecute={false}
    allowEdit={false} />

O que o código garante:

- `ambiente_ativo()` lê `CATALOGO__AMBIENTE` (ou assume `desenvolvimento`) e
  aceita só `desenvolvimento`, `teste` ou `producao`; qualquer outro valor
  falha antes de abrir arquivos, e `Ambiente::arquivo()` só devolve caminhos
  conhecidos.
- O builder adiciona `config/default.toml`, o arquivo do ambiente escolhido,
  `config/local.toml` (exceto em produção) e, por último, as variáveis de
  ambiente. Cada camada posterior sobrescreve as anteriores.
- `try_deserialize::<AppConfig>()` só devolve `AppConfig` se todo campo
  obrigatório existir e os tipos baterem. `porta` é `u16`, `pool_max` é `u32`;
  `"abc"` em `CATALOGO__PORTA` falha na subida, não na primeira requisição.
- `#[serde(default = "...")]` cobre `pool_max` e `pool_timeout_ms` com valores
  seguros quando nenhum arquivo ou variável os define.
- `#[serde(deny_unknown_fields)]` transforma `CATALOGO__MOEDA` em erro de
  configuração. É melhor falhar do que descobrir depois que a variável foi
  ignorada por causa de um erro de digitação.
- `try_parsing(true)` faz `Environment` interpretar `"true"`, `"10"` e
  `"3.5"` como bool, inteiro e float; sem ele tudo chega como string.
- `File::with_name("config/default").required(false)` aceita ausência do
  arquivo e descobre o formato pela extensão (aqui `toml`, habilitado na
  feature do crate). Use `File::new("config/default", FileFormat::Toml)` se
  quiser formato explícito.
- `pool_timeout()` converte milissegundos para `Duration` no ponto de uso.

## Segredos

`database_url` é `Segredo(String)`, um newtype com `Debug` manual que imprime
`Segredo(***)`. Assim `{config:?}` pode ser logado sem risco; o valor real só
sai pelo método `revelar()`, chamado no composition root ao criar o pool. No
repositório:

- versione `config/default.toml`, `config/desenvolvimento.toml`,
  `config/teste.toml` e `config/producao.toml` sem segredos reais;
- em `config/producao.toml`, mantenha só valores não sensíveis, como porta e
  pool; a senha e a URL completa entram por `CATALOGO__DATABASE_URL` ou pelo
  gerenciador de segredos do ambiente;
- ignore `config/local.toml`, `.env` e arquivos com credenciais no `.gitignore`;
  `local.toml` é opcional e não é carregado em produção;
- em produção, prefira variáveis de ambiente injetadas pelo orquestrador ou um
  gerenciador de segredos;
- nunca imprima `DATABASE_URL` nem a struct de configuração "crua" em log de
  inicialização;
- rotacione credenciais e use usuário de banco com menor privilégio.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `ambiente desconhecido: "prod"` | `CATALOGO__AMBIENTE` fora da allowlist | use `desenvolvimento`, `teste` ou `producao` |
| `missing field database_url` | nenhuma origem forneceu o campo | exporte `CATALOGO__DATABASE_URL` ou defina no arquivo do ambiente/local |
| `unknown field moeda` | `deny_unknown_fields` pegou variável não usada | corrija o nome ou remova do ambiente |
| variável de ambiente ignorada | faltou prefixo/separador correto | confira `with_prefix` e `separator`; aqui `CATALOGO__` |
| `invalid type: string "8080"` em `u16` | `try_parsing` desligado ou valor não numérico | ative `try_parsing` e corrija o valor |
| `local.toml` não teve efeito em produção | o arquivo é ignorado de propósito nesse ambiente | use variável de ambiente ou gerenciador de segredos |
| segredo apareceu no log | `Debug` derivado na struct com `String` | encapsule em newtype com `Debug` mascarado |
| `File::with_name` falha ao iniciar | arquivo obrigatório ausente | use `.required(false)` para opcionais |
| feature de formato ausente | `config` sem feature `toml`/`json` | declare `features = ["toml"]` no `Cargo.toml` |

## Resumo

- Carregue configuração uma vez, na subida, em uma struct `Deserialize`.
- A ordem defaults do código, `default.toml`, `{ambiente}.toml`, `local.toml`
  (exceto em produção) e variáveis de ambiente dá precedência previsível;
  `add_source` posterior vence.
- `CATALOGO__AMBIENTE` é lido antes do builder e validado por allowlist; o
  arquivo escolhido é sempre um caminho conhecido.
- `local.toml` é sobrescrita opcional de máquina, fica fora do Git e não é
  carregado em produção.
- `try_deserialize` + `deny_unknown_fields` falham cedo e apontam o campo;
  segredos ficam em ambiente/arquivo ignorado, mascarados em `Debug` e fora
  dos logs.

<LessonComplete
    moduleId="rust-middle-module-5"
    lessonId="4-configuracao-tipada"
/>

A configuração está fora do código; falta transformar falhas de cada camada em
respostas HTTP úteis e seguras: [Erros por camada](./5-erros-por-camada.md).
