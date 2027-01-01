---
sidebar_position: 2
sidebar_label: 2. MaybeUninit, layout e ManuallyDrop
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# `MaybeUninit`, layout e `ManuallyDrop`

## Objetivo

- fixar o layout de uma struct com `#[repr(C)]` e explicar por que
  `#[repr(Rust)]` permite reordenação;
- calcular offsets, alinhamento, padding interno e padding final com
  `offset_of!` e `size_of`/`align_of`;
- inicializar um array ou campo em `MaybeUninit` sem criar valor intermediário
  inválido e só então chamar `assume_init`;
- evitar `Drop` duplicado com `ManuallyDrop`, chamando `drop_in_place`
  exatamente uma vez.

## Por que layout importa

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro-negro com blocos numerados representando campos de uma struct, espaços de padding e o alinhamento de cada tipo."
    caption="Layout é contrato quando a struct cruza uma ABI C, é mapeada de um arquivo ou tem um campo inicializado manualmente."
    size="small"
    align="right"
/>

O compilador Rust é livre para reordenar os campos de uma struct comum
(`#[repr(Rust)]`) para reduzir padding. Isso é ótimo para memória, mas torna o
layout inútil como formato externo: a ordem pode mudar entre versões do
compilador e entre alvos. `#[repr(C)]` fixa a ordem de declaração e as regras
de alinhamento do C, o que é obrigatório para:

- passar a struct por valor ou ponteiro para código C (`extern "C"`);
- interpretar bytes de um arquivo ou de uma rede mapeados diretamente;
- usar `offset_of!` como deslocamento estável de um campo.

Mesmo com `#[repr(C)]`, o compilador insere **padding** (bytes vazios) para
que cada campo comece em um endereço múltiplo do seu alinhamento e para que o
tamanho total seja múltiplo do alinhamento da struct. Uma `struct` com `u8`
seguido de `u64` tem 7 bytes de padding entre os dois e mais 4 no fim se o
último campo for `u32`. Esses bytes podem conter lixo e não devem ser lidos
nem enviados: por isso serialização de struct não se faz com
`slice::from_raw_parts` da struct inteira.

```mermaid
flowchart LR
    accTitle: Layout de Cabecalho com repr C
    accDescr: A struct Cabecalho ocupa 24 bytes com alinhamento 8. magia ocupa 2 bytes, tipo 1, flags 1, depois 4 bytes de padding, lsn ocupa 8 bytes no offset 8, tamanho ocupa 4 bytes no offset 16 e sobram 4 bytes de padding final.
    M["magia<br/>u16 · 0..2"] --> T["tipo<br/>u8 · 2"]
    T --> F["flags<br/>u8 · 3"]
    F --> P1["padding<br/>4..8"]
    P1 --> L["lsn<br/>u64 · 8..16"]
    L --> TAM["tamanho<br/>u32 · 16..20"]
    TAM --> P2["padding final<br/>20..24"]
```

## `MaybeUninit<T>`

Rust exige que todo valor de tipo `T` seja válido no momento em que existe.
Isso atrapalha dois cenários legítimos: preencher um buffer escrevendo campo
a campo (ou elemento a elemento) e receber dados de C em um ponteiro de
saída. `MaybeUninit<T>` representa "há espaço e alinhamento para um `T`, mas
talvez não exista um `T` válido ali". Ele não chama `Drop` do conteúdo e não
pode ser lido como `T` sem `assume_init`, que é `unsafe` justamente porque
promete que **todos** os bytes estão inicializados e formam um valor válido.

O exemplo monta um `[u32; 4]` escrevendo cada posição pelo ponteiro do
`MaybeUninit`, sem criar primeiro um array zero-initialized nem usar
`unsafe { MaybeUninit::zeroed().assume_init() }`, que seria inválido para
tipos como referências ou `NonNull`. Só depois de preencher os quatro
elementos chama `assume_init`:

```rust showLineNumbers
let mut saida: MaybeUninit<[u32; 4]> = MaybeUninit::uninit();
let inicio = saida.as_mut_ptr().cast::<u32>();
for (indice, valor) in [10u32, 20, 30, 40].into_iter().enumerate() {
    // SAFETY: há espaço para 4 u32 e `indice` fica em 0..4.
    unsafe { inicio.add(indice).write(valor); }
}
// SAFETY: as quatro posições foram inicializadas no laço acima.
let array = unsafe { saida.assume_init() };
```

`MaybeUninit::uninit()` só reserva o espaço; `as_mut_ptr` não cria uma
referência a um `u32` que ainda não existe; `ptr::write` grava cada elemento
sem tentar fazer `Drop` do conteúdo antigo; e `assume_init` só é chamado depois
que todas as posições estão válidas. Se um `panic` interrompesse o laço no
meio, não haveria um `[u32; 4]` válido para vazar.

