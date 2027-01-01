---
sidebar_position: 4
sidebar_label: 4. SIMD, runtime e perfil
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# SIMD, detecção em runtime e ferramentas de perfil

## Objetivo

- explicar quando o compilador autovectoriza um loop e quando é preciso usar
  `std::arch`;
- escrever uma função com `#[target_feature]`, `unsafe` mínimo e fallback
  escalar;
- escolher a implementação em runtime com `is_x86_feature_detected!` sem
  quebrar em CPUs mais antigas ou em outras arquiteturas;
- usar cachegrind, `cargo asm`, PGO e BOLT para achar e confirmar gargalos.

## Autovectorização primeiro

<LessonFigure
    name="rapido"
    alt="Ferris comparando um loop escalar de um byte por vez com um vetor de registros SIMD processado em paralelo."
    caption="Antes de escrever intrinsics, verifique se o loop simples já foi vetorizado pelo LLVM."
    size="small"
    align="right"
/>

O compilador consegue transformar um loop simples (somar bytes, comparar
slices, copiar memória) em instruções SIMD quando enxerga:

- iterações independentes, sem dependência carregada entre passos;
- contagem conhecida ou `chunks_exact` com resto tratado à parte;
- ausência de possíveis aliases entre entrada e saída (`&mut` e `&` não podem
  se sobrepor);
- ausência de pânico dentro do laço (índices com bounds check podem bloquear a
  vetorização; `iter()`/`chunks_exact` ajudam).

Antes de partir para `std::arch`, vale inspecionar a saída do compilador
(`cargo asm`/`objdump`) e confirmar se o loop já virou instruções vetoriais. Se
o algoritmo é intrinsecamente sequencial (como o CRC byte a byte com
acumulador dependente): a autovectorização não resolve, e aí entram intrinsics
ou uma biblioteca especializada.

## `std::arch`, `target_feature` e runtime

Uma função com `#[target_feature(enable = "sse4.2")]` só pode ser executada em
CPU que tenha essa extensão. Chamá-la em uma CPU sem o recurso é UB/illegal
instruction. Por isso:

1. a função é marcada como `unsafe fn` e documenta a precondição no `SAFETY`;
2. a função segura de entrada consulta `is_x86_feature_detected!("sse4.2")`
   (ou `std::arch::is_x86_feature_detected!`) em runtime;
3. só dentro de um bloco `unsafe` com `SAFETY` apontando para essa checagem a
   função vetorial é chamada;
4. existe sempre um fallback portátil que compila em qualquer arquitetura.

O código abaixo implementa CRC32C com a instrução `_mm_crc32_u64` (SSE4.2)
e mantém a tabela escalar como referência:

<InteractiveCodeSnippet
    src="code/mod25/simd_crc.rs"
    allowExecute={true}
    allowEdit={true} />

Saída (em uma CPU x86_64 com SSE4.2):

```text
crc32c("123456789") = 0xe3069283
SSE4.2 detectado: true
crc32c(1024 bytes) = 0xcb0e533f
conferido com o fallback escalar: true
```

Detalhes que fazem o CRC bater:

- A instrução `_mm_crc32_u64` calcula o CRC32C (Castagnoli) sobre 8 bytes por
  vez, na ordem em que aparecem no registrador. Para carregar os bytes na
  ordem do slice, use `u64::from_le_bytes`; `from_be_bytes` inverteria a ordem
  e produziria outro resultado.
- O estado inicial é `!0u64`, e o resultado final é `!(crc as u32)`, igual ao
  algoritmo de tabela. Os bytes restantes (menos de 8) usam `_mm_crc32_u8`.
- A função `crc32c_partes` aceita partes separadas porque o CRC do WAL cobre os
  16 primeiros bytes do cabeçalho **e** o payload, sem incluir o campo CRC no
  meio. Continuar o estado entre partes evita concatenar em um buffer novo.
- `#[cfg(target_arch = "x86_64")]` protege a compilação em outras arquiteturas.
  Em ARM64, por exemplo, o fallback escalar compila e funciona; se houver
  necessidade, uma implementação com NEON/CRC pode ser adicionada com a mesma
  detecção em runtime.

