---
sidebar_position: 1
sidebar_label: Runtime e tasks
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Runtime e tasks

## Objetivo

Ao final desta aula, você será capaz de:

- escolher entre runtime `multi_thread` e `current_thread` pelo tipo de carga;
- criar tasks independentes e esperar o resultado sem bloquear o worker;
- agrupar tasks criadas em laço com `JoinSet`;
- mover trabalho de CPU ou biblioteca bloqueante para `spawn_blocking`;
- explicar por que uma task pode continuar rodando mesmo se você descartar o
  `JoinHandle`.

## Dois runtimes, o mesmo `async`

No básico, `#[tokio::main]` era caixa-preta. Ele tem duas configurações que
importam no dia a dia:

| `flavor` | Threads | Quando usar |
| --- | --- | --- |
| `multi_thread` (padrão) | várias; tasks podem rodar em paralelo | servidor, CPU com I/O, carga mista |
| `current_thread` | uma; tasks concorrem, mas nunca em paralelo | testes, CLIs, cargas leves e determinismo |

Em Java, a escolha é entre um `ExecutorService` de N threads e um executor de
thread única. Em Go, o scheduler decide sozinho. No Tokio, a decisão é sua e
aparece no atributo:

```rust showLineNumbers
#[tokio::main(flavor = "current_thread")]
async fn main() {
    // tudo aqui roda em uma thread só
}
```

O `multi_thread` não cria uma thread por task: ele mantém um conjunto de
workers (por padrão, o número de núcleos) e distribui as tasks prontas entre
eles. Já o `current_thread` reduz custo e facilita reproduzir problemas, mas um
`await` não muda o fato de que só uma task avança por vez.

## Tasks: `spawn` e `JoinSet`

`tokio::spawn` entrega o future ao runtime e devolve um `JoinHandle<T>`. A task:

- precisa ser `Send + 'static`, como no básico: ela pode rodar em outro worker e
  sobreviver ao escopo atual;
- é agendada imediatamente e pode rodar antes mesmo de você dar `await` no
  handle, ao contrário de um future criado e só guardado numa variável;
- não é cancelada se você descartar o handle: ela vira *detached* e só para
  quando termina ou quando o runtime encerra.

Para um número fixo de tasks, guarde os handles num `Vec` e dê `await` em cada
um. Para um número **dinâmico** (uma task por item, criadas dentro de um laço),
o `JoinSet` evita o `Vec` e ainda entrega os resultados na ordem de conclusão:

```rust showLineNumbers
let mut set = tokio::task::JoinSet::new();
for item in itens {
    set.spawn(processar(item));
}
while let Some(resultado) = set.join_next().await {
    tratar(resultado?)?;
}
```

Duas consequências práticas: `join_next` devolve `None` quando o conjunto
esvazia, e derrubar o `JoinSet` **aborta** as tasks que ainda estão nele. Isso é
diferente de dropar um `JoinHandle`, que deixa a task rodando.

## Trabalho bloqueante: `spawn_blocking`

Um future só é educado se ceder nos `await`. `std::fs::read`, um cálculo pesado
ou uma biblioteca síncrona não cedem nada: eles travam a thread do worker até
terminar. O `spawn_blocking` move a closure para a **pool de bloqueio** do
runtime, separada dos workers async. Supondo um arquivo `catalogo.csv` já
existente no diretório de trabalho:

```rust showLineNumbers
let conteudo = tokio::task::spawn_blocking(|| std::fs::read_to_string("catalogo.csv"))
    .await
    .unwrap();
```

A regra: se a operação não tem versão async e pode demorar, ela pertence ao
`spawn_blocking`. Se tem versão async (`tokio::fs`, `sqlx`, cliente HTTP),
use a versão async. E `spawn_blocking` continua funcionando no
`current_thread`, porque a pool de bloqueio é separada.

## Exemplo: o mesmo trabalho nos dois runtimes

<InteractiveCodeSnippet
    src="code/mod12/runtime-tasks.rs"
    allowExecute={true}
    allowEdit={true} />

```text
current_thread: a concluído | b concluído
joinset: rapida concluído
joinset: lenta concluído
spawn_blocking: 5050
```

O que observar:

- no `current_thread`, `a` (50 ms) e `b` (5 ms) são criadas antes de qualquer
  `await`; as duas avançam quando a outra dorme. O resultado é concorrência, não
  paralelismo;
- no `JoinSet`, `rapida` termina primeiro e sai primeiro do `join_next`: a ordem
  é a de conclusão, não a de criação. Se você precisa de ordem estável, colete
  e ordene depois;
- `spawn_blocking` devolve `Result` porque a closure pode entrar em panic;
  trate o `JoinError` em vez de ignorar.

:::info[`block_in_place` não é para iniciantes]
Em runtime `multi_thread` existe `tokio::task::block_in_place`, que transforma o
worker atual em thread bloqueante. Ele não existe no `current_thread` e é fácil
de usar errado. `spawn_blocking` resolve a mesma necessidade sem essa armadilha.
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| `spawn` com empréstimo local | E0373/E0597: a task exige `'static` | mova os dados ou use `Arc` |
| Esquecer o `.await` no `JoinHandle` | a task roda, mas o resultado e o panic são ignorados | guarde e dê `await` (ou use `JoinSet`) |
| Bloqueio dentro de `async` | worker travado; outras tasks param | `spawn_blocking` para I/O síncrono e CPU |
| `current_thread` esperando paralelismo | tasks nunca rodam ao mesmo tempo | use `multi_thread` ou paralelize fora do runtime |
| `JoinSet` descartado cedo | tasks restantes são abortadas | drene com `join_next` até `None` |
| Contar com ordem de conclusão | saída muda entre execuções | colete e ordene por chave |

</div>
<div className="col col--5">

<LessonFigure
    name="owner"
    alt="Ferris segurando uma chave ao lado de uma caixa etiquetada, representando a posse do future entregue ao runtime."
    caption="A task recebe a posse do future; o runtime decide quando ela avança."
    size="medium"
/>

</div>
</div>

## Resumo

- `multi_thread` usa vários workers; `current_thread` usa um e facilita
  determinismo e testes.
- `spawn` exige `Send + 'static` e roda independente do handle; `JoinSet` agrupa
  tasks dinâmicas e devolve na ordem de conclusão.
- Derrubar o `JoinSet` aborta o que sobrou; dropar o `JoinHandle` não.
- `spawn_blocking` isola I/O síncrono e CPU da pool async.

<LessonComplete
    moduleId="rust-middle-module-2"
    lessonId="1-runtime-tasks"
/>

Criar task é fácil; o difícil é parar sem deixar trabalho pela metade. Próxima
aula: [Cancelamento](./2-cancelamento.md).
