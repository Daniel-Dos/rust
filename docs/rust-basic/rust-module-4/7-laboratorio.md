---
sidebar_position: 7
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Laboratório: emprestar, fatiar e anotar lifetimes

**Objetivo:** consolidar ownership, borrowing e lifetimes refatorando o CRUD de
produtos para uma API que trabalha com empréstimos em vez de cópias.

Cada aba parte do mesmo `Produto` e pede uma transformação. Os exercícios são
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
cargo new lab-modulo4
cd lab-modulo4
```

Coloque cada passo em um arquivo diferente em `src/bin/` para o Cargo compilar
como executáveis separados:

```bash showLineNumbers
cargo run --bin passo-1-emprestar
cargo run --bin passo-5-lifetimes
```

Também dá para editar e executar aqui mesmo, em cada aba.

Os passos 1 e 4 mostram primeiro a versão que compila e depois a versão com a
mudança pedida. O erro que o borrow checker produz é parte do exercício: leia a
mensagem antes de aplicar a correção.

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco e óculos de proteção em um laboratório, cercado por tubos de ensaio e balões de vidro."
    caption="Cada aba é um experimento: compile, leia o erro e ajuste o empréstimo."
    size="small"
/>

</div>
</div>

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-modulo-4" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Emprestar" default>

  **Tarefas:**

  1. troque a assinatura de `imprimir` para receber `produto: &Produto`;
  2. remova o `.clone()` da chamada e passe `&produtos[0]`;
  3. confirme que o vetor continua utilizável depois da chamada.

  <InteractiveCodeSnippet
      src="code/mod4/lab/passo-1-emprestar.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod4/lab/passo-1-emprestar-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-2" label="2 · &mut">

  **Tarefas:**

  1. escreva `aplicar_desconto(produto: &mut Produto, percentual: f64)`;
  2. aplique 10% no primeiro produto e 25% no segundo;
  3. observe que o `for` de leitura só pode vir depois dos empréstimos mutáveis.

  <InteractiveCodeSnippet
      src="code/mod4/lab/passo-2-mut.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod4/lab/passo-2-mut-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-3" label="3 · &str">

  **Tarefas:**

  1. complete `Produto::new` para converter `nome: &str` em `String`;
  2. implemente `buscar_por_nome`, que aceita `&str` e devolve `Vec<&Produto>`;
  3. chame a busca com um literal, sem criar `String`.

  **Dica:** o retorno já declara `'p`; use-o para ligar as referências
  devolvidas ao catálogo.

  <InteractiveCodeSnippet
      src="code/mod4/lab/passo-3-str.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod4/lab/passo-3-str-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-4" label="4 · Slices">

  **Tarefas:**

  1. implemente `mais_barato(&[Produto]) -> Option<&Produto>`;
  2. implemente `primeira_palavra(&str) -> &str` usando `find` e `&texto[..indice]`;
  3. use `mais_barato` sem `clone` e sem devolver índice solto;
  4. use `primeira_palavra` na segunda metade do `main`.

  <InteractiveCodeSnippet
      src="code/mod4/lab/passo-4-slices.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod4/lab/passo-4-slices-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-5" label="5 · Lifetimes">

  **Tarefas:**

  1. declare `Vitrine<'a>` com `titulo: &'a str` e `produtos: &'a [Produto]`;
  2. escreva `impl<'a> Vitrine<'a>` e o construtor `new`;
  3. implemente `destaque(&self) -> Option<&'a Produto>` devolvendo o mais caro.

  **Dica:** o retorno usa `'a`, não o lifetime de `self`, porque aponta para o
  catálogo original.

  <InteractiveCodeSnippet
      src="code/mod4/lab/passo-5-lifetimes.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod4/lab/passo-5-lifetimes-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="desafio" label="Desafio">

  **Tarefas:**

  1. implemente `Relatorio<'a>` com `new`, `total`, `mais_caro` e `nomes`;
  2. `total` devolve `f64`; `mais_caro` devolve `Option<&'a Produto>`; `nomes`
     devolve `Vec<&'a str>`;
  3. no `main`, imprima título, total, mais caro e nomes sem copiar o catálogo.

  **Critério extra:** nenhuma função do relatório usa `clone`.

  <InteractiveCodeSnippet
      src="code/mod4/lab/desafio.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod4/lab/desafio-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] os seis exercícios compilam com `cargo build` sem warnings;
- [ ] `imprimir` e `aplicar_desconto` recebem referência, não valor;
- [ ] a busca aceita `&str` e devolve referências com lifetime explícito;
- [ ] `mais_barato` e `primeira_palavra` devolvem empréstimos, não índices;
- [ ] `Vitrine` e `Relatorio` declaram `<'a>` e repetem o lifetime no `impl`;
- [ ] nenhuma solução usa `clone` para contornar o borrow checker;
- [ ] `cargo fmt` foi executado;
- [ ] `cargo clippy` foi executado sem avisos de `ptr_arg` (as APIs já usam
      `&str` e `&[T]`).

<LessonComplete
    moduleId="rust-basic-module-4"
    lessonId="7-laboratorio"
/>

Siga para a [conclusão](./8-conclusao.md), faça o quiz e gere seu certificado.
