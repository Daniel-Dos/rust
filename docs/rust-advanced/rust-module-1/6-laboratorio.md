---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: esqueleto do workspace `armazem`

<div className="row">
<div className="col">

**Objetivo:** montar o workspace `armazem` em quatro etapas cumulativas:
domínio e porta validados, adapter em memória sob contrato, configuração
tipada e composition root com CLI, prontidão e encerramento gracioso.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco montando três caixas de Cargo empilhadas e ligadas por cabos, representando domínio, adapter e CLI."
    caption="Quatro etapas cumulativas: cada uma compila e passa nos próprios testes."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Fronteiras de crates e workspaces](./1-fronteiras-crates.md);
- [Design de API pública e semver](./2-design-api-publica-semver.md);
- [Ownership como fronteira de concorrência](./3-ownership-concorrencia.md);
- [Topologia: monólito modular, atores e supervisão](./4-topologia-atores.md);
- [Operação como requisito de arquitetura](./5-operacao-arquitetura.md).

Crie o workspace com três crates. Os comandos assumem que você está em um
diretório vazio chamado `armazem`:

```bash showLineNumbers
mkdir -p crates
cargo new --lib crates/armazem-core
cargo new --lib crates/armazem-store
cargo new crates/armazem-cli
```

Substitua o `Cargo.toml` da raiz por:

```toml showLineNumbers
[workspace]
members = [
    "crates/armazem-core",
    "crates/armazem-store",
    "crates/armazem-cli",
]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
publish = false
license = "MIT"
rust-version = "1.100"

[workspace.lints.rust]
dead_code = "allow"
unused_imports = "allow"
unused_variables = "allow"
```

O `crates/armazem-core/Cargo.toml` fica sem dependências:

```toml showLineNumbers
[package]
name = "armazem-core"
version.workspace = true
edition.workspace = true
publish.workspace = true
license.workspace = true
rust-version.workspace = true

[lints]
workspace = true
```

O `crates/armazem-store/Cargo.toml` depende do core:

```toml showLineNumbers
[package]
name = "armazem-store"
version.workspace = true
edition.workspace = true
publish.workspace = true
license.workspace = true
rust-version.workspace = true

[lints]
workspace = true

[dependencies]
armazem-core = { path = "../armazem-core" }
```

E o `crates/armazem-cli/Cargo.toml` depende dos dois:

```toml showLineNumbers
[package]
name = "armazem-cli"
version.workspace = true
edition.workspace = true
publish.workspace = true
license.workspace = true
rust-version.workspace = true

[lints]
workspace = true

[dependencies]
armazem-core = { path = "../armazem-core" }
armazem-store = { path = "../armazem-store" }
```

Nenhuma crate externa é necessária. Os arquivos `.rs` iniciais nas abas abaixo
são módulos do workspace; para ver o código no editor, cole o conteúdo no
caminho indicado. A solução de referência também está pronta em
[`avancado/mod19`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod19)
para consulta ou para rodar direto.

