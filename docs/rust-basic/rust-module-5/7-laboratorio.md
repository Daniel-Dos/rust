---
sidebar_position: 7
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Laboratório: repositório genérico com traits

**Objetivo:** transformar o CRUD de produtos em um repositório genérico,
começando por traits e terminando com uma coleção heterogênea de trait objects.

Cada aba é um passo independente: o código repete as definições anteriores para
você poder compilar e comparar sem montar um projeto inteiro. As soluções de
referência ficam dentro de cada aba.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado do módulo. Faça quando quiser
praticar.
:::

## Preparação

<div className="row">
<div className="col col--7">

Reaproveite o projeto do módulo anterior ou crie um novo:

```bash showLineNumbers
cargo new lab-modulo5
cd lab-modulo5
```

Coloque cada passo em `src/bin/` para o Cargo compilar como executáveis
separados:

```bash showLineNumbers
cargo run --bin passo-1-traits
cargo run --bin passo-4-dyn
```

Também dá para editar e executar aqui mesmo, em cada aba.

As soluções de referência usam adaptadores de iterador (`find`, `position`,
`map`, `sum`) e `?` em `Option`. Esses recursos aparecem nos Módulos 06 e 07; se
ainda não os viu, resolva com `for` e `match`.

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco e óculos de proteção em um laboratório, representando a prática de traits e generics."
    caption="Cada aba adiciona uma camada de abstração ao repositório."
    size="small"
/>

</div>
</div>

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-modulo-5" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Traits" default>

  **Tarefas:**

  1. declare `trait Identificavel` com `fn id(&self) -> u32`;
  2. declare `trait Resumo` com `fn resumo(&self) -> String`;
  3. implemente os dois para `Produto`;
  4. implemente `fmt::Display` reaproveitando o resumo.

  <InteractiveCodeSnippet
      src="code/mod5/lab/passo-1-traits.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod5/lab/passo-1-traits-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-2" label="2 · Genérico">

  **Tarefas:**

  1. restrinja `T` a `Identificavel` no `impl`;
  2. implemente `adicionar` com `push`;
  3. implemente `buscar` devolvendo `Option<&T>`;
  4. implemente `remover` devolvendo o item removido.

  **Dica:** `position` encontra o índice e `remove` devolve o valor; use `?` para
  sair com `None` quando o id não existir.

  <InteractiveCodeSnippet
      src="code/mod5/lab/passo-2-generico.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod5/lab/passo-2-generico-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-3" label="3 · Default">

  **Tarefas:**

  1. implemente `contar` como método default usando `listar`;
  2. implemente `existe` como método default usando `buscar`;
  3. troque o bound do `impl` de `resumos` para `T: Identificavel + Resumo` e
     devolva os resumos.

  **Dica:** métodos default só podem chamar outros métodos do mesmo trait.

  <InteractiveCodeSnippet
      src="code/mod5/lab/passo-3-default.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod5/lab/passo-3-default-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-4" label="4 · &dyn">

  **Tarefas:**

  1. implemente `Repositorio` para `CatalogoSomenteLeitura`;
  2. troque o parâmetro genérico de `descrever` por
     `&dyn Repositorio<Item = Produto>`;
  3. confirme que as duas implementações passam na mesma função.

  **Dica:** o associated type `Item` precisa ser fixado no trait object.

  <InteractiveCodeSnippet
      src="code/mod5/lab/passo-4-dyn.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod5/lab/passo-4-dyn-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-5" label="5 · Estático vs dinâmico">

  **Tarefas:**

  1. implemente `imprimir_generico` percorrendo `repo.listar()`;
  2. implemente `primeiro_nome` na versão `&dyn`, devolvendo `Option<String>`;
  3. compare as duas assinaturas e explique qual delas permite coleção mista.

  <InteractiveCodeSnippet
      src="code/mod5/lab/passo-5-generica.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod5/lab/passo-5-generica-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="desafio" label="Desafio">

  **Tarefas:**

  1. implemente `Relatorio::total` somando `valor()` de cada item;
  2. implemente `Relatorio::linhas` devolvendo o resumo de cada item;
  3. implemente `Relatorio::mais_caro` devolvendo `Option<&dyn Resumo>`;
  4. no `main`, imprima as linhas, o total e o item mais caro.

  **Critério extra:** `Relatorio` guarda `Vec<Box<dyn Resumo>>`, então aceita
  `Produto` e `Servico` na mesma coleção sem enum.

  <InteractiveCodeSnippet
      src="code/mod5/lab/desafio.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod5/lab/desafio-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] os seis passos compilam com `cargo build`;
- [ ] `Produto` implementa `Identificavel`, `Resumo` e `Display`;
- [ ] `RepositorioMemoria<T>` exige `T: Identificavel` no `impl`;
- [ ] `contar` e `existe` são métodos default do trait;
- [ ] `descrever` funciona com `RepositorioMemoria` e `CatalogoSomenteLeitura`;
- [ ] o passo 5 mostra a mesma operação com generics e com `dyn`;
- [ ] `Relatorio` usa `Box<dyn Resumo>` e aceita tipos diferentes;
- [ ] `cargo fmt` foi executado;
- [ ] `cargo clippy` foi executado e os avisos foram avaliados (avisos de estilo
      são sugestões, não bloqueios).

<LessonComplete
    moduleId="rust-basic-module-5"
    lessonId="7-laboratorio"
/>

Siga para a [conclusão](./8-conclusao.md), faça o quiz e gere seu certificado.