```mermaid
flowchart LR
    accTitle: Escolha do caminho SIMD em runtime
    accDescr: A funcao publica segura consulta a deteccao de CPU. Se SSE4.2 existe, chama a funcao target_feature em um bloco unsafe com SAFETY. Caso contrario, usa o fallback escalar portatil. As duas rotas produzem o mesmo CRC.
    Chamada["crc32c(&[u8])"] --> Detect["is_x86_feature_detected!(\"sse4.2\")"]
    Detect -->|"sim"| Seguro["unsafe { crc32c_sse42 }<br/>SAFETY: CPU verificada"]
    Detect -->|"não"| Fallback["crc32c_escalar<br/>tabela portátil"]
    Seguro --> Out["u32"]
    Fallback --> Out
```

## Perfil e otimização guiada por dados

Otimização sem perfil é adivinhação. As ferramentas se dividem em três usos:

**1. Contar trabalho (determinístico ou quase)**

- `valgrind --tool=cachegrind` mede acessos a cache e misses; é lento, mas
  estável e independente do ruído de agendamento.
- `perf stat`/`perf record` mostra ciclos, instruções, branches e cache misses
  na máquina real (Linux).
- `cargo asm`/`objdump` mostra o código gerado para confirmar se houve
  vetorização ou se sobrou bounds check.

**2. Medir tempo**

- `criterion` (crate) faz aquecimento, amostragem, intervalo de confiança e
  comparação entre execuções; é a opção mais completa para benchmarks de
  projeto.
- Um harness caseiro com `Instant`, aquecimento, mediana e `black_box` resolve
  para comparar duas versões no laboratório e não exige dependências novas.

**3. PGO e BOLT**

Profile-guided optimization usa dados de uma execução real para melhorar
layout de código, branches e inlining:

```bash showLineNumbers
RUSTFLAGS="-Cprofile-generate=/tmp/pgo-data" cargo build --release -p armazem-cli
# execute o binário com uma carga representativa
llvm-profdata merge -o /tmp/pgo-data/merged.profdata /tmp/pgo-data
RUSTFLAGS="-Cprofile-use=/tmp/pgo-data/merged.profdata" cargo build --release -p armazem-cli
```

O perfil usado no build precisa representar a carga de produção; um perfil de
teste pequeno pode piorar outros caminhos. BOLT atua depois da linkagem, no
binário final, usando o mesmo tipo de amostragem (`perf record`), e também é
específico da versão e do ambiente. Ambos são passos finais: primeiro ganhe o
que é estrutural (algoritmo, alocação, layout), depois discuta layout de código.

## Erros comuns

- **Chamar função `target_feature` sem checar a CPU.** Gera `SIGILL` em
  máquina sem o recurso. A checagem em runtime precisa estar no caminho de
  entrada, não só na documentação.
- **Esquecer o fallback ou o `#[cfg(target_arch)]`.** O crate precisa compilar
  em outras arquiteturas; a versão escalar também serve de oráculo nos testes.
- **Assumir que o loop foi vetorizado.** Sem olhar o assembly ou contadores,
  um bounds check ou dependência sutil pode ter impedido a vetorização.
- **Otimizar com `cargo run` em debug.** O perfil de debug não representa o
  binário de release; otimize e meça com `--release`.
- **Achar que PGO/BOLT substitui algoritmo melhor.** Eles ajustam o que o
  compilador faz com o código; não trocam um CRC byte a byte por SSE4.2 nem
  eliminam alocações estruturais.
- **Perfil desatualizado.** PGO/BOLT de uma versão antiga do código pode
  orientar decisões erradas; regenere o perfil a cada mudança relevante.

## Resumo

Autovectorização é o primeiro caminho; quando o algoritmo é sequencial ou o
ganho justifica, `std::arch` com `#[target_feature]` permite usar instruções
específicas. A segurança vem de detectar o recurso em runtime, isolar a chamada
em `unsafe` com `SAFETY` e manter o fallback portátil como referência. Perfil e
benchmark dizem onde atacar; cachegrind e `cargo asm` confirmam o efeito no
trabalho gerado; PGO e BOLT refinam o binário depois que a estrutura já está
boa.

<LessonComplete
    moduleId="rust-advanced-module-7"
    lessonId="4-simd-runtime"
/>
