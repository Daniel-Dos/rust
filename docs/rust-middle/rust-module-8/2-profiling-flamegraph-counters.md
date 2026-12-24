---
sidebar_position: 2
sidebar_label: 2. Profiling e counters
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Profiling, flame graphs e counters

## Objetivo

- diferenciar tempo de CPU, tempo de parede (wall) e tempo de espera;
- gerar perfis de um binário release com símbolos usando `perf`, `samply`,
  `cargo flamegraph` ou `pprof`;
- ler um flame graph sem confundir largura com número de chamadas;
- medir alocações com um allocator instrumentado ou com `dhat`;
- observar o runtime do Tokio com `RuntimeMetrics` e spans;
- escolher a ferramenta certa para cada pergunta.

<LessonFigure
    name="rapido"
    alt="Ferris com um medidor de velocidade ao lado de um gráfico de chamadas, investigando onde o tempo de CPU é gasto."
    caption="Perfil não diz o que otimizar: diz onde o tempo foi gasto para você formular a hipótese."
    size="small"
    align="right"
/>

O benchmark responde se ficou mais rápido. O perfil responde onde o tempo está
indo. São perguntas diferentes: primeiro meça o baseline, depois use profiling
para achar a função quente, e só então volte ao benchmark para provar o ganho.

## CPU time versus wall time

- **Wall time** é o relógio de parede: inclui CPU, espera de rede, disco, locks
  e tempo de outras tarefas.
- **CPU time** é o tempo em que a thread realmente executou instruções.
- Em trabalho assíncrono, uma task pode ficar minutos no wall time sem gastar
  quase nada de CPU porque está aguardando I/O. Um flame graph de CPU não
  mostra essa espera; para ela, use spans, métricas e tempo por fase.

Se a função gasta 90% do tempo CPU em `parse_linha`, o perfil de CPU mostra
`parse_linha` largo. Se o processo gasta 90% do tempo esperando o Postgres, o
perfil de CPU fica raso e quem aponta o problema é a métrica de duração ou o
trace.

## Perfil com símbolos, não com release pelado

Flame graphs e backtraces precisam de símbolos. O perfil `release` padrão do
Cargo não inclui informação de debug; se você ainda ligar `strip = true`, ele
remove os símbolos e o perfil pode sair vazio ou com endereços ilegíveis. Use
um perfil separado para diagnosticar:

```toml showLineNumbers
[profile.profiling]
inherits = "release"
debug = true
strip = false
```

Compile com `cargo build --profile profiling` e rode o binário apontando para
esse perfil. Para benchmarks, `[profile.bench] debug = true` cumpre o mesmo
papel.

## Ferramentas de CPU

| Ferramenta | Como funciona | Quando usar |
| --- | --- | --- |
| `perf` | amostragem por hardware/software no Linux | investigação local rápida no Linux |
| `cargo flamegraph` | envolve `perf` e gera SVG com inferno | quer um flame graph direto do binário |
| `samply` | profiler portátil que abre no Firefox Profiler | Linux e macOS, timeline e múltiplas threads |
| `pprof` (crate) | amostragem dentro do processo, gera SVG ou protobuf | quer profiling no próprio código ou em CI |

O crate `flamegraph` é o que instala o subcomando `cargo flamegraph`. A crate
antiga publicada como `cargo-flamegraph` 0.0.1 é apenas um placeholder; use:

```bash showLineNumbers
cargo install flamegraph
cargo flamegraph --bin alvo --profile profiling
```

No Linux com `perf` manual:

```bash showLineNumbers
perf record -g --call-graph dwarf target/profiling/alvo
perf report
```

Com `samply`:

```bash showLineNumbers
samply record target/profiling/alvo
```

O `pprof` também pode ser chamado de dentro do processo:

<InteractiveCodeSnippet
    src="code/mod18/pprof-exemplo.rs"
    allowExecute={false}
    allowEdit={false} />

Saída (o arquivo `flamegraph.svg` é gerado no diretório atual):

```text
checksum=13194531880823694432
flamegraph.svg gerado
```

O `checksum` é determinístico; o conteúdo do SVG varia com a amostragem. Rode
com símbolos (`cargo run --profile profiling --example pprof-exemplo` ou em
debug) para o perfil ter nomes de função.

### Lendo um flame graph

- **Largura** de um quadro representa a proporção das amostras em que aquela
  função estava na pilha. Quanto mais largo, mais tempo de CPU.
- **Altura** representa profundidade de chamadas: quem chama fica abaixo, quem é
  chamado fica acima.
- Um quadro largo com filhos estreitos indica tempo gasto na própria função
  (por exemplo, um laço de parsing). Um quadro largo com um filho também largo
  indica que o custo está mais abaixo na pilha.
- Procure o caminho mais largo e compare com o seu código. Funções de biblioteca
  padrão como `memcpy`, `malloc` e `hashbrown` aparecem com frequência; elas
  apontam para alocação, cópia ou hash, que podem ser reduzidos na origem.
- Largura não é número de chamadas. Uma função chamada milhões de vezes por
  pouco tempo pode ser estreita; uma chamada lenta pode ser larga.

## Alocações: contador e `dhat`

