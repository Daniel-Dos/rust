---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: pipeline de importação do catálogo em quatro etapas

<div className="row">
<div className="col">

**Objetivo:** montar um pipeline de importação do catálogo em memória com
dados determinísticos, medir o baseline com `criterion`, diagnosticar
alocações e tempos por fase, otimizar sem mudar o resultado e validar o perfil
de release com LTO.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco anotando alocações e tempos de um pipeline em um quadro, ao lado de um cronômetro e de um contador."
    caption="Quatro etapas cumulativas: baseline, diagnóstico, otimização e validação em release."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Medir antes de otimizar](./1-medir-antes-criterion.md);
- [Profiling, flame graphs e counters](./2-profiling-flamegraph-counters.md);
- [Alocações, clones e bloqueios em async](./3-alocacoes-clones-async.md);
- [Paralelismo com rayon](./4-paralelismo-rayon.md);
- [Release, LTO e validação](./5-release-lto-medicao.md).

Este laboratório **não precisa de Docker, Postgres nem RabbitMQ**. Todo o
pipeline roda em memória, com dados sintéticos determinísticos a partir de uma
semente fixa.

Crie a crate de exercício:

```bash showLineNumbers
cargo new mod8-lab --bin
cd mod8-lab
```

Substitua o `Cargo.toml` gerado por:

```toml showLineNumbers
[package]
name = "mod8-lab"
version = "0.1.0"
edition = "2024"

[dependencies]
rayon = "1.12"

[dev-dependencies]
criterion = "0.8"

[[bench]]
name = "passo-1"
harness = false

[[bench]]
name = "passo-4"
harness = false

[profile.release]
lto = "thin"
codegen-units = 1
strip = true
```

Crie as pastas `src/bin` e `benches`. Cada etapa é um binário em
`src/bin/passo-N.rs`; os arquivos de benchmark ficam em `benches/passo-1.rs` e
`benches/passo-4.rs`. Rode com:

```bash showLineNumbers
cargo run --bin passo-1
cargo run --bin passo-2
cargo run --bin passo-3
cargo run --release --bin passo-4
```

O fluxo das quatro etapas:

```mermaid
flowchart LR
    D["Dados deterministicos (seed 42)"] --> B["1. Baseline + criterion"]
    B --> M["2. Contador de alocacoes e tempos"]
    M --> O["3. Emprestimos, pre-alocacao e rayon"]
    O --> V["4. Release com LTO e validacao"]
    V --> C["criterion comparado ao baseline"]
    C -->|"mesmo checksum e menos alocacoes"| OK["Concluido"]
    C -->|"regressao"| M
```

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-intermediario-modulo-8" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Baseline e criterion" default>

  **Objetivo:** implementar o pipeline de importação funcional e um benchmark
  com `criterion`, registrando contagem, rejeitados e checksum.

  **Tarefas:**

  1. Gere em memória `REGISTROS = 5_000` linhas em formato CSV, determinísticas
     a partir de `SEED = 42`, no formato `SKU,nome,categoria,preco_centavos,estoque`,
     usando um LCG simples e uma das cinco categorias fixas. Não é preciso
     criar arquivo `.csv`: o pipeline recebe as linhas como `Vec<String>`.
  2. No baseline, faça parse alocando `String` para SKU e categoria, colete para
     um vetor, filtre registros com preço ou estoque zero e clone os válidos em
     outro vetor.
  3. Agregue por categoria em um `BTreeMap` (quantidade e valor em centavos) e
     calcule o checksum FNV-1a por registro, somando com `wrapping_add`.
  4. Imprima `total`, `rejeitados`, `checksum` e as categorias ordenadas.
  5. Crie `benches/passo-1.rs` com `criterion`, preparando as linhas fora do
     `b.iter` e usando `std::hint::black_box` na entrada e no retorno.
  6. Salve o baseline: `cargo bench --bench passo-1 -- --save-baseline antes`.

  **Dica:** o `BTreeMap` ordena as categorias por nome, o que torna a saída
  estável. Mantenha o mesmo algoritmo de hash e a mesma semente nas etapas
  seguintes; o checksum é o contrato de que a otimização não mudou o resultado.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod18/lab/passo-1-baseline.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 1: baseline
  total=4673 rejeitados=327 checksum=11451278503492702865
  categorias:
    cabo: qtd=911 valor=2241742667
    monitor: qtd=945 valor=2478244111
    mouse: qtd=973 valor=2578941441
    teclado: qtd=884 valor=2235660122
    webcam: qtd=960 valor=2461079618
  ```

  O arquivo de benchmark fica assim:

  <InteractiveCodeSnippet
      src="code/mod18/lab/bench-passo-1.rs"
      allowExecute={false}
      allowEdit={false} />

  A saída do `criterion` tem formato estatístico e números que variam por
  máquina e carga. O formato é este (valores ilustrativos):

  ```text
  importar_catalogo_5000  time:   [2.2780 ms 2.4079 ms 2.5724 ms]
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod18/lab/passo-1-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-2" label="2 · Diagnóstico">

  **Objetivo:** adicionar um contador global de alocações e separar o tempo e
  as alocações por fase, descobrindo qual etapa domina o custo.

  **Tarefas:**

  1. Implemente um `GlobalAlloc` que envolve `System` e incrementa contadores
     atômicos de alocações e bytes e registre-o com `#[global_allocator]`.
  2. Separe a importação em três funções ou blocos: parse, filtro com clone e
     agregação. Zere os contadores e o `Instant` antes de cada fase.
  3. Imprima, por fase, alocações, bytes e `tempo_us`, além dos totais e do
     tempo de geração.
  4. Rode várias vezes e confirme que alocações, bytes, total, rejeitados e
     checksum são estáveis, enquanto `tempo_us` varia.
  5. Opcional: compile com `--profile profiling` (ou debug com símbolos) e
     gere um perfil com `cargo flamegraph` ou `perf` para confirmar a fase
     quente.

  **Dica:** `Instant::now()` e a leitura dos contadores não alocam, então não
  sujam a medição. O parse e o clone aparecem como os maiores custos. O
  objetivo não é medir nanômetros, e sim direcionar a otimização.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod18/lab/passo-2-diagnostico.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 2: diagnostico
  total=4673 rejeitados=327 checksum=11451278503492702865
  fase parse: alocacoes=20012 bytes=2087301 tempo_us=<variavel>
  fase filtro: alocacoes=9346 bytes=73802 tempo_us=<variavel>
  fase agregacao: alocacoes=4675 bytes=27728 tempo_us=<variavel>
  alocacoes totais=34033 bytes totais=2188831 tempo_geracao_us=<variavel>
  categorias:
    cabo: qtd=911 valor=2241742667
    monitor: qtd=945 valor=2478244111
    mouse: qtd=973 valor=2578941441
    teclado: qtd=884 valor=2235660122
    webcam: qtd=960 valor=2461079618
  ```

  Os números de `alocacoes`, `bytes`, `total`, `rejeitados` e `checksum` são
  estáveis para esta versão; os campos `<variavel>` são números de
  microssegundos impressos pelo programa e mudam a cada execução.

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod18/lab/passo-2-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-3" label="3 · Otimização">

  **Objetivo:** eliminar clones e intermediários, pré-alocar o que é possível
  e usar `rayon` apenas na fase CPU-bound, mantendo o checksum idêntico.

  **Tarefas:**

  1. Faça o parse por empréstimo com `linha.split(',')`, sem `Vec<&str>`
     intermediário e sem criar `String` por registro.
  2. Agregue em arrays fixos na stack (um índice por categoria) dentro de um
     `par_iter().fold(...).reduce(...)`, sem `Mutex` e sem alocar por linha.
  3. Inicialize o pool do `rayon` antes de zerar o contador de alocações, para
     não contar a criação das threads no resultado.
  4. Ordene as categorias por nome no fim para igualar a saída do baseline.
  5. Confirme que `total`, `rejeitados`, `checksum` e categorias são idênticos
     aos do passo 1 e que as alocações caíram de 34.033 para 7.

  **Dica:** use `wrapping_add` na redução para que a soma seja associativa e o
  checksum não dependa da ordem de conclusão dos workers. A geração de linhas
  continua sequencial: é a parte que aloca `String`, não a fase que o perfil
  apontou como CPU-bound.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod18/lab/passo-3-otimizacao.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 3: otimizado
  total=4673 rejeitados=327 checksum=11451278503492702865
  alocacoes=7 bytes=509
  tempo_geracao_us=<variavel> tempo_importacao_us=<variavel>
  categorias:
    cabo: qtd=911 valor=2241742667
    monitor: qtd=945 valor=2478244111
    mouse: qtd=973 valor=2578941441
    teclado: qtd=884 valor=2235660122
    webcam: qtd=960 valor=2461079618
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod18/lab/passo-3-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-4" label="4 · Release, LTO e validação">

  **Objetivo:** validar baseline e otimizado no mesmo binário, compilar em
  release com LTO e comparar o benchmark com o baseline salvo.

  **Tarefas:**

  1. Reúna `importar_baseline` e `importar` (otimizado) no mesmo programa.
  2. Rode os dois sobre as mesmas linhas, medindo alocações separadamente;
     afirme que `Resumo` é igual (`PartialEq`) e que o otimizado aloca menos.
  3. Imprima `debug_assertions`, o resumo, as alocações dos dois e os três
     booleanos de validação.
  4. Compile e rode em release com `lto = "thin"`, `codegen-units = 1` e
     `strip = true`; confirme `debug_assertions=false` e os mesmos valores.
  5. Copie `bench-passo-4.rs` para `benches/passo-4.rs` e rode
     `cargo bench --bench passo-4 -- --baseline antes` (se o baseline ainda não
     existir, salve primeiro com o passo 1).

  **Dica:** no release, `debug_assertions` falso é esperado. Não compare tempos
  absolutos entre máquinas diferentes; o que importa é o checksum igual, a
  queda de alocações e a melhora no `criterion` contra o baseline salvo.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod18/lab/passo-4-release-validacao.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada em release:**

  ```text
  passo 4: validacao final
  debug_assertions=false
  total=4673 rejeitados=327 checksum=11451278503492702865
  baseline: alocacoes=34033 bytes=2188831
  otimizado: alocacoes=7 bytes=509
  mesmo checksum: true
  mesmas categorias: true
  alocacoes reduzidas: true
  ```

  O benchmark de comparação:

  <InteractiveCodeSnippet
      src="code/mod18/lab/bench-passo-4.rs"
      allowExecute={false}
      allowEdit={false} />

  Saída ilustrativa do `criterion` (os números variam; o formato e o sinal de
  melhora são o que importa):

  ```text
  importar_catalogo_5000  time:   [489.81 µs 539.02 µs 612.69 µs]
                          change: [−81.127% −76.816% −72.580%] (p = 0.00 < 0.05)
                          Performance has improved.
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod18/lab/passo-4-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>
</Tabs>

