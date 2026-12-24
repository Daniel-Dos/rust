---
sidebar_position: 1
sidebar_label: 1. Medir antes de otimizar
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Medir antes de otimizar

## Objetivo

- entender por que otimizar sem medir costuma trocar um gargalo por outro;
- escrever um benchmark confiável com `criterion`;
- usar `std::hint::black_box` para impedir que o otimizador apague o trabalho;
- reconhecer armadilhas de microbenchmark: I/O, dados pequenos e máquina
  ruidosa;
- comparar versões com `--save-baseline` e `--baseline`.

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro-negro com gráficos e contas, planejando uma medição antes de alterar o código."
    caption="A primeira otimização é transformar uma suspeita em uma hipótese mensurável."
    size="small"
    align="right"
/>

Otimizar sem medir é fácil: troca-se um `clone` por um `Rc`, adiciona-se um
cache e o código fica mais complexo. Às vezes o ganho aparece, às vezes o
gargalo era outro e a nova indireção deixou tudo mais lento. A regra é simples:
primeiro um baseline reproduzível, depois uma hipótese pequena, depois uma
comparação honesta. Se não melhorou, reverte.

## O custo de otimizar sem medir

Três erros aparecem com frequência em código Rust:

- **medir o que não importa:** otimizar uma função que responde por 2% do tempo
  enquanto o parser ou o banco respondem por 70%;
- **medir errado:** cronometrar em debug, incluir a preparação dentro do laço ou
  ler um número único sem repetição;
- **deixar o compilador medir por você:** uma conta que só existe para gerar um
  número pode ser calculada em tempo de compilação ou removida se o resultado
  não é usado.

Antes de abrir o editor para otimizar, defina a pergunta: o custo está em CPU,
em alocação, em espera de I/O ou em contenção de lock? Cada resposta pede uma
ferramenta diferente ([aula 2](./2-profiling-flamegraph-counters.md)).

## `criterion` sem mistério

O `criterion` executa o trecho várias vezes, faz aquecimento, coleta amostras
e estima um intervalo de confiança em vez de devolver um número solto. A versão
usada no curso é `criterion` 0.8.2, com MSRV 1.86, compatível com Rust 1.100 e
edition 2024.

O fluxo mínimo na crate:

```toml showLineNumbers
[dev-dependencies]
criterion = "0.8"

[[bench]]
name = "bench_criterio"
harness = false
```

O arquivo fica em `benches/bench_criterio.rs`. O `harness = false` desliga o
harness de teste padrão do Cargo e deixa o `criterion_main!` rodar o
benchmark:

<InteractiveCodeSnippet
    src="code/mod18/bench-criterio.rs"
    allowExecute={false}
    allowEdit={false} />

Rode com:

```bash showLineNumbers
cargo bench --bench bench_criterio
```

A saída muda conforme CPU, carga e versão do compilador. O **formato** é o que
importa:

```text
processar_1000          time:   [364.72 ns 376.96 ns 393.66 ns]
```

Os três números são os limites inferior, a estimativa central e o limite
superior do intervalo de confiança. Um intervalo estreito dá confiança de que a
diferença entre duas versões não é ruído. Se o intervalo de uma rodada cruzar o
da outra, ainda não há evidência de ganho.

O `criterion` faz aquecimento (padrão de 3 segundos), coleta amostras (padrão
100) durante um tempo de medição (padrão 5 segundos) e analisa. Em uma máquina
lenta ou em experimento rápido, dá para diminuir o custo temporariamente:

```bash showLineNumbers
cargo bench --bench bench_criterio -- \
  --sample-size 20 --warm-up-time 0.5 --measurement-time 2
```

Para a medição final que vai para a decisão, use os padrões ou pelo menos uma
amostra suficiente para comparar distribuições.

## `black_box`, otimização e código morto

O compilador é agressivo. Se o resultado de uma função não é usado, o cálculo
pode ser eliminado. Se os argumentos são constantes, a chamada pode ser
dobrada em tempo de compilação. Em um benchmark, os dois efeitos medem o
compilador, não o seu código. `std::hint::black_box` esconde o valor do
otimizador:

<InteractiveCodeSnippet
    src="code/mod18/black-box.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
