---
sidebar_position: 5
sidebar_label: 5. Medição, baseline e benchmark
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Medição, baseline e benchmark

## Objetivo

- definir workload, baseline e critério de sucesso antes de otimizar;
- escrever um benchmark simples com aquecimento, amostras, mediana e
  `black_box`;
- separar teste de correção (sempre verde) de teste de desempenho (comparação
  medida, sem limiar frágil em CI);
- interpretar resultados e evitar as armadilhas mais comuns de microbenchmark.

## Protocolo mínimo

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro com colunas de baseline, versão otimizada, amostras e mediana, com um cronômetro sobre a mesa."
    caption="Um benchmark só é útil se o baseline, a carga e o critério de comparação estiverem fixados antes."
    size="small"
    align="right"
/>

Um benchmark reprodutível tem seis partes:

1. **Baseline:** a implementação simples e correta que você quer bater. No
   `armazem`, é o `armazem-wal` com CRC de tabela e leitura que aloca.
2. **Oráculo:** os dois caminhos precisam produzir o mesmo resultado (CRC,
   registros, contagens). Se divergirem, o tempo da versão rápida não significa
   nada.
3. **Carga representativa:** dados de tamanho e distribuição parecidos com o uso
   real. Um log de 10 bytes mede overhead de função; um de 8 mil registros
   mede o que interessa.
4. **Aquecimento:** rode uma ou mais vezes antes de cronometrar. Isso aquece
   caches, páginas e preditor de branches e evita medir o arranque.
5. **Amostras e mediana:** colete várias execuções e use a mediana (ou
   percentil). Uma única medição sofre com agendamento, frequência da CPU e
   ruído do sistema.
6. **`black_box`:** impeça o compilador de eliminar o cálculo cujo resultado
   não é usado. Use tanto na entrada (para não constant-folding) quanto no
   resultado.

O exemplo abaixo compara um parser que copia chave/valor para `String` com a
versão zero-copy, usando o mesmo protocolo:

<InteractiveCodeSnippet
    src="code/mod25/bench_metodologia.rs"
    allowExecute={true}
    allowEdit={true} />

Saída (os tempos variam por máquina e por execução):

```text
assinatura conferida: 1288000
baseline com cópia mediana: 2.029 ms
zero-copy mediana:          0.424 ms
razão baseline/zero-copy: 4.79x
```

O que torna a comparação honesta:

- os dois lados processam exatamente o mesmo texto e produzem a mesma
  assinatura (`pares * 131 + bytes`);
- o aquecimento acontece antes das amostras;
- cada amostra é cronometrada só na chamada da função, com `Instant`;
- `black_box` impede que o LLVM apague o loop porque o resultado não era
  impresso;
- a razão é calculada sobre medianas, não sobre um pico isolado.

## Benchmark no `armazem`

O crate `armazem-fast` traz o binário `armazem-bench`, que mede três caminhos:

```bash showLineNumbers
cd static/code/mod25/projeto
cargo run --release -q -p armazem-fast --bin armazem-bench
```

Saída de referência em uma máquina x86_64 com SSE4.2 (números variam):

```text
registros=8000 bytes=708312
crc_baseline_ms=2.387 crc_rapido_ms=0.094
parse_baseline_ms=7.067 parse_rapido_ms=0.323
indice_btree_ms=16.687 indice_soa_ms=11.333
memoria_indice_soa_bytes=800000 indice_entradas=20000
resultado_crc=4272736386 registros_conferidos=8000
```

Observe o que o binário faz antes de imprimir: compara CRC rápido com baseline,
converte `RegistroRef` em `Registro` dono e compara com `ler_tudo`, verifica
que o índice tem as mesmas chaves do `BTreeMap`. **Se a conferência falhar, o
processo entra em pânico antes de mostrar tempo.** O resultado temporal só é
aceitável junto com a prova de equivalência.

Também é possível medir contagem de trabalho com cachegrind (lento, mas sem
ruído de relógio):

```bash showLineNumbers
cargo build --release -p armazem-fast --bin armazem-bench
valgrind --tool=cachegrind --cachegrind-out-file=/tmp/cg.out \
    target/release/armazem-bench
cg_annotate /tmp/cg.out | head -30
```

## Teste de correção versus teste de desempenho

Uma armadilha comum é colocar `assert!(tempo < 10ms)` em teste de unidade ou
CI. Isso gera falhas intermitentes em máquinas carregadas, diferentes CPUs e
modos de build. A divisão saudável é:

| Tipo | O que valida | Onde roda |
| --- | --- | --- |
| Teste de correção | CRC igual, registros iguais, índice igual ao `BTreeMap` | `cargo test`, CI, sempre |
| Benchmark | tempo/instruções contra baseline | manual ou job separado, `--release` |
| Perfil | onde o tempo é gasto | investigação pontual |

O `armazem-bench` confere a correção com `assert_eq!` e imprime os tempos sem
limiar. Assim o CI nunca fica instável e a comparação de desempenho fica
explícita para quem roda.

## Como ler um resultado

- **Olhe a razão e o absoluto:** “2,5x mais rápido” em 0,01 ms pode ser ruído;
  “de 7 ms para 0,3 ms” em 8 mil registros é ganho real.
- **Verifique se o gargalo mudou:** depois de acelerar CRC, o próximo custo
  pode ser parsing ou alocação. Meça de novo em vez de assumir.
- **Cuidado com cache quente:** repetir a mesma entrada em loop pode deixá-la
  no cache L1. Se o uso real lê arquivos grandes, inclua dados que não cabem no
  cache ou separe as medições.
- **Não compare builds diferentes:** debug versus release, PGO ligado versus
  desligado, máquinas diferentes. Mantenha as condições iguais para os dois
  lados.
- **Registre a configuração:** CPU, compilador, flags e comando de execução.
  Se o número não puder ser reproduzido, ele não serve de decisão.

## Erros comuns

- **Otimizar sem baseline.** Sem a versão anterior medida, não há como saber
  se o ganho veio da mudança ou do ruído.
- **Medir uma vez.** O resultado pode ser sorte de agendamento. Use várias
  amostras e mediana.
- **Esquecer `black_box`.** O compilador pode remover o cálculo ou hoistar a
  chamada para fora do loop, e o tempo vira ficção.
- **Comparar resultados diferentes.** Uma versão que produz outro CRC ou outro
  índice não está mais rápida; está errada. O oráculo vem antes do cronômetro.
- **Benchmark em debug.** `cargo run` sem `--release` mede outra coisa. Use
  `cargo run --release` ou `cargo bench`.
- **Confundir microbenchmark com sistema.** Um parser 10x mais rápido pode
  quase não mudar o tempo ponta a ponta se o custo dominante for `fsync` ou
  rede. Meça o caminho que importa.
- **Aceitar ganho que piora memória ou complexidade sem justificativa.** Trocar
  um `BTreeMap` por índice SoA pode reduzir alocações e aumentar complexidade;
  registre o trade-off (memória, manutenção) junto com o número.

## Resumo

Medir antes de otimizar exige baseline, oráculo de equivalência, carga
representativa, aquecimento, amostras e mediana com `black_box`. Testes de
correção garantem que a versão rápida continua certa; benchmarks em release e
perfis mostram o ganho e o próximo gargalo. No `armazem`, o `armazem-bench`
compara CRC, parsing e índice contra o `armazem-wal` e falha se os resultados
divergirem; o tempo só vale depois que a conferência passa.

<LessonComplete
    moduleId="rust-advanced-module-7"
    lessonId="5-medicao-baseline"
/>