## `ManuallyDrop<T>`

`ManuallyDrop<T>` envolve um valor e impede que o `Drop` dele rode
automaticamente. Serve para casos em que o destruidor precisa ser controlado
por outra estrutura: união, tipo que reutiliza o mesmo storage para valores
diferentes, ou `Vec` manual de `MaybeUninit`. O valor continua vivo; quem
decide liberar chama `ManuallyDrop::drop(&mut item)` (ou
`ptr::drop_in_place`), uma única vez:

```rust showLineNumbers
let mut item = ManuallyDrop::new(Rastreador("manual"));
// SAFETY: `item` é válido e ainda não foi liberado; não o usamos depois.
unsafe { ManuallyDrop::drop(&mut item); }
```

Liberar de novo, mover o valor depois de liberar ou deixar de liberar são
erros de contrato. Note que `ManuallyDrop<T>` não desativa o `Drop` dos campos
internos por mágica: ele apenas impede o `Drop` automático do valor que
envolve; cabe ao código chamar `drop_in_place` exatamente uma vez quando
aquele valor deixa de ser usado.

## Exemplo executável

<InteractiveCodeSnippet
    src="code/mod24/layout_maybeuninit.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
Cabecalho: size=24 align=8
offsets: magia=0 tipo=2 flags=3 lsn=8 tamanho=16
bytes úteis=16 padding=8
Reordenado: size=16 align=8
array via MaybeUninit: [10, 20, 30, 40]
antes do drop_in_place: drops=0
drop de manual
depois do drop_in_place: drops=1
drops totais: 1
```

O que observar:

- **`Cabecalho` tem 16 bytes úteis e 8 de padding.** `magia`, `tipo` e
  `flags` cabem nos 4 primeiros bytes; `lsn` exige alinhamento 8 e começa no
  offset 8 (4 bytes de buraco); `tamanho` ocupa 16..20 e o alinhamento da
  struct completa o tamanho para 24.
- **`Reordenado` sem `repr(C)`** não garante ordem nem layout entre compiladores
  ou alvos. O exemplo mostra apenas o que este compilador gerou; não use esse
  número como contrato. Para protocolo, declare `repr(C)` ou serialize campo
  a campo.
- **`montar_array`** usa `saida.as_mut_ptr().cast::<u32>()` e escreve cada
  índice com `ptr::write` dentro do laço. O comentário `SAFETY` cobre duas
  coisas: o ponteiro tem espaço para 4 `u32` e o índice nunca passa de 3.
- **`liberar_uma_vez`** zera o contador, cria `ManuallyDrop`, chama
  `drop_in_place` e confere que o `Drop` do valor rodou exatamente uma vez
  (`drops=0` antes, `drops=1` depois).

## Erros comuns

- **Assumir que `repr(Rust)` é estável.** Layout de struct comum pode mudar
  com otimização, versão do compilador ou ordem de generics. Nunca grave nem
  envie a struct crua como bytes sem `repr(C)` e sem excluir padding.
- **Serializar a struct inteira com `from_raw_parts`.** O padding não tem
  valor definido e o ato de ler bytes não inicializados é UB, mesmo que você
  ignore os bytes lidos. Escreva campo a campo no buffer.
- **Criar `&T` antes de inicializar.** Obter referência para `MaybeUninit`
  antes de `assume_init` e usá-la como `T` é UB. Use `as_mut_ptr` e só crie a
  referência depois da inicialização completa.
- **Chamar `assume_init` cedo demais.** Se um campo ou elemento ficou sem
  escrita, o `T` resultante contém bytes inválidos. Em laços, garanta que
  todos os índices foram preenchidos ou trate o estado parcial com um flag.
- **Esquecer `ManuallyDrop::drop` ou chamá-lo duas vezes.** No primeiro caso
  há vazamento; no segundo, uso após liberação. Encapsule o tipo e documente
  quando o valor é consumido.

## Resumo

`#[repr(C)]` fixa ordem e layout compatíveis com C; padding é real e precisa
ser tratado. `offset_of!`, `size_of` e `align_of` transformam essas regras em
números verificáveis em teste. `MaybeUninit<T>` permite espaço para um `T`
sem afirmar que ele já existe, e `assume_init` é a linha onde o programador
assume a responsabilidade pela inicialização completa. `ManuallyDrop<T>`
desliga o `Drop` automático e deixa a liberação explícita e única. No
`armazem`, essas peças aparecem nos cabeçalhos de WAL e no cache de valores
que a Aula 3 constrói.

<LessonComplete
    moduleId="rust-advanced-module-6"
    lessonId="2-maybeuninit-layout"
/>
