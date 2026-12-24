---
sidebar_position: 4
sidebar_label: 4. Paralelismo com rayon
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Paralelismo com rayon quando compensa

## Objetivo

- decidir entre paralelismo de CPU, `async` para espera e concorrência com
  threads;
- usar `par_iter`, `fold`, `reduce` e `par_sort` do `rayon` sem perder a
  determinismo;
- entender work stealing, granularidade e o custo de dividir trabalho;
- estimar o ganho com a lei de Amdahl e medir o speedup variando threads;
- chamar `rayon` dentro de um handler `async` com `spawn_blocking`;
- reconhecer os casos em que paralelizar piora.

<LessonFigure
    name="corrida"
    alt="Ferris dividindo uma pilha de tarefas entre vários corredores e juntando os resultados no final."
    caption="Paralelismo compensa quando há CPU suficiente para dividir e pouco custo para juntar."
    size="small"
    align="right"
/>

O `rayon` transforma um iterador sequencial em paralelo com uma mudança pequena
de API. Isso é perigoso: é igualmente fácil paralelizar trabalho que não
compensa. Antes de adicionar `par_iter`, pergunte se o custo dominante é CPU e
se o volume justifica dividir o trabalho. Se o custo é espera de rede ou banco,
a resposta está em `async` e concorrência, não em mais threads de CPU.

## CPU-bound versus I/O-bound

- **CPU-bound:** parsing, compressão, hash, cálculo, processamento de imagem.
  Mais núcleos reduzem o wall time se o trabalho for divisível e não houver
  contenção.
- **I/O-bound:** rede, disco, banco. Mais threads de CPU não ajudam; o ganho
  vem de esperar várias operações ao mesmo tempo com `async` ou de threads que
  não bloqueiam o runtime.

O pipeline do laboratório é CPU-bound no parse e na agregação. A geração de
dados poderia ser paralela, mas aloca `String` e disputa o alocador; o ganho
tende a ser menor e a complexidade maior. Comece pelo trecho que o perfil
apontou como quente.

## Lei de Amdahl e o custo de juntar

Se uma fração `p` do tempo pode ser paralelizada e o restante é sequencial, o
ganho máximo com `n` threads é:

```text
speedup(n) = 1 / ((1 - p) + p / n)
```

Com `p = 0.9`, mesmo infinitas threads não passam de 10x. Com `p = 0.5`, o teto
é 2x. Além disso, dividir e reduzir tem custo: criar tarefas, mover dados entre
threads, alocar por worker e sincronizar no fim. Para lotes pequenos, esse custo
pode ser maior que o trabalho. `rayon` usa work stealing: workers roubam metades
da fila quando terminam, então cargas irregulares se equilibram, mas o custo de
divisão continua existindo.

## `par_iter`, `fold` e `reduce`

O exemplo compara uma soma com hash sequencial e a mesma conta em paralelo. A
redução usa `wrapping_add`, que é associativa, para que o resultado seja o mesmo
independentemente da ordem em que os workers terminam:

<InteractiveCodeSnippet
    src="code/mod18/rayon-paralelo.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
sequencial=(99746369, 8998832466398563369)
paralelo=(99746369, 8998832466398563369)
iguais=true
```

O `fold` do `rayon` cria um acumulador local por tarefa e o `reduce` junta os
acumuladores. Não há lock no caminho quente. Se a agregação precisa de
determinismo, prefira operações associativas e comutativas (somas inteiras com
`wrapping_add`, XOR, contagens) ou preserve a ordem com `map` seguido de
`collect` em `Vec` e ordene no final. Somas de ponto flutuante não são
associativas: `(a + b) + c` pode diferir de `a + (b + c)`. Se precisar de
paralelismo com float determinístico, use `par_chunks` e reduza na ordem dos
blocos.

Outras ferramentas do `rayon`:

- `par_sort` e `par_sort_unstable` para ordenar grandes coleções;
- `par_chunks` para processar blocos com custo previsível;
- `with_min_len` e `with_max_len` para controlar granularidade;
- `rayon::join` para dividir duas tarefas explícitas;
- `ThreadPoolBuilder::new().num_threads(n).build()` para um pool próprio e
  `pool.install(|| ...)` para rodar dentro dele.

Evite `Mutex` compartilhado dentro de `par_iter`: o lock serializa o trecho e
pode comer todo o ganho. Prefira acumulador local e redução.

## Medindo o speedup

Não confie em um speedup teórico. Meça variando o número de threads com o mesmo
código e o mesmo lote:

```bash showLineNumbers
PATH="target/release"
for threads in 1 2 4 8; do
  echo "threads=$threads"
  RAYON_NUM_THREADS=$threads "$PATH/alvo" 