Contar alocações é uma ótima primeira ferramenta porque é determinístico e não
precisa de ferramenta externa: um `GlobalAlloc` que incrementa dois contadores
atômicos registra quantidade e bytes. A aula 3 usa exatamente isso em um
exemplo executável. Para um diagnóstico mais rico, com pilha de chamada de quem
alocou, use `dhat`:

<InteractiveCodeSnippet
    src="code/mod18/dhat-exemplo.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
alocacoes geradas: 1000
dhat: The data has been saved to dhat-heap.json, and is viewable with dhat/dh_view.html
```

O `dhat` também imprime um resumo de bytes e blocos no stderr. Abra
`dhat-heap.json` no visualizador HTML do DHAT para ver os pontos de alocação
ordenados por custo. Use `dhat` em release com `debug = 1`, e só enquanto
perfila: o allocator instrumentado tem custo próprio. Para medição contínua no
lab, o contador simples já mostra se a otimização reduziu alocações.

## Runtime assíncrono: métricas e spans

Um flame graph de CPU não mostra task parada esperando. Para o Tokio, use
`RuntimeMetrics` e `tracing`. O handle do runtime expõe métodos estáveis como
`num_workers`, `num_alive_tasks` e `global_queue_depth`:

<InteractiveCodeSnippet
    src="code/mod18/runtime-metricas.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
workers=2
tarefas_vivas_durante=true
total=8
```

Métricas mais detalhadas de poll, filas por worker e histogramas exigem a cfg
`tokio_unstable`:

```bash showLineNumbers
RUSTFLAGS="--cfg tokio_unstable" cargo run --example runtime-metricas
```

No `axum`, prefira spans com campos seguros e úteis (rota, status, duração,
tamanho do lote) a logar o corpo inteiro. Um span por fase do pipeline permite
somar tempo dentro do handler e comparar com a latência vista pelo cliente. O
Módulo 07 já cobriu o cuidado de não colocar segredo nem PII no span.

## Alvo de profiling executável

O programa abaixo é pequeno, determinístico e tem fases marcadas com
`#[inline(never)]` para aparecerem separadas no perfil. Use-o para testar
`perf`, `cargo flamegraph`, `samply` ou `pprof`:

<InteractiveCodeSnippet
    src="code/mod18/alvo-profiling.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
registros=20000 soma=100021328 checksum=5351225053814733440
```

O checksum não muda entre execuções; o tempo, sim. Compile em release ou no
perfil `profiling` antes de gerar o flame graph.

## Qual ferramenta usar

```mermaid
flowchart TD
    Q1{"Precisa comparar duas versoes?"} -->|"sim"| C["criterion com baseline"]
    Q1 -->|"nao"| Q2{"O custo e CPU em funcoes?"}
    Q2 -->|"sim"| P["perf, samply, cargo flamegraph ou pprof"]
    Q2 -->|"nao"| Q3{"O custo e heap?"}
    Q3 -->|"sim"| H["dhat ou allocator contador"]
    Q3 -->|"nao"| Q4{"O custo e espera ou gargalo async?"}
    Q4 -->|"sim"| T["RuntimeMetrics, spans e tempo por fase"]
    Q4 -->|"nao"| M["Wall time, logs com request id e teste de carga"]
```

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| perfil vazio ou só com endereços | release sem debug ou com `strip = true` | compile com `--profile profiling` (`debug = true`) |
| flame graph mostra tudo em `__libc_start_main` | binário sem símbolos ou com frame pointers ruins | use um perfil com debug symbols e, se preciso, `-C force-frame-pointers=yes` |
| perfil de CPU não explica lentidão | custo é espera de I/O ou lock, não CPU | meça wall time, spans e durações por fase |
| `cargo flamegraph` não encontrado | instalou a crate errada ou não está no PATH | `cargo install flamegraph` (crate 0.6+) e confira `~/.cargo/bin` |
| `pprof` gera SVG de 0 bytes | build sem símbolos ou amostragem curta demais | rode com perfil com debug e mais trabalho amostrado |
| `dhat` deixa programa lento | allocator instrumentado custa mais | use só na sessão de diagnóstico e em release com `debug = 1` |
| `RuntimeMetrics` não compila para métricas extras | método depende de `tokio_unstable` | `RUSTFLAGS="--cfg tokio_unstable"` apenas quando precisar |

## Resumo

- Wall time inclui espera; CPU time mostra execução. Escolha a métrica certa
  antes de escolher a ferramenta.
- Flame graph precisa de um build com símbolos; separe um perfil `profiling` ou
  `[profile.bench] debug = true`.
- `perf`, `cargo flamegraph`, `samply` e `pprof` respondem onde está o CPU;
  `dhat` ou um contador de allocator respondem sobre heap.
- No Tokio, `RuntimeMetrics` e spans mostram fila, workers e tempo por fase.
- Largura no flame graph é proporção de tempo, não contagem de chamadas.

<LessonComplete
    moduleId="rust-middle-module-8"
    lessonId="2-profiling-flamegraph-counters"
/>

O perfil apontou alocação e espera. O próximo passo é cortar o desperdício:
[Alocações, clones e bloqueios em async](./3-alocacoes-clones-async.md).
