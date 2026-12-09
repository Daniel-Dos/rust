---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Laboratório: funções, métodos e pattern matching

**Objetivo:** consolidar funções, métodos e pattern matching refatorando o CRUD
de produtos do Módulo 02, passo a passo.

Cada aba pega um pedaço do CRUD e pede uma transformação. Os exercícios são
cumulativos na intenção, mas independentes no código: você pode fazer um por vez
e comparar com a solução de referência ao final.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado do módulo. Faça quando quiser
praticar.
:::

## Preparação

<div className="row">
<div className="col col--7">

Reaproveite o projeto do módulo anterior ou crie um novo:

```bash showLineNumbers
cargo new lab-modulo3
cd lab-modulo3
```

Coloque cada passo em um arquivo diferente em `src/bin/` para o Cargo compilar
como executáveis separados:

```bash showLineNumbers
cargo run --bin passo-1-funcoes
cargo run --bin passo-6-crud-refatorado
```

Também dá para editar e executar aqui mesmo, em cada aba.

Como slices ainda não foram apresentados, as funções recebem `&Vec<T>`. O
Clippy sugere `&[T]`; esse aviso é esperado até o Módulo 04.

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco e óculos de proteção em um laboratório, cercado por tubos de ensaio e balões de vidro."
    caption="Cada aba é um experimento: refatore, compile e compare."
    size="small"
/>

</div>
</div>

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-modulo-3" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Funções" default>

  **Tarefas:**

  1. escreva `imprimir_produto(produto: &Produto)`, que imprime id, nome e preço
     formatados;
  2. escreva `listar(produtos: &Vec<Produto>)`, que chama `imprimir_produto`
     para cada item;
  3. troque o `let _ = &produtos;` por uma chamada a `listar(&produtos)`.

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-1-funcoes.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-1-funcoes-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-2" label="2 · Retorno">

  **Tarefas:**

  1. complete a assinatura `fn buscar(produtos: &Vec<Produto>, id: u32) -> Option<&Produto>`;
  2. percorra o vetor com `for` e use `return Some(produto)` ao encontrar;
  3. devolva `None` ao terminar o laço.

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-2-retorno.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-2-retorno-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-3" label="3 · Métodos">

  **Tarefas:**

  1. implemente `Produto::new(id, nome, preco) -> Self`;
  2. implemente `descricao(&self) -> String` no formato `#id nome | R$ preço`;
  3. implemente `aplicar_desconto(&mut self, percentual: f64)`;
  4. confirme que o `main` imprime o preço antes e depois do desconto.

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-3-metodos.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-3-metodos-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-4" label="4 · Match">

  **Tarefas:**

  1. implemente `classificar` com guards: até 50 é barato, até 200 é médio,
     acima disso é caro;
  2. implemente `descrever` com `match` exaustivo sobre `Status`;
  3. rode e confira as cinco linhas de saída.

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-4-match.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-4-match-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-5" label="5 · if let">

  **Tarefas:**

  1. trate a busca do id 2 com `if let Some(produto) = ...`, sem `unwrap()`;
  2. no `else`, imprima `Produto não encontrado`;
  3. drene a fila com `while let Some(op) = fila.pop()` e imprima cada operação.

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-5-if-let.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-5-if-let-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-6" label="6 · CRUD">

  **Tarefas:**

  1. implemente `Produto::new` e `Produto::descricao`;
  2. implemente `listar`, `buscar`, `buscar_mut` e `remover`;
  3. mantenha o `main` enxuto: só orquestração, sem lógica repetida;
  4. verifique que a remoção devolve `true` e que a listagem final reflete o
     novo preço.

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-6-crud-refatorado.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod3/lab/passo-6-crud-refatorado-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="desafio" label="Desafio">

  **Tarefas:**

  1. use `let ... else` com `@` para exigir que o id esteja em `1..=999`;
  2. recuse nome vazio (use `trim`) e preço negativo;
  3. implemente `descricao` incluindo a categoria com `match`;
  4. no `main`, trate `Some` e `None` com `match` ou `if let`;
  5. confirme que o produto com id 0 é recusado e que os outros dois aparecem.

  <InteractiveCodeSnippet
      src="code/mod3/lab/desafio.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod3/lab/desafio-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] os sete exercícios compilam com `cargo build` sem warnings;
- [ ] as funções de busca devolvem `Option` e tratam `Some` e `None` sem `unwrap()`;
- [ ] métodos de leitura usam `&self` e métodos de alteração usam `&mut self`;
- [ ] `classificar` usa guards e `descrever` cobre todas as variantes de `Status`;
- [ ] o desafio valida id, nome e preço no construtor e devolve `Option`;
- [ ] `cargo fmt` foi executado;
- [ ] `cargo clippy` foi executado (o aviso `ptr_arg` em `&Vec<T>` é esperado
      até o Módulo 04).

<LessonComplete
    moduleId="rust-basic-module-3"
    lessonId="6-laboratorio"
/>

Siga para a [conclusão](./7-conclusao.md), faça o quiz e gere seu certificado.