done
```

Em uma máquina com 4 núcleos físicos, 8 threads podem não melhorar ou até piorar
por hyper-threading e contenção. O resultado depende da máquina, do lote e do
ambiente. Registre a metodologia (lote, threads, comando, número de execuções)
e use `criterion` para comparar as versões, em vez de publicar um número de
speedup sem contexto. Em código real, escolha o número de threads pelo pool do
processo ou deixe o padrão do `rayon` (núcleos disponíveis) e limite a
concorrência quando o serviço tem outras cargas.

## `rayon` dentro do `async`

Chamar `par_iter` diretamente em um handler `async` bloqueia o worker do Tokio
enquanto espera o pool do `rayon` e enquanto o pool executa. O padrão seguro é
mover o trabalho CPU-bound para `spawn_blocking`:

<InteractiveCodeSnippet
    src="code/mod18/rayon-async.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
total=154998450000
```

O closure do `spawn_blocking` precisa ser `'static` e `Send`; por isso os
valores são movidos para dentro dele. Não segure lock nem referência para uma
transação de banco durante a chamada. Se o pool de bloqueio do Tokio estiver
saturado, outras tarefas que dependem dele atrasam: limite a concorrência com
`Semaphore` ou um pool `rayon` dedicado com número de threads controlado.

## Fork-join e work stealing

```mermaid
flowchart TB
    R["Lote de linhas"] --> S["Split em tarefas"]
    S --> W1["Worker 1"]
    S --> W2["Worker 2"]
    S --> W3["Worker 3"]
    S --> W4["Worker 4"]
    W1 --> F1["Acumulador local"]
    W2 --> F2["Acumulador local"]
    W3 --> F3["Acumulador local"]
    W4 --> F4["Acumulador local"]
    F1 --> RD["Reduce com soma associativa"]
    F2 --> RD
    F3 --> RD
    F4 --> RD
    RD --> O["Resultado deterministico"]
```

## Quando não usar

- **Lote pequeno:** abaixo de alguns milhares de itens baratos, o custo de
  dividir supera o ganho. Meça com lote realista.
- **Trabalho limitado por I/O:** rede, disco ou banco não escalam com `rayon`;
  use `async` ou I/O paralelo.
- **Estado compartilhado:** se cada iteração precisa de um lock ou de um cache
  compartilhado, a contenção pode zerar o ganho. Reduza por thread primeiro.
- **Efeitos colaterais ordenados:** logs, inserts ou envios de mensagem que
  precisam de ordem. Colete resultados e processe em ordem depois.
- **Latência sensível com pool saturado:** paralelizar uma requisição pode
  consumir todos os núcleos e atrasar as outras. Limite a concorrência por
  requisição.
- **Se o sequencial já atende o orçamento:** não adicione complexidade sem
  necessidade. O melhor ganho é o que você consegue manter e provar.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `par_iter` no handler deixa a API lenta | pool de CPU bloqueia worker do Tokio | envolva em `spawn_blocking` e limite a concorrência |
| resultado muda entre execuções | redução não associativa, como float ou `HashMap` | use soma inteira com `wrapping_add` ou ordene o resultado |
| ganho quase zero | lote pequeno ou trabalho I/O-bound | meça o lote real e paralelize somente CPU |
| ganho piora com mais threads | contenção de cache, alocador ou hyper-threading | teste 1, 2, 4, 8 threads e escolha o ponto de equilíbrio |
| `cannot borrow ... as mutable` | closure paralela capturando estado mutável | acumulador local por tarefa e `reduce`, ou `Mutex` só se inevitável |
| `rayon` não compila em `async` | falta mover dados para `'static` | mova `Vec`/dados para o closure de `spawn_blocking` |

## Resumo

- Paralelize trabalho CPU-bound de tamanho suficiente; I/O pede `async` ou
  concorrência de I/O.
- A lei de Amdahl limita o ganho; divisão, redução e alocação também custam.
- `par_iter` com `fold` e `reduce` evita locks; mantenha a redução associativa
  para resultado determinístico.
- Meça o speedup variando threads e o lote, sem prometer número fixo.
- Em `async`, mova o trabalho do `rayon` para `spawn_blocking`.
- Não paralelize lote pequeno, I/O, estado compartilhado ou efeitos ordenados.

<LessonComplete
    moduleId="rust-middle-module-8"
    lessonId="4-paralelismo-rayon"
/>

Agora que o código está mais enxuto e paralelo, falta o perfil de release:
[Release, LTO e pós-otimização](./5-release-lto-medicao.md).