soma dos quadrados = 333833500
```

A partir do `criterion` 0.6, `criterion::black_box` está depreciado: use
`std::hint::black_box`. No benchmark, passe a entrada e o resultado por
`black_box` quando o compilador puder propagar o valor. O `b.iter` do
`criterion` já evita descartar o retorno, mas não impede que uma entrada
constante seja pré-calculada.

## Armadilhas de microbenchmark

| Armadilha | Por que engana | Como evitar |
| --- | --- | --- |
| incluir I/O ou banco no laço | a maior parte do tempo é espera, não CPU | isole a função pura; teste o caminho completo separadamente |
| dados pequenos demais | tudo cabe no cache L1 e o custo real de alocação desaparece | use tamanho próximo do lote de produção |
| preparação dentro do trecho medido | você mede a montagem do cenário, não o código | prepare fora do `b.iter` ou use `iter_batched` |
| rodar em debug | `opt-level = 0` e verificações extras distorcem | rode `cargo bench`, que usa o perfil bench baseado em release |
| máquina ruidosa | navegador, build paralelo e frequência variável aumentam o ruído | feche cargas, repita, compare com baseline salvo |
| medir uma execução | um número não tem intervalo de confiança | deixe o `criterion` coletar amostras |
| `String`/`Vec` crescendo sem capacidade | o benchmark mede realocações que poderiam ser evitadas | meça antes e depois com o mesmo tamanho de entrada |

Um benchmark não substitui teste funcional. Otimizar sem verificar que o
resultado continua igual costuma transformar ganho em bug silencioso.

## Comparando versões com baseline

O `criterion` grava resultados em `target/criterion`. Dá para nomear um
baseline e comparar a versão seguinte contra ele:

```bash showLineNumbers
# salva os resultados da versão atual
cargo bench --bench bench_criterio -- --save-baseline antes

# depois da mudança, compara com o baseline salvo
cargo bench --bench bench_criterio -- --baseline antes
```

A comparação mostra a variação percentual e se a mudança é estatisticamente
significativa:

```text
processar_1000          time:   [310.20 ns 321.45 ns 334.10 ns]
                        change: [−16.5% −12.8% −8.9%] (p = 0.02 < 0.05)
                        Performance has improved.
```

Os valores acima são apenas um exemplo de formato; o resultado real depende da
máquina. Se o baseline não existir, o `--baseline` estrito falha; use
`--baseline-lenient` quando quiser rodar mesmo sem comparação. Guarde no PR a
versão, o comando e a conclusão, não apenas o número final.

## O ciclo de otimização

```mermaid
flowchart LR
    H["Hipotese: onde esta o custo?"] --> B["Baseline com criterion"]
    B --> P["Perfil e contadores"]
    P --> M["Mudanca pequena"]
    M --> C["Benchmark e testes"]
    C --> D{"Melhorou e manteve o resultado?"}
    D -->|"sim"| S["Salvar baseline e seguir"]
    D -->|"nao"| R["Reverter e registrar o aprendizado"]
    R --> H
    S --> H
```

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| benchmark mostra tempo perto de zero | o compilador eliminou ou dobrou o cálculo | use `std::hint::black_box` na entrada e na saída |
| `criterion::black_box` emite aviso de depreciação | API antiga | importe `std::hint::black_box` |
| `no bench target named ...` | falta `[[bench]]` com `harness = false` ou caminho errado | confira `Cargo.toml` e `benches/` |
| resultados oscilam muito | amostra pequena, máquina carregada ou dados pequenos | feche cargas, aumente amostras, use dados representativos |
| ganho some em produção | o benchmark media só a função pura | meça também o fluxo real com I/O e concorrência |
| `--baseline` falha | baseline nunca foi salvo ou o nome está errado | rode antes com `--save-baseline nome` |

## Resumo

- Meça antes de otimizar; troque suspeita por hipótese e baseline.
- `criterion` faz aquecimento, amostras e intervalo de confiança, então a
  decisão deixa de depender de um número único.
- `std::hint::black_box` impede que o compilador apague ou pré-calcule o
  trabalho medido.
- Evite I/O, dados pequenos, preparação dentro do laço e benchmark em debug.
- Salve baselines e compare versões com `--save-baseline` e `--baseline`.

<LessonComplete
    moduleId="rust-middle-module-8"
    lessonId="1-medir-antes-criterion"
/>

O tempo total baixou, mas onde ele está sendo gasto? Agora entra o perfil:
[Profiling, flame graphs e counters](./2-profiling-flamegraph-counters.md).
