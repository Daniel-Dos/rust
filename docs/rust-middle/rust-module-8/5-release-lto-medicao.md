---
sidebar_position: 5
sidebar_label: 5. Release, LTO e validação
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Release, LTO e pós-otimização

## Objetivo

- entender a diferença entre os perfis `dev`, `release` e `bench` do Cargo;
- configurar `opt-level`, `lto`, `codegen-units`, `strip` e símbolos de debug
  com intenção;
- separar o perfil de profiling do binário de release distribuído;
- avaliar o custo de compilação e a portabilidade de `target-cpu=native`;
- validar uma otimização com o mesmo resultado funcional, benchmark comparado
  e alocações menores.

<LessonFigure
    name="cargo"
    alt="Ferris ao lado de uma caixa de Cargo com engrenagens e pacotes, montando o binário em modos de compilação diferentes."
    caption="O perfil de compilação faz parte da otimização, mas não substitui medição nem teste."
    size="small"
    align="right"
/>

Depois de reduzir clones e escolher o paralelismo, muita gente liga LTO no
`release` e considera o trabalho terminado. LTO e `codegen-units` podem ajudar,
mas aumentam o tempo de compilação, mudam o binário e não corrigem um algoritmo
ruim. A ordem saudável é: medir, perfilar, melhorar o código, validar o
resultado, comparar benchmarks e só então ajustar o perfil de build.

## Perfis do Cargo

Os perfis padrão mudam bastante o código gerado:

| Perfil | Uso | Padrões relevantes |
| --- | --- | --- |
| `dev` | desenvolvimento e `cargo run` | `opt-level = 0`, `debug = true`, `debug-assertions = true`, `overflow-checks = true` |
| `release` | binário distribuído | `opt-level = 3`, `debug = false`, `lto = false`, `codegen-units = 16` |
| `bench` | `cargo bench` | herda de `release`, mas permite ajustar `debug` para profiling |
| `test` | testes | herda de `dev` |

`debug_assertions` está ligado em `dev` e desligado em `release`. Isso é útil
para testes e asserções caras, mas significa que um benchmark em `dev` mede
uma execução bem diferente da produção. O `cargo bench` usa o perfil `bench`,
não o `dev`.

## Configuração de build com propósito

Um `Cargo.toml` razoável para um serviço que quer release enxuto e profiling
diagnóstico:

```toml showLineNumbers
[profile.release]
lto = "thin"
codegen-units = 1
strip = true

[profile.bench]
debug = true

[profile.profiling]
inherits = "release"
debug = true
strip = false
```

O que cada chave faz:

- **`opt-level`**: nível de otimização do LLVM. O padrão do release é 3. Não
  vale a pena testar valores arbitrários sem medir; `s` ou `z` são para tamanho
  de binário.
- **`lto`**: `true` ou `"fat"` fazem otimização entre crates no link final;
  `"thin"` faz uma versão mais leve, com boa parte do ganho e menos custo de
  compilação. LTO pode aumentar bastante o tempo de build e o consumo de
  memória.
- **`codegen-units`**: em release o padrão é 16, o que paraleliza a geração de
  código. Diminuir para 1 dá ao LLVM uma visão maior de cada crate e pode
  melhorar o binário, ao custo de compilação mais lenta.
- **`strip`**: remove tabelas de símbolos e debug info, reduzindo o tamanho do
  binário. `strip = true` remove símbolos; se precisar de backtraces ou
  profiling, use um perfil separado com `strip = false` e `debug = true`.
- **`debug`**: `true` mantém informação de debug completa para depuradores e
  profilers. `[profile.bench] debug = true` é útil para gerar flame graphs de
  benchmarks.
- **perfil customizado**: `[profile.profiling] inherits = "release"` começa do
  release e muda só o necessário. O artefato vai para `target/profiling`.

Compile assim:

```bash showLineNumbers
cargo build --release
cargo build --profile profiling
```

E para o laboratório, compare o binário de release antes e depois de LTO:

```bash showLineNumbers
ls -lh target/release/passo-4
```

O tamanho e o tempo de build variam por projeto, plataforma e versão do
compilador; registre a diferença em vez de assumir.

## Símbolos, `strip` e profiling

Existe um conflito direto entre binário pequeno e perfil legível. Se o release
usa `strip = true`, o flame graph e o `pprof` podem perder nomes de função. O
Módulo 08 usa dois artefatos:

- **release:** `lto = "thin"`, `codegen-units = 1`, `strip = true`, para
  distribuir;