## Validação final

Rode a sequência completa em uma máquina limpa:

```bash showLineNumbers
cargo run --release --bin passo-4
cargo bench --bench passo-1 -- --save-baseline antes
cargo bench --bench passo-4 -- --baseline antes
```

Confira:

- o passo 4 imprime `checksum=11451278503492702865`, `total=4673`,
  `rejeitados=327` e `debug_assertions=false`;
- as alocações caem de `34033` para `7` bytes de `2188831` para `509`;
- o benchmark do passo 4 mostra melhora estatisticamente significativa contra o
  baseline salvo (o percentual exato depende da máquina).

## Critérios de aceite

- [ ] as quatro etapas compilam sem warnings e rodam sem intervenção;
- [ ] o passo 1 imprime a contagem, os rejeitados e o checksum esperados;
- [ ] o passo 2 mostra alocações e bytes estáveis por fase, com tempos
      variáveis;
- [ ] o passo 3 mantém exatamente o mesmo resumo do baseline e cai para 7
      alocações;
- [ ] o passo 4 em release afirma igualdade de checksum, categorias e alocações
      menores, com `debug_assertions=false`;
- [ ] o benchmark do passo 4 compara com o baseline salvo e mostra melhora;
- [ ] o código não usa `unsafe` em nenhuma outra parte além do allocator
      contador;
