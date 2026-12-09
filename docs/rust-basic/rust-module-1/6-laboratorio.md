---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Laboratório: primeiros passos em Rust

**Objetivo:** praticar variáveis, mutabilidade, tipos, tuplas e arrays em um
projeto Cargo real.

Neste laboratório você vai criar um projeto do zero, praticar variáveis e tipos
e resolver um pequeno desafio.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado do módulo. Faça quando quiser
praticar.
:::

## Preparação

<div className="row">
<div className="col col--7">

Crie um projeto chamado `lab-modulo1`:

```bash showLineNumbers
cargo new lab-modulo1
cd lab-modulo1
```

O arquivo que editaremos é `src/main.rs`. Cada exercício abaixo está em uma aba e
pode ser editado e executado diretamente no Rust Playground.

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco e óculos de proteção em um laboratório com tubos de ensaio e balões."
    caption="Hora de experimentar: o laboratório transforma teoria em prática."
    size="small"
/>

</div>
</div>

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-modulo-1" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Hello world" default>

  Substitua o conteúdo de `src/main.rs` por:

  <InteractiveCodeSnippet
      src="code/mod1/lab/hello-world.rs"
      allowExecute={true}
      allowEdit={true} />

  Execute com:

  ```bash showLineNumbers
  cargo run
  ```

  **Tarefa:** altere a mensagem para incluir seu nome.

  </TabItem>
  <TabItem value="passo-2" label="2 · Variáveis">

  <InteractiveCodeSnippet
      src="code/mod1/lab/variaveis.rs"
      allowExecute={true}
      allowEdit={true} />

  **Tarefas:**

  1. Descomente a linha `curso = "Go";` e observe o erro do compilador.
  2. Crie uma constante com o nome do curso e imprima-a.
  3. Explique, em um comentário, a diferença entre `let`, `let mut` e `const`.

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod1/lab/variaveis-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-3" label="3 · Shadowing">

  **Tarefa:** use shadowing para converter o texto em número e somar `1`, sem
  criar nomes diferentes.

  <InteractiveCodeSnippet
      src="code/mod1/lab/shadowing.rs"
      allowExecute={true}
      allowEdit={true} />

  O `parse()` devolve um `Result`, que você vai estudar no Módulo 06. Aqui,
  `unwrap()` extrai o número e encerra o programa se o texto não for numérico.

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod1/lab/shadowing-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-4" label="4 · Tipos">

  **Tarefa:** calcule o IMC de Ana (`peso / altura²`) e imprima com duas casas
  decimais.

  <InteractiveCodeSnippet
      src="code/mod1/lab/tipos.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod1/lab/tipos-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-5" label="5 · Tuplas">

  **Tarefa:** adicione uma temperatura ao array (lembre-se de atualizar o tipo) e
  recalcule a média.

  <InteractiveCodeSnippet
      src="code/mod1/lab/tuplas.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod1/lab/tuplas-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="desafio" label="Desafio">

  Escolha **um** dos desafios abaixo e complete os TODOs no arquivo:

  1. **Conversor de temperaturas**: converter Celsius para Fahrenheit e
     Fahrenheit para Celsius.
  2. **Calculadora de IMC**: usar peso e altura fixos e exibir o IMC.
  3. **Tabuada formatada**: imprimir a tabuada de um número de 1 a 10.

  O desafio 3 usa `for`, que será detalhado no Módulo 02. Tente mesmo assim.

  <InteractiveCodeSnippet
      src="code/mod1/lab/desafio.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Soluções de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod1/lab/desafio-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] O projeto compila sem erros (`cargo build`).
- [ ] `cargo run` executa e mostra a saída esperada em cada exercício.
- [ ] As cinco práticas estão concluídas e o desafio escolhido não deixou `TODO` pendente.
- [ ] `cargo fmt` foi executado.
- [ ] `cargo clippy` não aponta erros (avisos são aceitáveis).
- [ ] O código está comentado e legível.

## Dicas

:::tip[Erros fazem parte]
Se o compilador reclamar, leia a mensagem até o fim. Ele costuma dizer
exatamente o que está errado e como corrigir.
:::

:::tip[`unwrap` com moderação]
Usamos `unwrap()` no laboratório por simplicidade. No módulo 06 veremos como
tratar erros de forma adequada.
:::

<LessonComplete
    moduleId="rust-basic-module-1"
    lessonId="6-laboratorio"
/>

Quando terminar, siga para a [conclusão](./7-conclusao.md).
