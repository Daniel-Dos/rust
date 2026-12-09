---
sidebar_position: 7
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Laboratório: pipeline de pedidos

**Objetivo:** processar uma lista de pedidos com coleções, closures e
iteradores, sem repetir o CRUD do Módulo 02.

Cada aba parte da mesma lista de pedidos e pede uma transformação. Todas são
independentes e rodam no Playground.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado do módulo. Faça quando quiser
praticar.
:::

## Preparação

<div className="row">
<div className="col col--7">

Reaproveite o projeto do módulo anterior ou crie um novo:

```bash showLineNumbers
cargo new lab-modulo7
cd lab-modulo7
```

Coloque cada passo em `src/bin/` com o nome da aba e execute com
`cargo run --bin <nome>`, por exemplo:

```bash showLineNumbers
cargo run --bin passo-1-colecoes
cargo run --bin desafio
```

Também dá para editar e executar aqui mesmo, em cada aba.

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, representando a prática de coleções e iteradores."
    caption="Cada aba adiciona uma etapa ao pipeline."
    size="small"
/>

</div>
</div>

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-modulo-7" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Coleções" default>

  **Tarefas:**

  1. percorra os pedidos com `for`;
  2. incremente `HashMap<Status, u32>` com
     `entry(status).or_insert(0)`;
  3. imprima a contagem por status.

  **Dica:** você já viu `entry` no Módulo 02; aqui ele conta ocorrências.

  <InteractiveCodeSnippet
      src="code/mod7/lab/passo-1-colecoes.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod7/lab/passo-1-colecoes-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-2" label="2 · Closures">

  **Tarefas:**

  1. ordene por valor decrescente com `sort_by`;
  2. remova cancelados com `retain`;
  3. ordene por nome de cliente com `sort_by`.

  **Dica:** `total_cmp` compara `f64` sem `unwrap` e sem pânico com `NaN`.

  <InteractiveCodeSnippet
      src="code/mod7/lab/passo-2-closures.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod7/lab/passo-2-closures-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-3" label="3 · Iteradores">

  **Tarefas:**

  1. percorra só os pagos com `filter` e `map`;
  2. imprima o cliente de cada pedido pago;
  3. use `enumerate` para imprimir a posição e o cliente.

  <InteractiveCodeSnippet
      src="code/mod7/lab/passo-3-iteradores.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod7/lab/passo-3-iteradores-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-4" label="4 · Collect">

  **Tarefas:**

  1. colete os nomes dos pagos em `Vec<&str>`;
  2. colete `id -> cliente` em `HashMap<u32, &str>`;
  3. colete os textos válidos em `Result<Vec<f64>, _>` e observe o
     curto-circuito no primeiro erro.

  <InteractiveCodeSnippet
      src="code/mod7/lab/passo-4-collect.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod7/lab/passo-4-collect-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="passo-5" label="5 · Fold">

  **Tarefas:**

  1. some todos os valores com `sum`;
  2. some só os pagos com `fold`;
  3. separe pagos e restantes com `partition`;
  4. encontre o maior valor e a posição do Bruno.

  <InteractiveCodeSnippet
      src="code/mod7/lab/passo-5-fold.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod7/lab/passo-5-fold-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
  <TabItem value="desafio" label="Desafio">

  **Tarefas:**

  1. implemente `next` para `PedidosPagos`;
  2. avance o índice e devolva apenas pedidos com `Status::Pago`;
  3. devolva `None` quando o índice chegar ao fim;
  4. use o iterador com `map` e `sum` no `main`.

  **Critério extra:** o iterador devolve `&'a Pedido`, sem clonar os pedidos.

  <InteractiveCodeSnippet
      src="code/mod7/lab/desafio.rs"
      allowExecute={true}
      allowEdit={true} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod7/lab/desafio-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] os seis passos compilam e rodam no Playground;
- [ ] a contagem usa `HashMap` e `entry`, não um `Vec` de contadores;
- [ ] as closures de ordenação e filtro não usam `clone` desnecessário;
- [ ] o pipeline não tem `collect` intermediário antes de outro adaptador;
- [ ] `partition` devolve os dois grupos em uma passada;
- [ ] `PedidosPagos` implementa `Iterator<Item = &'a Pedido>` sem clonar;
- [ ] `cargo fmt` foi executado e os avisos do `clippy` foram avaliados.

<LessonComplete
    moduleId="rust-basic-module-7"
    lessonId="7-laboratorio"
/>

Siga para a [conclusão](./8-conclusao.md), faça o quiz e gere seu certificado.
