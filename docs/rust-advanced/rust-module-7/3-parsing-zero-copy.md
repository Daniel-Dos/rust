---
sidebar_position: 3
sidebar_label: 3. Parsing zero-copy e memchr
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Parsing zero-copy e `memchr`

## Objetivo

- escrever um parser que devolve fatias (`&[u8]`) para o buffer original em
  vez de alocar `Vec` por campo;
- validar todos os limites com `get`, `checked_add` e `try_into`, sem indexar
  fora do buffer;
- usar `memchr` para localizar bytes e dividir linhas sem cópia;
- manter o mesmo contrato de erro e de truncamento do leitor de referência.

## O princípio

<LessonFigure
    name="rapido"
    alt="Um buffer grande de bytes com três recortes destacados apontando para o mesmo bloco, sem setas de copia para novos blocos."
    caption="Zero-copy não significa sem validação: significa que os dados não são copiados para um novo dono."
    size="small"
    align="right"
/>

Um parser zero-copy não cria novos `Vec<u8>` para os campos: ele devolve
fatias que apontam para dentro do buffer de entrada. O tipo do retorno carrega
o lifetime do buffer (`RegistroRef<'a>`), então o compilador garante que ninguém
use o registro depois que o buffer morrer. O ganho é duplo: menos alocações e
menos cópias; a validação continua toda acontecendo; só muda quem é dono dos
bytes.

No WAL do `armazem`, cada registro é:

```text showLineNumbers
lsn u64 | tipo u8 | flags u8 | reservado u16 | tamanho u32 | crc32c u32 | payload
payload (Put): chave_len u16 | chave | valor_len u32 | valor
payload (Delete): chave_len u16 | chave
```

O tipo do resultado deixa o empréstimo visível e liga a vida dos registros à
do buffer de entrada:

```rust showLineNumbers
struct RegistroRef<'a> {
    lsn: u32,
    chave: &'a [u8],
    valor: &'a [u8],
}

fn ler_registros(bytes: &[u8]) -> Result<Vec<RegistroRef<'_>>, &'static str> {
    // corpo no exemplo executável abaixo
    todo!()
}
```

O parser `ler_segmento_ref` percorre o buffer uma vez e guarda, para cada
registro, slices `chave` e `valor` que apontam para o payload. Nenhum byte de
chave ou valor é copiado; apenas o vetor de `RegistroRef` é alocado (e o
tamanho dele é conhecido ou cresce poucas vezes). O `'a` do retorno é o lifetime
de `bytes`: se o buffer morrer, o compilador recusa qualquer uso posterior dos
registros.

<InteractiveCodeSnippet
    src="code/mod25/parsing_zero_copy.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
registros: 3
lsn=1 chave=sku-1 valor="abc"
lsn=2 chave=sku-2 valor=""
lsn=3 chave=sku-3 valor="valor maior"
chave emprestada do buffer: true
primeiro '=' em Some(5)
```

O teste de ponteiro impresso (`chave emprestada do buffer: true`) é o que
prova o zero-copy: o endereço de `chave` cai dentro do intervalo de memória do
buffer original. Se o parser tivesse feito `.to_vec()`, o endereço estaria em
outra alocação.

## Validação sem pânico

Zero-copy não combina com `slice[i..j]` ingênuo. Um arquivo corrompido pode
declarar um tamanho que estoura o buffer ou o `usize`. O padrão é:

- use `checked_add` para somar `inicio + tamanho`;
- use `bytes.get(inicio..fim)` e trate `None` como corrupção/truncamento;
- use `try_into()` em fatias de tamanho fixo (`&cabecalho[0..8]`) depois de
  confirmar que o cabeçalho inteiro existe;
- valide o CRC e a ordem de LSN antes de devolver o registro;
- se faltar bytes no meio de um registro completo anterior, devolva
  `cauda_truncada = true` e pare; se um byte anterior foi alterado, devolva
  `Corrupcao` com offset.

O crate `armazem-wal` já faz isso alocando. O `armazem-fast` faz o mesmo
devolvendo `RegistroRef<'a>` e usa as mesmas mensagens de erro, o que permite
comparar os dois caminhos diretamente nos testes.

## `memchr`: buscar byte em blocos largos

Muitos parsers precisam achar um delimitador (`=`, `\n`, `:`, `\0`) antes de
interpretar o resto. Um loop `bytes.iter().position(|&b| b == alvo)` é correto,
mas olha um byte por vez. O crate `memchr` usa técnicas vetorizadas (e SIMD
quando disponível) para varrer vários bytes por iteração, com fallback
portátil. A API é pequena:

```rust showLineNumbers
use memchr::{memchr, memchr_iter};

let pos = memchr(b'=', linha);                 // Option<usize>
for pos in memchr_iter(b'\n', texto.as_bytes()) {
    // posição de cada quebra de linha
}
```

No `armazem-fast`, `encontrar_byte` delega para `memchr` e `dividir_linhas`
usa `memchr_iter` para devolver `Vec<&str>` com fatias do texto original,
sem alocar `String` por linha. O comportamento continua idêntico ao de um loop
simples; o ganho aparece em entradas grandes, como scripts de CLI e arquivos
de configuração.

```mermaid
flowchart LR
    accTitle: Parsing zero-copy com memchr
    accDescr: O buffer entra uma vez. memchr localiza delimitadores em blocos largos e o parser devolve slices que apontam para o buffer original. A validacao de CRC e limites acontece antes de expor os registros.
    Buf["Buffer &'a [u8]"] --> Scan["memchr / memchr_iter<br/>busca em blocos largos"]
    Buf --> Parse["ler_segmento_ref<br/>valida cabeçalho, limites, CRC, LSN"]
    Scan --> Delim["posição do delimitador"]
    Parse --> Ref["RegistroRef<'a><br/>chave & valor emprestados"]
    Delim --> Ref
```

## Quando o zero-copy não vale

Zero-copy não é obrigatório em todo lugar. Se o dado precisa ser guardado
depois que o buffer morre, uma hora alguém copia. Se o parser precisa alterar
o conteúdo (normalizar maiúsculas, substituir escapes), uma cópia é inevitável.
E se o stream chega em pedaços, não há um buffer contínuo para emprestar até
que todos os bytes do registro cheguem. A decisão fica clara quando você
define o tempo de vida do resultado:

- **consome o buffer agora e descarta:** zero-copy é ideal (validação,
  contagem, busca);
- **resultado vive além do buffer:** copie só o que precisa sobreviver;
- **resultado é grande e compartilhado:** `Bytes`/`Arc<[u8]>` evita cópias
  repetidas sem amarrar o lifetime.

No `armazem`, `verificar` só precisa contar registros e validar CRC: `ler_segmento_ref`
é suficiente. Já o replay do `armazem-persist` precisa guardar as chaves no
mapa em memória, então copia uma vez para o `BTreeMap`; o parser rápido ainda
evita as cópias intermediárias de leitura.

## Erros comuns

- **Indexar `bytes[pos..pos + n]` sem checar.** Um arquivo truncado ou
  malicioso derruba o processo com pânico. Sempre use `get`/`checked_add`, e
  devolva erro ou truncamento conforme o contrato.
- **Esquecer o lifetime no retorno.** Se a função devolve `RegistroRef<'static>`
  ou tenta guardar o slice sem `'a`, o compilador recusa (e deve recusar). O
  lifetime do registro é o do buffer, não o do parser.
- **Devolver slices de um `Vec` temporário.** Um `Vec` local morre no fim da
  função; os slices ficariam pendurados. O borrow checker impede, mas cuidado
  ao esconder a origem atrás de `unsafe` ou `mem::transmute`.
- **Achar que `memchr` valida limites.** `memchr` só encontra o byte. Validar
  que o índice está dentro do campo e que o campo tem tamanho razoável continua
  sendo responsabilidade do parser.
- **Copiar sem perceber.** `payload.to_vec()`, `String::from_utf8_lossy` e
  `format!` alocam. Em caminho quente, prefira slices e formate só na borda.
- **Contar bytes errado em UTF-8.** `&str` pode ser fatiado em índices de
  bytes, mas só em fronteiras válidas de caractere. Para binário cru use
  `&[u8]`; converta para `str` só depois de validar com `from_utf8`.

## Resumo

Parsing zero-copy devolve fatias para o buffer original, elimina alocações por
campo e deixa o lifetime do resultado explícito no tipo. A validação continua
obrigatória: `checked_add`, `get`, `try_into`, CRC e LSN. `memchr` acelera a
busca de delimitadores em blocos largos sem mudar o contrato. No laboratório,
o parser rápido do WAL mantém exatamente o comportamento do baseline alocando
e é comparado a ele nos testes.

<LessonComplete
    moduleId="rust-advanced-module-7"
    lessonId="3-parsing-zero-copy"
/>
