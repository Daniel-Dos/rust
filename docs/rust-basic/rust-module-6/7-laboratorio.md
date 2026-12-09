---
sidebar_position: 7
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Laboratório: CRUD falível com erros tipados

**Objetivo:** transformar o CRUD em uma API que retorna `Result`, modela erros
de domínio e registra o que aconteceu.

Cada aba é um passo independente. Todos rodam no Playground, que já inclui
`thiserror`, `anyhow`, `tracing` e `tracing-subscriber`. Para executar em um
projeto local, adicione as dependências mostradas abaixo.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado do módulo. Faça quando quiser
praticar.
:::

## Preparação

<div className="row">
<div className="col col--7">

Reaproveite o projeto do módulo anterior ou crie um novo:

```bash showLineNumbers
cargo new lab-modulo6
cd lab-modulo6
```

Adicione as dependências necessárias para os passos 3 a 5:

```toml showLineNumbers
[dependencies]
thiserror = "2"
anyhow = "1"
tracing = "0.1"
tracing-subscriber = "0.3"
```

Coloque cada passo em `src/bin/`:

```bash showLineNumbers
cargo run --bin passo-3-thiserror
cargo run --bin passo-4-anyhow
cargo run --bin passo-5-tracing
```

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, representando a prática de erros tipados e logging."
    caption="Cada aba adiciona uma camada ao tratamento de erro."
    size="small"
/>

</div>
</div>

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-modulo-6" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · ?" default>

  **Tarefas:**

  1. implemente `ler_idade` retornando `Result<u8, ParseIntError>`;
  2. use `?` em `criar_usuario`;
  3. confirme que o erro sai sem `match` manual.

  <InteractiveCodeSnippet
      src="code/mod6/lab/passo-1-question-mark.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod6/lab/passo-1-question-mark-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-2" label="2 · Erro de domínio">

  **Tarefas:**

  1. escreva mensagens diferentes no `Display`;
  2. implemente `source` devolvendo a causa de `PrecoInvalido`;
  3. implemente `From<ParseFloatError>` para o `?` funcionar.

  <InteractiveCodeSnippet
      src="code/mod6/lab/passo-2-erro-customizado.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod6/lab/passo-2-erro-customizado-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-3" label="3 · thiserror">

  **Tarefas:**

  1. melhore as mensagens com `#[error(...)]`;
  2. adicione `#[from]` ao erro de preço;
  3. troque o `match` por `preco.parse()?`.

  **Dica:** `#[from]` já implica `source`, então não declare os dois.

  <InteractiveCodeSnippet
      src="code/mod6/lab/passo-3-thiserror.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod6/lab/passo-3-thiserror-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-4" label="4 · anyhow">

  **Tarefas:**

  1. use `parse().context(...)?` em `ler_idade`;
  2. rejeite idade acima de 120 com `bail!`;
  3. troque o `main` para `Result<()>` e use `?`.

  <InteractiveCodeSnippet
      src="code/mod6/lab/passo-4-anyhow.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod6/lab/passo-4-anyhow-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-5" label="5 · tracing">

  **Tarefas:**

  1. registre `warn!` quando a senha tiver menos de 8 caracteres;
  2. registre `info!` quando o login for aceito;
  3. confirme que `#[instrument(skip(senha))]` não imprime a senha.

  <InteractiveCodeSnippet
      src="code/mod6/lab/passo-5-tracing.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod6/lab/passo-5-tracing-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="desafio" label="Desafio">

  **Tarefas:**

  1. implemente `ErroProduto::categoria`;
  2. implemente `validar` com nome vazio e `parse` usando `?`;
  3. incremente o `HashMap` por categoria com `entry(...).or_insert(0)`;
  4. no fim, imprima a contagem.

  **Critério extra:** nenhuma função usa `unwrap`; o `main` não faz `match`
  manual para cada erro de validação.

  <InteractiveCodeSnippet
      src="code/mod6/lab/desafio.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod6/lab/desafio-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] todos os passos compilam e rodam no Playground;
- [ ] os passos 3, 4 e 5 também compilam com `cargo build` no projeto local;
- [ ] `criar_usuario` e `validar` usam `?`, não `match` manual;
- [ ] `ErroProduto` implementa `Display`, `Error` e `From`;
- [ ] `thiserror` gera o mesmo contrato sem código manual;
- [ ] `anyhow` é usado só na aplicação, não no erro de domínio;
- [ ] `tracing` registra campos e esconde a senha;
- [ ] nenhum `unwrap` fora de teste;
- [ ] `cargo fmt` foi executado e os avisos do `cargo clippy` foram avaliados.

<LessonComplete
    moduleId="rust-basic-module-6"
    lessonId="7-laboratorio"
/>

Siga para a [conclusão](./8-conclusao.md), faça o quiz e gere seu certificado.
