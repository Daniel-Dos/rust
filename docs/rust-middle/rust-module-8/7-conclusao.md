---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 08

Você começou com um pipeline de importação que parecia simples e que, medido,
revelava milhares de alocações, clones e vetores intermediários. Terminou com
benchmark reproduzível, perfil de CPU e de heap, código sem clones no caminho
quente, `rayon` aplicado onde compensa e um perfil de release com LTO validado
por medição.

## O que você aprendeu

- Otimizar sem medir é chute. A ordem é baseline, hipótese, mudança pequena,
  benchmark de volta e reversão quando o ganho não aparece.
- `criterion` faz aquecimento, amostras e intervalo de confiança. Compare
  versões com `--save-baseline` e `--baseline`, nunca com um número solto.
- `std::hint::black_box` impede que o compilador apague ou pré-calcule o
  trabalho medido; `criterion::black_box` está depreciado.
- O `criterion` precisa de `[[bench]]` com `harness = false` e roda no perfil
  `bench`, não em `dev`.
- Wall time inclui espera; CPU time mostra execução. Escolha a métrica e a
  ferramenta certas antes de olhar o perfil.
- Flame graph precisa de símbolos. Use um perfil `profiling` (`debug = true`,
  `strip = false`) em vez de tirar o `strip` do release.
- `perf`, `cargo flamegraph`, `samply` e `pprof` respondem onde está o CPU;
  `dhat` e um `GlobalAlloc` contador respondem sobre o heap.
- Largura no flame graph é proporção de tempo, não contagem de chamadas.
- No Tokio, `RuntimeMetrics` e spans mostram fila, workers e tempo por fase de
  trabalho que o perfil de CPU não enxerga.
- `String` por registro, `collect` intermediário e `Vec` sem capacidade são
  alvos clássicos de alocação no caminho quente. Empréstimos, `Cow` e
  `with_capacity` reduzem o custo.
- `MutexGuard` de `std` não atravessa `.await`; solte o lock antes de esperar
  ou use `tokio::sync::Mutex` só quando a seção crítica realmente precisa
  cruzar o `.await`.
- Trabalho bloqueante ou CPU pesada dentro de handler sai do worker com
  `spawn_blocking`; canais limitados aplicam backpressure.
- `rayon` compensa em trabalho CPU-bound de tamanho suficiente. `fold` e
  `reduce` evitam locks; a redução precisa ser associativa para o resultado ser
  determinístico.
- A lei de Amdahl e o custo de dividir limitam o ganho: meça o speedup variando
  threads e lote antes de prometer número.
- `dev`, `release` e `bench` geram código diferente. `lto = "thin"`,
  `codegen-units = 1` e `strip = true` são trade-offs de build, tamanho e
  desempenho; `target-cpu=native` ganha performance e perde portabilidade.
- Toda otimização termina com resultado funcional idêntico, benchmark
  comparado ao baseline e recurso medido.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que um benchmark em `cargo run` (debug) não serve para decisão de performance?</summary>

Porque o perfil `dev` usa `opt-level = 0`, mantém `debug-assertions = true` e
`overflow-checks = true`, então o código gerado é bem diferente do release. O
`criterion` roda no perfil `bench` (baseado em release). Comparar uma versão em
debug com outra em release mede o perfil de build, não a sua mudança.

</details>

<details>
<summary>2. O que `std::hint::black_box` evita em um benchmark?</summary>

Evita que o compilador apague o cálculo cujo resultado não é observado, ou que
pré-calcule a resposta em tempo de compilação a partir de entradas constantes.
Passe a entrada e o retorno por `black_box` quando o compilador puder
propagar o valor. `criterion::black_box` está depreciado; use a versão da
biblioteca padrão.

</details>

<details>
<summary>3. Um flame graph de CPU mostra uma função larga, mas a API está lenta. O que pode estar faltando?</summary>

Tempo de espera. Flame graph de CPU só mostra execução; espera de rede, banco,
disco ou lock não aparece. Meça wall time, tempo por fase, spans e
`RuntimeMetrics` do Tokio para ver a espera. Se o processo gasta 90% esperando
o Postgres, o perfil de CPU fica raso e o gargalo está na corrente de I/O.

</details>

<details>
<summary>4. Por que um release com `strip = true` pode gerar flame graph ilegível ou SVG vazio?</summary>

Porque `strip` remove tabelas de símbolos e informação de debug, e o perfil
precisa desses nomes para transformar endereços em funções. A correção é um
perfil separado, por exemplo `[profile.profiling] inherits = "release"` com
`debug = true` e `strip = false`, e compilar com `--profile profiling`.

</details>

<details>
<summary>5. Qual a diferença entre `dhat` e um `GlobalAlloc` contador?</summary>