- **profiling:** herda release, mas com `debug = true` e `strip = false`, para
  investigar.

Nunca desligue `strip` no release só para depurar por hábito; crie o perfil
específico ou rode o profiling em uma build separada.

## `target-cpu=native` e portabilidade

Por padrão o Rust gera código para uma CPU genérica da arquitetura. A flag
`-C target-cpu=native` habilita instruções da CPU da sua máquina, como SIMD
mais novo. Em cálculo pesado, pode dar ganho real. O problema é a
portabilidade: um binário compilado em uma máquina com AVX-512 pode executar
instrução inválida em um servidor mais velho, encerrando com `SIGILL`.

Use com cuidado:

```bash showLineNumbers
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

Para distribuir em frota conhecida, prefira fixar `target-cpu` ou
`target-feature` no alvo de deploy, ou compile no CI para a CPU de produção. Em
biblioteca publicada, não embutir `native` no `.cargo/config.toml` sem aviso:
quem compilar em outra máquina herda a flag. Meça o ganho com `criterion` no
código real antes de aceitar a perda de portabilidade.

## Medindo o release e validando o resultado

O exemplo abaixo muda de comportamento apenas em `cfg!(debug_assertions)`, mas
o checksum tem de ser o mesmo nos dois perfis:

<InteractiveCodeSnippet
    src="code/mod18/perfil-release.rs"
    allowExecute={true}
    allowEdit={true} />

Em debug:

```text
debug_assertions=true
checksum=14653318409597686208
```

Em release:

```text
debug_assertions=false
checksum=14653318409597686208
```

Valide a otimização com três provas independentes:

1. **Resultado funcional:** testes passam e o checksum, contagem ou saída são
   idênticos aos do baseline. No laboratório, `passo-4` afirma que o resumo
   otimizado é igual ao baseline.
2. **Benchmark:** `cargo bench` no perfil correto, comparado ao baseline salvo
   com `--baseline`. Um ganho de 2% sem significância estatística não paga a
   complexidade.
3. **Recursos:** contagem de alocações, tamanho do binário ou uso de memória
   conforme o objetivo. Menos CPU com mais memória não é automaticamente uma
   vitória.

Se a mudança de perfil (LTO, `codegen-units`, `target-cpu`) foi a única
alteração, separe a comparação de código da comparação de build. Assim você
sabe quanto veio do algoritmo e quanto veio do compilador.

## Pipeline de build

```mermaid
flowchart LR
    S["Fonte edition 2024"] --> D["dev (opt-level 0, debug)"]
    S --> R["release (opt-level 3, LTO, strip)"]
    S --> P["profiling (herda release, debug symbols)"]
    S --> B["bench (herda release, debug)"]
    D --> TD["target/debug"]
    R --> TR["target/release"]
    P --> TP["target/profiling"]
    B --> TB["target/release (criterion)"]
```

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| benchmark mede código não otimizado | rodou com `cargo run` em vez de `cargo bench` | use `cargo bench` ou `--release` |
| flame graph sem símbolos | release com `strip = true` | use `[profile.profiling]` com `debug = true` |
| tempo de build explode no CI | LTO fat com muitas codegen-units reduzidas | compare `lto = "thin"` e meça o custo; cacheie dependências |
| binário não roda em outro servidor | `target-cpu=native` | compile para o alvo de produção ou remova a flag |
| checksum mudou depois de otimizar | mudança de semântica, overflow ou ordem | compare com baseline e ajuste; release desliga overflow checks |
| teste passa em debug e falha em release | diferença de `debug_assertions` ou overflow | teste os dois perfis e não dependa de asserção de debug |
| `--baseline` não compara | bench mudou de nome ou perfil | mantenha o nome e compare no mesmo perfil |

## Resumo

- `dev`, `release` e `bench` geram código diferente; benchmarking tem de usar o
  perfil `bench` ou release.
- `lto = "thin"`, `codegen-units = 1` e `strip = true` são trade-offs de tempo
  de build, tamanho e desempenho; meça antes de fixar.
- Símbolos de debug conflitam com `strip`; use um perfil `profiling` separado.
- `target-cpu=native` pode ganhar performance e quebrar portabilidade.
- Toda otimização termina com resultado funcional idêntico, benchmark comparado
  e recurso medido.

<LessonComplete
    moduleId="rust-middle-module-8"
    lessonId="5-release-lto-medicao"
/>

Hora de aplicar tudo em um pipeline realista: [Laboratório](./6-laboratorio.md).
