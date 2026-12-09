---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Laboratório: do controle de fluxo ao CRUD

**Objetivo:** consolidar controle de fluxo, coleções, structs e enums construindo
o CRUD de produtos nas versões `Vec` e `HashMap`.

Cada aula tem uma prática curta aqui, e o desafio final fecha o módulo com
estoque e status. Todos os exemplos podem ser editados e executados aqui mesmo.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado do módulo. Faça quando quiser
praticar.
:::

## Preparação

<div className="row">
<div className="col col--7">

Crie o projeto uma vez:

```bash showLineNumbers
cargo new lab-modulo2
cd lab-modulo2
```

A prática 1 pode ficar em `src/main.rs`; as demais viram arquivos em
`src/bin/`, que o Cargo compila como executáveis separados:

```bash showLineNumbers
cargo run --bin pratica-vetores
cargo run --bin crud_vec
```

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco e óculos de proteção em um laboratório, cercado por tubos de ensaio e balões de vidro."
    caption="Cada aba é um experimento: edite, execute e compare."
    size="small"
/>

</div>
</div>

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-modulo-2" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Fluxo" default>

  **Tarefa:** complete o FizzBuzz de 1 a 20. Teste primeiro `numero % 15 == 0`,
  depois `% 3` e `% 5`.

  <InteractiveCodeSnippet
      src="code/mod2/lab/pratica-controle-fluxo.rs"
      allowExecute={true}
      allowEdit={true} />

  **Desafio extra:** troque o `if`/`else if` por `match` com faixas.

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod2/lab/pratica-controle-fluxo-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-2" label="2 · Vetores">

  **Tarefas:** adicione "feijão", remova o último item com `pop`, consulte o
  índice 10 com `.get(10)` e aplique 10% de aumento nos preços com `&mut`.

  <InteractiveCodeSnippet
      src="code/mod2/lab/pratica-vetores.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod2/lab/pratica-vetores-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-3" label="3 · Mapas">

  **Tarefas:** consulte "teclado" com `match`, adicione "webcam" com `entry`,
  remova "monitor" e conte as palavras da frase.

  <InteractiveCodeSnippet
      src="code/mod2/lab/pratica-mapas.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod2/lab/pratica-mapas-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-4" label="4 · Structs">

  **Tarefas:** implemente `media()` e `situacao()`, tratando a lista vazia sem
  dividir por zero. Depois crie um segundo aluno.

  <InteractiveCodeSnippet
      src="code/mod2/lab/pratica-structs.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod2/lab/pratica-structs-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-5" label="5 · Enums">

  **Tarefas:** implemente `area()` e `descricao()` com `match`, percorra o vetor
  de formas e trate `.get(5)` com `if let`.

  <InteractiveCodeSnippet
      src="code/mod2/lab/pratica-formas.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod2/lab/pratica-formas-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="crud-vec" label="6 · Vec">

  O CRUD completo com `Vec<Produto>`: criar, listar, buscar por id, atualizar o
  preço e remover. A busca usa `.iter().find()`, que devolve `Option`.

  <InteractiveCodeSnippet
      src="code/mod2/lab/crud_vec.rs"
      allowExecute={true}
      allowEdit={true} />

  **Tarefas:** reescreva o CRUD no seu projeto, troque o preço de outro produto
  e remova um produto diferente do exemplo.

  </TabItem>
  <TabItem value="crud-hashmap" label="7 · HashMap">

  A mesma aplicação com `HashMap<u32, Produto>`: o id é a chave, então busca,
  atualização e remoção são diretas. A ordem de exibição pode variar.

  <InteractiveCodeSnippet
      src="code/mod2/lab/crud_hashmap.rs"
      allowExecute={true}
      allowEdit={true} />

  **Tarefas:** compare as duas versões e escreva, em um comentário, quando cada
  estrutura é a melhor escolha.

  </TabItem>
  <TabItem value="desafio" label="Desafio">

  O arquivo abaixo é o **ponto de partida**, com TODOs no lugar das respostas.
  Complete `Status::descricao()`, `Produto::disponivel()` e `Produto::vender()`,
  inclua o status no `resumo()` e finalize o `main`.

  <InteractiveCodeSnippet
      src="code/mod2/lab/desafio.rs"
      allowExecute={true}
      allowEdit={true} />

  **Tarefas:** implemente os seis TODOs, desative um produto, tente vender sem
  estoque e confirme que o saldo nunca fica negativo.

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod2/lab/desafio-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] os cinco exercícios, as duas versões do CRUD e o desafio compilam com `cargo build`;
- [ ] as buscas tratam `Some` e `None` com `match` ou `if let`, sem `unwrap()`;
- [ ] a listagem percorre as coleções por referência (`&produtos` ou `&mapa`);
- [ ] a atualização só acontece quando o produto existe;
- [ ] o desafio usa `&mut self` em `vender()` e não deixa o estoque negativo;
- [ ] `cargo fmt` e `cargo clippy` foram executados.

<LessonComplete
    moduleId="rust-basic-module-2"
    lessonId="6-laboratorio"
/>

Siga para a [conclusão](./7-conclusao.md), faça o quiz e gere seu certificado.