- [ ] o pipeline só usa CPU e memória, sem serviços externos.

## Erros comuns

| Sintoma | Causa provável | Correção |
| --- | --- | --- |
| checksum muda entre baseline e otimizado | hash ou ordem dos campos mudou | use a mesma função FNV-1a e os mesmos cinco campos |
| `total` ou `rejeitados` diferem | filtro de estoque/preço zero mudou | rejeite `preco == 0 || estoque == 0` nos dois |
| alocações do passo 3 variam entre execuções | pool do `rayon` inicializado depois de zerar o contador | chame `rayon::current_num_threads()` antes de resetar |
| `Vec`/`BTreeMap` divergem na comparação | ordem das categorias diferente | ordene `por_categoria` por nome no otimizado |
| `PartialEq` não compila | `Resumo` sem `#[derive(PartialEq, Eq)]` | derive nos dois lados e compare o struct inteiro |
| benchmark não compara ao baseline | nome do benchmark ou baseline diferente | mantenha `importar_catalogo_5000` e `--save-baseline antes` |
| `alocacoes=0` no passo 4 | contador não registrado ou resete fora do escopo | confirme `#[global_allocator]` e leia após a importação |
| release demora para compilar | LTO com `codegen-units = 1` | é esperado; cacheie dependências e meça o custo |

## Aplicando no `catalogo-api`

No workspace real, o pipeline vira um módulo de importação puro e testável,
chamado pelo worker ou pelo handler HTTP:

```text
catalogo/
├── Cargo.toml                  # [profile.release] lto, codegen-units, strip
└── crates/
    ├── catalogo-core/
    │   └── src/import/         # parse, filtro, agregacao e checksum
    └── catalogo-api/
        ├── benches/            # criterion sobre lotes reais
        ├── src/
        │   ├── import.rs       # entrada do lote e spawn_blocking
        │   └── worker.rs       # canal limitado e backpressure
        └── tests/              # checksum e contagem como regressao
```

Checklist de integração:

- [ ] bench com tamanho de lote próximo ao de produção, não com dez linhas;
- [ ] contador de alocações ou `dhat` no caminho de importação antes e depois;
- [ ] parse por empréstimo e sem `collect` intermediário no caminho quente;
- [ ] `Vec` e buffers com `with_capacity` quando o tamanho é conhecido;
- [ ] `rayon` dentro de handler `async` apenas via `spawn_blocking`, com
      concorrência limitada;
- [ ] canais limitados entre produtor e consumidor, com backpressure;
- [ ] `[profile.release]` com LTO e `codegen-units` medidos, e perfil
      `profiling` separado com símbolos;
- [ ] teste de regressão que compara checksum e contagem antes e depois de
      refatorações;
- [ ] benchmark comparado com baseline no PR, com metodologia registrada.

## Desafio extra (opcional)

1. Rode o passo 2 com `dhat` em release com `debug = 1` e identifique as três
   funções que mais alocam.
2. Troque o vetor de categorias por um `HashMap<&str, (usize, u64)>` local por
   worker e compare o custo de alocação e o tempo com a versão em array.
3. Adicione um parâmetro de tamanho de lote ao binário e compare o speedup do
   `rayon` com 5 mil, 50 mil e 500 mil linhas para achar o ponto em que o
   paralelismo passa a compensar.

<LessonComplete
    moduleId="rust-middle-module-8"
    lessonId="6-laboratorio"
/>

O módulo fecha com revisão, quiz e certificado: [Conclusão](./7-conclusao.md).