:::info[Código inicial e solução]
Os snippets marcados como “inicial” têm `TODO` e não passam nos testes até você
resolver. Os snippets de solução são arquivos completos do workspace; o comando
de cada etapa mostra como validar.
:::

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-avancado-modulo-1" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Domínio e porta" default>

  **Objetivo:** validar `Chave` e `Valor` no construtor e definir a porta
  `Armazem` em `crates/armazem-core/src/lib.rs`.

  **Tarefas:**

  1. Em `Chave::nova`, rejeite texto vazio ou só com espaços e chaves acima de
     `CHAVE_MAX_BYTES` (32 bytes), devolvendo `ErroChave` específico.
  2. Em `Valor::novo`, aceite vazio e rejeite conteúdo acima de
     `VALOR_MAX_BYTES` (4096 bytes).
  3. Implemente `Display + std::error::Error` para `ErroChave`, `ErroValor` e
     `ErroArmazem`, e as conversões `From` para `ErroArmazem`.
  4. Declare `pub trait Armazem: Send + Sync` com `inserir`, `obter`, `remover`
     e `listar(prefixo)`.
  5. Marque `ErroArmazem` com `#[non_exhaustive]` e mantenha os testes de
     validação passando.

  :::tip[Dica]
  Use `texto.trim().is_empty()` para detectar texto vazio ou só com espaços sem
  alocar: `trim()` devolve um `&str` emprestado. `ErroArmazem` é o erro da porta;
  `ErroChave` e `ErroValor` ficam públicos para quem quiser tratar a validação
  diretamente.
  :::

  Código inicial (`crates/armazem-core/src/lib.rs`):

  <InteractiveCodeSnippet
      src="code/mod19/lab/passo-1-core-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod19/lab/passo-1-core-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo test -p armazem-core
  ```

  Saída esperada (resumo):

  ```text
  running 4 tests
  test testes::chave_aceita_no_limite ... ok
  test testes::chave_rejeita_acima_do_limite ... ok
  test testes::chave_rejeita_vazia_e_espacos ... ok
  test testes::valor_aceita_vazio_e_rejeita_grande ... ok

  test result: ok. 4 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-2" label="2 · Adapter em memória">

  **Objetivo:** implementar `Memoria` em `crates/armazem-store/src/lib.rs`
  cumprindo a porta e os testes de contrato.

  **Tarefas:**

  1. Guarde um `BTreeMap<String, Vec<u8>>` em `Arc<Mutex<_>>` para clonar o
     handle de forma barata.
  2. Centralize o `lock()` em um helper que converte lock envenenado em
     `ErroArmazem::FalhaInterna`.
  3. `inserir` move `Chave` e `Valor` para dentro; `obter` e `remover` devolvem
     `NaoEncontrado(chave.clone())` quando a chave não existe.
  4. `listar(prefixo)` devolve chaves em ordem (o `BTreeMap` já garante) e
     filtra por `starts_with`.
  5. Ligue o adapter na CLI mínima em `crates/armazem-cli/src/main.rs`:

  ```rust showLineNumbers
  use armazem_core::{Armazem, Chave, Valor};
  use armazem_store::Memoria;

  fn main() {
      let armazem: Box<dyn Armazem> = Box::new(Memoria::nova());
      let chave = Chave::nova("sku-1").expect("chave valida");
      armazem
          .inserir(chave.clone(), Valor::novo(b"abc".to_vec()).expect("valor valido"))
          .expect("insercao");
      let valor = armazem.obter(&chave).expect("obter");
      println!("memoria: {}={}", chave, String::from_utf8_lossy(valor.as_slice()));
  }
  ```

  :::tip[Dica]
  Nunca devolva o `MutexGuard`; copie os bytes com `cloned()` dentro do método.
  Em `listar`, reconstrua cada `Chave` com `Chave::nova` em vez de expor o mapa
  interno.
  :::

  Código inicial (`crates/armazem-store/src/lib.rs`):

  <InteractiveCodeSnippet
      src="code/mod19/lab/passo-2-store-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod19/lab/passo-2-store-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo test -p armazem-store
  cargo run -q -p armazem-cli
  ```

  Saídas esperadas (resumo):

  ```text
  running 3 tests
  test testes::contrato_chave_ausente_e_remocao ... ok
  test testes::contrato_inserir_obter_sobrescrever ... ok
  test testes::contrato_listar_ordenado_e_por_prefixo ... ok

  test result: ok. 3 passed; 0 failed

  memoria: sku-1=abc
  ```

  </TabItem>

  <TabItem value="passo-3" label="3 · Configuração tipada">

  **Objetivo:** transformar argumentos em `Config` validada em
  `crates/armazem-cli/src/config.rs`, sem que as camadas internas leiam
  `std::env` diretamente.

  **Tarefas:**

  1. Aceite `--modo memoria|arquivo`, `--caminho <arquivo>`,
     `--prefixo <texto>` e `--verboso`; o padrão é `memoria`, prefixo `sku-`,
     modo não verboso.
  2. Rejeite argumento desconhecido, valor ausente, modo inválido e modo
     arquivo sem caminho.
  3. Rejeite `--caminho` sem `--modo arquivo`, prefixo vazio ou com caractere
     fora de letras, dígitos, `-` e `_`.
  4. Adicione `#[cfg(test)]` cobrindo padrão, configuração válida e combinações
     inválidas.
  5. Na `main.rs`, inclua `mod config;` para o teste do módulo compilar.

  :::tip[Dica]
  Valide o prefixo com `chars().all(...)` e `is_ascii_alphanumeric`. O modo
  `Arquivo` pode ser aceito na configuração antes de existir adapter: o erro de
  composição entra no passo 4, mantendo a fronteira honesta.
  :::

  Código inicial (`crates/armazem-cli/src/config.rs`):

  <InteractiveCodeSnippet
      src="code/mod19/lab/passo-3-config-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod19/lab/passo-3-config-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo test -p armazem-cli
  ```

  Saída esperada (resumo):

  ```text
  running 3 tests
  test config::testes::aceita_arquivo_com_caminho_e_prefixo ... ok
  test config::testes::padrao_e_memoria ... ok
  test config::testes::rejeita_combinacoes_invalidas ... ok

  test result: ok. 3 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-4" label="4 · Composition root e operação">

  **Objetivo:** ler comandos do stdin, mapear erros sem vazar detalhes, contar
  operações e erros, expor prontidão e encerrar de forma graciosa.

  **Tarefas:**

  1. Em `construir(&Config)`, devolva `Box<dyn Armazem>` para `Modo::Memoria`
     e erro explícito para `Modo::Arquivo` (“chega no Módulo 05”).
  2. Leia linhas do stdin: `inserir`, `obter`, `remover`, `listar`, `saude`,
     `encerrar`; linhas vazias são ignoradas.
  3. Imprima `pronto=true modo=... prefixo=...` ao iniciar e
     `shutdown: encerrado=true operações=N erros=M` ao terminar, mesmo em EOF.
  4. Conte operações e erros; após `encerrar`, recuse novos comandos; devolva
     `ExitCode` 2 para configuração/composição inválida e 1 se houve erros.
  5. Mapeie `ErroArmazem` para mensagens de borda e cubra com testes o fluxo
     completo, erro de domínio e bloqueio pós-encerramento.

  :::tip[Dica]
  `split_whitespace` resolve os comandos do laboratório; para valores com
  espaços em produção, defina um protocolo de entrada (JSON Lines ou framing
  binário, como no Módulo 04). Mantenha `#[non_exhaustive]` em mente: fora de
  `armazem-core`, o `match` em `ErroArmazem` precisa de um braço `_`.
  :::

  Código inicial (`crates/armazem-cli/src/main.rs`):

  <InteractiveCodeSnippet
      src="code/mod19/lab/passo-4-main-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod19/lab/passo-4-main-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação e saída esperada:**

  ```bash showLineNumbers
  cargo check --workspace --all-targets
  cargo test --workspace

  cargo run -q -p armazem-cli -- --prefixo sku- <<'EOF'
  inserir sku-2 defg
  inserir sku-1 abc
  obter sku-1
  listar
  remover sku-2
  saude
  encerrar
  EOF
  ```

  ```text
  pronto=true modo=memoria prefixo=sku-
  ok: inserido sku-2 (4 bytes)
  ok: inserido sku-1 (3 bytes)
  ok: sku-1=abc
  ok: [sku-1, sku-2]
  ok: removido sku-2 (4 bytes)
  ok: pronto=true operações=6 erros=0
  encerrando: 6 operações, 0 erros
  shutdown: encerrado=true operações=6 erros=0
  ```

  Teste também os caminhos de erro e o código de saída:

  ```bash showLineNumbers
  printf 'obter ausente\n' | cargo run -q -p armazem-cli --
  echo "exit=$?"

  cargo run -q -p armazem-cli -- --modo arquivo
  echo "exit=$?"
  ```

  ```text
  pronto=true modo=memoria prefixo=sku-
  erro: chave não encontrada: ausente
  encerrando: 1 operações, 1 erros
  shutdown: encerrado=true operações=1 erros=1
  exit=1

  erro de configuração: --modo arquivo exige --caminho <arquivo>
  exit=2
  ```

  Com `--modo arquivo --caminho /tmp/armazem.wal`, a configuração é válida e a
  falha acontece na composição: `erro de composição: modo arquivo ainda não
  está disponível (/tmp/armazem.wal); use --modo memoria`, também com código 2.

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] `cargo check --workspace --all-targets` passa sem erros;
- [ ] `cargo test --workspace` passa em todas as crates;
- [ ] `armazem-core` não depende de `armazem-store` nem de `armazem-cli`;
- [ ] `Chave` e `Valor` só existem validados; campos são privados;
- [ ] `Armazem: Send + Sync` permite guardar o adapter em `Box<dyn Armazem>`;
- [ ] `MutexGuard` não aparece em nenhuma assinatura pública;
- [ ] a CLI imprime prontidão, responde comandos, conta erros e encerra mesmo
      em EOF;
- [ ] configuração inválida sai com 2; erro de domínio não derruba o processo
      e resulta em saída 1 ao final;
- [ ] `--modo arquivo` é rejeitado de forma explícita, sem panic.

## Desafio extra (opcional)

1. Adicione o comando `contar <prefixo>` que devolve quantas chaves casam com o
   prefixo, sem materializar a lista completa. Mantenha o contrato da porta e
   escreva o teste primeiro.
2. Crie um adapter `MemoriaComTeto` que recusa novas chaves quando o total
   passa de um limite configurável, retornando uma variante nova em
   `ErroArmazem`. Rode `cargo-semver-checks` (instalável com `cargo install
   cargo-semver-checks`) se quiser ver a ferramenta apontando o impacto semver.
3. Escreva a ADR 0002 explicando por que a CLI aceita comandos por stdin e o
   que mudaria no protocolo binário do Módulo 04.

<LessonComplete
    moduleId="rust-advanced-module-1"
    lessonId="6-laboratorio"
/>

O módulo fecha com revisão, quiz e certificado: [Conclusão](./7-conclusao.md).