O contador conta apenas quantidade de alocações e bytes, é determinístico e não
precisa de ferramenta externa, mas não mostra quem alocou. O `dhat` também
registra a pilha de chamada de cada alocação e gera um arquivo para o
visualizador DHAT, o que aponta o ponto exato do código que aloca. O `dhat`
tem custo maior e é para sessão de diagnóstico; o contador serve para medição
contínua e regressão.

</details>

<details>
<summary>6. Por que um `std::sync::MutexGuard` não pode ser segurado através de um `.await`?</summary>

Porque `MutexGuard` não é `Send`. Se ele estiver vivo no ponto de suspensão,
a future deixa de ser `Send` e `tokio::spawn` recusa a task. A correção
preferida é encerrar o escopo do guard antes do `.await`. Só use
`tokio::sync::Mutex` quando a seção crítica precisar mesmo atravessar o
`.await`, sabendo que ele é mais caro.

</details>

<details>
<summary>7. Por que `par_iter` com redução de `f64` pode variar entre execuções?</summary>

Porque a soma de ponto flutuante não é associativa: `(a + b) + c` pode diferir
de `a + (b + c)` e a ordem em que os workers terminam varia. Para reduzir sem
`Mutex` e de forma determinística, use operações associativas e comutativas
como inteiros com `wrapping_add`, XOR ou contagens, ou processe em blocos
ordenados com `par_chunks` e reduza na ordem dos blocos.

</details>

<details>
<summary>8. Qual a diferença entre validar a mudança de algoritmo e a mudança de perfil de build?</summary>

São dois experimentos. A mudança de algoritmo (remover clones, usar `rayon`,
trocar `String` por `&str`) deve ser comparada com o mesmo perfil de build,
para saber o quanto veio do código. O ajuste de perfil (`lto`, `codegen-units`,
`target-cpu`) muda o binário e deve ser comparado depois, com o código já
estável. Misturar os dois esconde qual deles causou o ganho.

</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e rodei os snippets;
- [ ] escrevo benchmarks com `criterion` e comparo com baseline salvo;
- [ ] uso `std::hint::black_box` e evito medir preparação ou I/O no laço;
- [ ] gero perfis com símbolos em um perfil `profiling` separado;
- [ ] sei escolher entre `perf`, `cargo flamegraph`, `samply`, `pprof`, `dhat`
      e `RuntimeMetrics`;
- [ ] leio largura de flame graph como tempo, não como chamadas;
- [ ] reduzo alocações no caminho quente com empréstimos, `Cow` e capacidade;
- [ ] não seguro `MutexGuard` de `std` em `.await`;
- [ ] movo trabalho bloqueante para `spawn_blocking` e uso canais limitados;
- [ ] aplico `rayon` só em CPU-bound de tamanho adequado e com redução
      associativa;
- [ ] valido a otimização com checksum igual, benchmark comparado e alocações
      menores;
- [ ] completo o laboratório (opcional) com as saídas esperadas.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| benchmark de 0 ns | o compilador eliminou o cálculo; use `std::hint::black_box` |
| `no bench target named ...` | falta `[[bench]]` com `harness = false` ou o nome não bate com o arquivo |
| `--baseline` falha com baseline inexistente | rode antes `--save-baseline nome`; use `--baseline-lenient` para rodar mesmo sem comparação |
| flame graph só com endereços | release com `strip = true` ou sem `debug = true`; use `--profile profiling` |
| perfil de CPU raso com API lenta | o custo é espera; meça wall time, spans e `RuntimeMetrics` |
| `future is not Send` no `spawn` | `MutexGuard` de `std` atravessando `.await`; solte o lock antes |
| `checksum` diferente após otimizar | mudou hash, campos, filtro ou ordem; compare com o baseline |
| resultado paralelo muda entre execuções | redução não associativa (float ou `HashMap`); use `wrapping_add` ou ordene |
| `rayon` no handler derruba latência | pool de CPU bloqueia worker do Tokio; envolva em `spawn_blocking` |
| binário release não roda em outro servidor | `target-cpu=native`; compile para o alvo de produção |
| `tests` passam em debug e falham em release | diferença de `debug_assertions` ou overflow checks |

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-middle-module-8"
    moduleName="Módulo 08: Performance e profiling"
/>

## O que vem depois

Você concluiu os oito primeiros módulos da trilha intermediária. O
[Módulo 09: Cache, Redis e resiliência](../rust-module-9/index.md) aplica
cache-aside, Redis, circuit breaker e fallback ao mesmo `catalogo-api`, e o
[Módulo 10: Testes avançados e entrega contínua](../rust-module-10/index.md)
fecha a trilha com `proptest`, tempo pausado, CI com cobertura e entrega por
digest com rollback. Depois deles, o
[projeto final opcional](../projeto-final.md) coloca o `catalogo-api` em
produção de verdade, com Postgres, segurança, mensageria, cache, performance
medida e entrega contínua, e não bloqueia o certificado. Consulte também a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).

Até a próxima!
