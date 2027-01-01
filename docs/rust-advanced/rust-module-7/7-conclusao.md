---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 07

Você aprendeu a tratar performance como uma decisão medida: fixar um baseline
correto, entender o que a CPU e o alocador realmente fazem, trocar estrutura ou
algoritmo e provar que o resultado continua idêntico. O `armazem` ganhou o
crate `armazem-fast` com CRC32C via SSE4.2, parsing zero-copy do WAL e índice
compacto em layout SoA, todos comparados ao `armazem-wal` pelo `armazem-bench`.

## O que você aprendeu

- **Cache line é a unidade de tráfego.** A CPU traz blocos de 64 bytes (em
  geral), não campos isolados. Contiguidade e densidade de dados importam; AoS
  e SoA são escolhas guiadas pelo padrão de acesso. False sharing acontece
  quando threads diferentes escrevem em campos da mesma linha e se combate com
  alinhamento por linha, depois de medir.
- **Alocação no caminho quente é custo e dispersão.** `Cow` evita cópia quando
  o dado de entrada já serve; `SmallVec` mantém listas curtas na pilha; `Bytes`
  compartilha pedaços de um buffer; arena com offsets troca muitas alocações
  pequenas por uma grande e contígua, ao preço de índices e tempo de vida.
- **Zero-copy é sobre posse, não sobre validação.** `RegistroRef<'a>` aponta
  para o buffer original, mas os limites continuam sendo checados com
  `checked_add`, `get` e `try_into`, além de CRC e LSN. `memchr` acelera a
  busca de delimitadores sem substituir a validação.
- **SIMD explícito pede runtime e fallback.** `#[target_feature]` só é seguro
  depois de `is_x86_feature_detected!`; a chamada fica em `unsafe` com `SAFETY`
  e existe sempre uma versão escalar portátil como referência. Antes disso,
  vale conferir se o LLVM já autovectorizou o loop.
- **Medir exige protocolo.** Baseline e oráculo, carga representativa,
  aquecimento, `black_box`, várias amostras e mediana. Testes de correção
  ficam no CI; benchmark roda em release; cachegrind, `cargo asm`, PGO e BOLT
  ajudam a confirmar o gargalo e refinar o binário depois das mudanças
  estruturais.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Quando um layout SoA tende a ganhar de um AoS?</summary>

Quando o código percorre muitos itens usando apenas algumas colunas: filtrar
por um campo, somar outro, comparar chaves na busca binária. Em SoA cada
cache line traz mais valores da coluna usada e não carrega os campos
irrelevantes. Se o loop sempre usa todos os campos de cada item, AoS tende a
ser melhor pela localidade.

</details>

<details>
<summary>2. O que é false sharing e como evitá-lo?</summary>

É a disputa pela mesma cache line por threads que escrevem em variáveis
diferentes. Cada escrita invalida a cópia da outra thread e a linha precisa
migrar entre núcleos. A correção é separar as variáveis em linhas distintas,
por exemplo com `#[repr(align(64))]`, e só fazer isso depois de medir que há
contenção.

</details>

<details>
<summary>3. Por que uma arena devolve offsets em vez de referências?</summary>

Porque a arena cresce e o `Vec` pode realocar, invalidando ponteiros e
referências para o conteúdo anterior. Um par `(inicio, tamanho)` continua
válido depois do crescimento e é resolvido contra a arena no momento da
consulta. Em troca, quem guarda o offset precisa manter a arena viva e checar
limites.

</details>

<details>
<summary>4. O que um parser zero-copy ainda precisa validar?</summary>

Tudo o que o parser que copia valida: tamanhos dentro do buffer, somas sem
overflow (`checked_add`), corte na cauda, flags e campos reservados, CRC e
ordem de LSN. Zero-copy muda a posse dos bytes, não o contrato de erro. O
código não deve indexar com fatias que possam entrar em pânico com entrada
malformada.

</details>

<details>
<summary>5. Por que carregar 8 bytes com <code>u64::from_le_bytes</code> antes de <code>_mm_crc32_u64</code>?</summary>

A instrução processa os bytes na ordem em que estão no registrador. Em
x86_64, carregar um `u64` little-endian a partir do slice preserva a ordem
dos bytes do buffer. Usar `from_be_bytes` inverteria os bytes dentro do
registrador e calcularia outro CRC.

</details>

<details>
<summary>6. Qual o papel de <code>black_box</code> em um benchmark?</summary>

Impedir que o compilador otimize com base no valor: remover um cálculo cujo
resultado não é usado ou hoistar uma chamada para fora do loop. Aplicado à
entrada, evita constant folding; aplicado ao resultado, garante que o trabalho
foi realmente executado. Sem ele, o tempo medido pode não corresponder ao
código real.

</details>

<details>
<summary>7. Por que <code>assert!(tempo &lt; limite)</code> não deve ficar no CI?</summary>

Porque o tempo varia com CPU, carga da máquina, agendamento e modo de build.
Um limiar fixo gera falhas intermitentes que não indicam defeito de código.
O CI deve rodar testes de correção e equivalência com o baseline; a comparação
de desempenho fica em benchmark manual ou job dedicado em release, com
aquecimento e mediana.

</details>

<details>
<summary>8. PGO e BOLT substituem as mudanças estruturais?</summary>

Não. Eles melhoram layout de código, branches e inlining com base em perfis de
execução, mas não trocam um CRC byte a byte por SSE4.2, não removem alocações
por registro nem mudam um mapa para um índice SoA. São refinamentos finais,
específicos da versão e da carga, aplicados depois que o algoritmo e as
estruturas já estão bons.

</details>

<ModuleCertificate
    moduleId="rust-advanced-module-7"
    moduleName="Módulo 07: performance e data-oriented design"
/>

## O que vem depois

O [Módulo 08](../rust-module-8/index.md) aprofunda sistemas distribuídos I:
modelos de falha, timeout, retry idempotente, jitter, circuit breaker,
relógios monotônicos e Lamport/HLC, linearizabilidade e consistência, quórum,
leases, fencing tokens e testes determinísticos com injeção de falhas. O
`armazem` agora eficiente em um nó será o ponto de partida para coordenar
vários.
