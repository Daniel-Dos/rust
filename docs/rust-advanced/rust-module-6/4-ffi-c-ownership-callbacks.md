---
sidebar_position: 4
sidebar_label: '4. FFI com C: ownership e callbacks'
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# FFI com C: ownership, callbacks e pânico

## Objetivo

- explicar o que é FFI, qual problema ela resolve e o que significa uma ABI;
- declarar e chamar uma função C com `unsafe extern "C"` entendendo onde está
  o contrato que o compilador não verifica;
- converter texto entre Rust e C com `CString` e `CStr`, sabendo quem é dono
  de cada buffer;
- passar um callback Rust para C sem deixar pânico atravessar a ABI;
- compilar uma biblioteca C local no `build.rs` com o crate `cc`, reconhecer
  quando gerar declarações com `bindgen` e encapsular as declarações atrás de
  uma API segura.

## O que é FFI

<LessonFigure
    name="seguranca"
    alt="Ferris em uma ponte entre dois territórios: um com ponteiros e strings C, outro com slices e Result, com uma placa de contrato no meio da ponte."
    caption="FFI é a ponte entre linguagens: os bytes atravessam, mas as garantias de cada lado ficam para trás."
    size="small"
    align="right"
/>

**FFI** (*Foreign Function Interface*, ou interface de funções estrangeiras) é
o mecanismo que permite um programa Rust chamar funções escritas em outra
linguagem (normalmente C) e também o caminho inverso: código C chamar funções
Rust. É uma ponte, não uma integração nativa: os dois lados precisam combinar
como os argumentos são passados, como os valores são representados na memória
e quem é responsável por liberar cada recurso.

Na prática, você usa FFI quando precisa:

- chamar funções do sistema operacional ou bibliotecas do sistema que já
  existem em C (por exemplo, `strlen`, `qsort`, `mmap`);
- reutilizar uma biblioteca consolidada em C/C++ (SQLite, OpenSSL, zlib,
  libpng) em vez de reescrevê-la;
- integrar um trecho de C ou C++ legado em um serviço Rust;
- migrar um sistema aos poucos: uma biblioteca nova em Rust expõe funções C
  para o código antigo continuar funcionando.

O custo é que **as garantias do Rust não atravessam a fronteira**. Do lado C
não existem lifetimes, `Result`, `Drop`, slices com tamanho nem verificações de
limite. Do lado Rust, o compilador não consegue provar que um ponteiro recebido
é válido, que o buffer tem o tamanho informado ou que a assinatura declarada
corresponde ao código compilado do outro lado. Por isso toda chamada FFI passa
por `unsafe`: o contrato existe, mas precisa ser escrito, revisado e testado por
você.

### ABI: o contrato que fica embaixo do código

**ABI** (*Application Binary Interface*) é o conjunto de regras de baixo nível
que define como uma função é chamada no binário: onde ficam os argumentos
(registradores ou pilha), quem limpa a pilha, como os valores são alinhados,
qual o tamanho de `int`/`long` e como os símbolos são nomeados no executável.

Rust não tem uma ABI estável própria entre versões do compilador, mas sabe
falar a ABI C: é para isso que serve `extern "C"`. A declaração

```rust showLineNumbers
unsafe extern "C" {
    fn abs(valor: c_int) -> c_int;
}
```

diz três coisas ao compilador:

1. **`extern`**: a função não tem corpo em Rust; o símbolo `abs` será
   procurado pelo linker em outra biblioteca (aqui, a libc do sistema).
2. **`"C"`**: use a convenção de chamada da ABI C, e não a ABI interna do
   Rust.
3. **`unsafe`**: a assinatura é uma promessa do programador. O compilador não
   lê o cabeçalho C nem confere se os tipos e a quantidade de argumentos batem.
   Desde a edition 2024 o bloco inteiro precisa ser marcado como `unsafe`.

Se o símbolo não existir no link, o erro é de linkagem. Se existir com a
assinatura errada (por exemplo, declarar `fn f(x: i64)` para uma função C que
recebe `int`), o programa pode compilar e corromper dados em silêncio. É esse
tipo de erro que `unsafe` sinaliza e que os testes precisam cobrir.

```mermaid
flowchart LR
    accTitle: O caminho de uma chamada FFI
    accDescr: O codigo Rust chama uma funcao declarada em unsafe extern C. O compilador gera uma chamada seguindo a ABI C e o linker resolve o simbolo em uma biblioteca C estatica ou dinamica. O contrato de tipos e ponteiros nao e verificado pelo compilador Rust.
    R["Código Rust<br/>unsafe { abs(-42) }"] --> D["Declaração<br/>unsafe extern &quot;C&quot;"]
    D --> L["Linker<br/>resolve o símbolo"]
    L --> C["Biblioteca C<br/>libc, .a ou .so"]
    C --> V["Valor de retorno<br/>c_int → i32"]
    V --> R
```

## Primeira chamada: inteiros e strings

O primeiro exemplo chama duas funções da libc: `abs`, que só troca inteiros, e
`strlen`, que recebe um ponteiro para uma string C terminada em NUL. As duas
usam apenas a biblioteca padrão do Rust e a libc que o sistema já liga por
padrão; não há `build.rs` nem biblioteca extra neste ponto.

<InteractiveCodeSnippet
    src="code/mod24/ffi_minimo.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
abs(-42) = 42
strlen("armazem") = 7
CString com NUL interno rejeitada: true
CStr emprestada: "armazem" (bytes=[97, 114, 109, 97, 122, 101, 109])
```

Compare a declaração com a chamada:

```rust showLineNumbers
use std::ffi::c_int;

unsafe extern "C" {
    fn abs(valor: c_int) -> c_int;
}

fn main() {
    // SAFETY: `abs` aceita qualquer `c_int` e não guarda estado.
    let absoluto = unsafe { abs(-42) };
    assert_eq!(absoluto, 42);

    // Sem o bloco `unsafe`, o compilador recusa:
    // let x = abs(-42);
}
```

Detalhes importantes:

- `c_int` (de `std::ffi`) é o `int` da ABI C; não presuma que `i32` serve em
  todo alvo. Para tipos de tamanho dependente da plataforma (`long`, `size_t`),
  use os aliases de `std::ffi` ou concentre a conversão em uma camada.
- A chamada fica em `unsafe { ... }` com um comentário `SAFETY` que justifica
  por que o contrato vale. O comentário não é burocracia: é a documentação que
  outra pessoa vai revisar.
- `unsafe extern "C"` não faz o linker verificar a assinatura; ele só liga o
  símbolo. Se a declaração estiver errada, o erro aparece como comportamento
  estranho ou corrupção.

### Texto: `CString` e `CStr`

Uma string Rust (`String`/`&str`) guarda o tamanho explicitamente, é UTF-8 e
pode ter `\0` no meio. Uma string C é uma sequência de bytes que termina em
`\0`, sem tamanho armazenado e sem garantia de codificação. São representações
diferentes; converter é obrigatório.

- **`CString`** é **dona** do buffer C. `CString::new(&str)` copia o texto para
  uma alocação própria e acrescenta o NUL; se houver NUL interno, devolve erro
  (`NulError`). Use `as_ptr()` para obter o `*const c_char` durante a chamada e
  deixe o `CString` vivo até C terminar de usar o ponteiro.
- **`CStr`** é um **empréstimo** de uma string C que já existe (por exemplo, um
  ponteiro devolvido por C). `CStr::from_ptr` é `unsafe` porque confia no
  ponteiro e no terminador; `to_str()` valida UTF-8 e pode falhar, e
  `to_bytes()` devolve os bytes crus quando a codificação não importa. `CStr`
  não libera o buffer.

O quadro de ownership na fronteira resume quem faz o quê:

| Situação | Quem é dono | O que o Rust deve fazer |
| --- | --- | --- |
| Rust passa um buffer temporário para C ler | Rust | manter o buffer vivo durante a chamada e não deixar C guardar o ponteiro |
| C devolve ponteiro para memória estática ou interna | C | emprestar com `CStr::from_ptr` no escopo em que o ponteiro é válido e não liberar o ponteiro |
| C aloca memória e espera que Rust libere | combinado | usar exatamente o libertador combinado (`free` do mesmo alocador) |
| Rust aloca e C preenche | Rust | alocar com tamanho suficiente, validar o tamanho retornado e só então interpretar o conteúdo |

```mermaid
sequenceDiagram
    accTitle: Ownership em uma chamada FFI
    accDescr: Rust cria um CString dono do buffer terminado em NUL, passa o ponteiro para C durante a chamada, C le apenas os bytes ate o NUL, Rust valida e converte a resposta e libera o CString ao sair de escopo.
    participant R as Rust
    participant B as Buffer CString
    participant C as Código C
    R->>B: CString::new("armazem")
    R->>C: strlen(b.as_ptr())
    C->>B: lê bytes até o NUL
    C-->>R: 7
    R->>R: valida resultado
    R->>B: drop(CString) no fim do escopo
```

Para dados binários (um segmento de arquivo, um payload de rede), não use
string C. O contrato comum é **ponteiro + tamanho**:

```rust showLineNumbers
unsafe extern "C" {
    fn armazem_crc32c(dados: *const u8, tamanho: usize) -> u32;
}

pub fn crc32c(dados: &[u8]) -> u32 {
    // SAFETY: `dados` aponta para `dados.len()` bytes válidos durante a
    // chamada; a função C não guarda o ponteiro nem lê além do tamanho.
    unsafe { armazem_crc32c(dados.as_ptr(), dados.len()) }
}
```

O slice Rust garante que o buffer existe e tem aquele tamanho *durante a
chamada*. Se C guardar o ponteiro para usar depois, essa garantia desaparece:
o `Vec`/`CString` local já pode ter sido liberado. Sempre documente quem é dono
e por quanto tempo o ponteiro vale; se C precisar guardar dados, aloque com um
libertador combinado ou copie para uma estrutura que C controle.

## C chamando Rust: callbacks e pânico

A FFI também funciona na direção contrária. Uma biblioteca C pode receber uma
função Rust como callback: é o que `qsort` faz: você entrega um ponteiro para
uma função comparadora e o `qsort` chama essa função para ordenar os elementos.
O tipo do parâmetro é um ponteiro de função com ABI C:

```rust showLineNumbers
type Comparador = Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>;

unsafe extern "C" {
    fn qsort(
        base: *mut c_void,
        quantidade: usize,
        tamanho: usize,
        comparar: Comparador,
    );
}
```

Uma função `extern "C" fn` não pode capturar variáveis do ambiente (não é um
closure comum). Quando C precisa de contexto, o padrão é receber um ponteiro
`*mut c_void` de dados do usuário e convertê-lo de volta dentro do callback,
com muito cuidado para que o tipo e o tempo de vida coincidam. Se você exportar
uma função Rust para C, ela também precisa seguir a ABI C: tipos com layout
definido, `extern "C"` e, na edition 2024, o atributo inseguro
`#[unsafe(no_mangle)]`.

### Pânico não pode atravessar a ABI C

Um pânico Rust usa *unwind*, um mecanismo que não existe na ABI C. Se um
callback `extern "C"` entra em pânico e o unwind tenta voltar para C, o
processo aborta (e o comportamento não é parte do contrato). A defesa é
**conter o pânico dentro do callback** com `catch_unwind` e traduzir o erro
para algo que C entenda: um código de erro, `NULL`, um campo de status.

```rust showLineNumbers
use std::ffi::c_int;
use std::panic::{AssertUnwindSafe, catch_unwind};

extern "C" fn callback_protegido(valor: c_int) -> c_int {
    match catch_unwind(AssertUnwindSafe(|| {
        if valor < 0 {
            panic!("valor negativo não é aceito");
        }
        valor * 2
    })) {
        Ok(resultado) => resultado,
        Err(_) => -1,
    }
}
```

`AssertUnwindSafe` é necessário porque o closure pode capturar referências
mutáveis e o compilador não consegue garantir que elas continuam consistentes
depois de um pânico. Use-o apenas quando o código não deixa estado observável
quebrado, ou quando o callback é uma operação isolada como esta, em que o
único efeito é devolver um erro.

## Exemplo completo: `strlen`, `abs`, `qsort` e callback

Agora que cada peça apareceu separadamente, o exemplo completo reúne as duas
direções: chama a libc, ordena um `Vec<i32>` com `qsort` e um comparador
`extern "C"`, contém um pânico no callback e empresta uma `CStr`.

<InteractiveCodeSnippet
    src="code/mod24/ffi_c.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
strlen("armazem") = 7
abs(-42) = 42
CString com NUL interno rejeitada: true
ordenado = [1, 2, 3]
callback(-1) = -1 (pânico contido no limite C)
callback(21) = 42
CStr emprestada: "armazem"
```

No `qsort`, o Rust entrega um ponteiro para o primeiro elemento de um
`Vec<i32>` mutável, a quantidade e o tamanho de cada elemento. O comparador
`extern "C" fn(*const c_void, *const c_void) -> c_int` lê os dois `i32` com
`ptr::read` porque C passa apenas ponteiros sem tipagem. O `Vec` não pode ser
realocado durante a chamada: o `qsort` mexe nos bytes no lugar. O
`catch_unwind` no comparador cobre o caso de um comparador mais elaborado que
possa entrar em pânico; aqui o comparador é simples, mas o padrão já aparece.
`callback_protegido` simula o código C chamando de volta uma função Rust: com
`-1`, o pânico é capturado e vira `-1`; com `21`, devolve `42`.

## Compilando C com `cc`

Nos exemplos acima usamos funções que já vêm na libc. Em um projeto real, você
normalmente tem um arquivo `.c` e um cabeçalho `.h` para integrar. O crate `cc`
compila o C durante o `build.rs` e liga o resultado ao crate Rust. Para o
`armazem-ffi` do laboratório, a biblioteca local tem três funções:
`armazem_crc32c`, `armazem_rle_comprimir` e `armazem_rle_descomprimir`.

```toml showLineNumbers
[build-dependencies]
cc = "1"
```

```rust showLineNumbers
fn main() {
    println!("cargo:rerun-if-changed=native/armazem_nativo.c");
    cc::Build::new()
        .file("native/armazem_nativo.c")
        .warnings(true)
        .compile("armazem_nativo");
}
```

Com isso, o `cargo` gera uma biblioteca estática e liga o crate a ela. A
declaração em Rust precisa bater exatamente com os tipos C: `size_t` com
`usize` (na plataforma alvo), `uint32_t` com `u32`, `long` com `c_long`. O
`isize` do exemplo de laboratório assume `long` de 64 bits no alvo x86-64 Linux;
o correto portável é usar o tipo da libc ou `isize` conforme a ABI documentada.
O wrapper `armazem-ffi` expõe `crc32c(&[u8]) -> u32`,
`comprimir(&[u8]) -> Result<Vec<u8>, ErroFfi>` e
`descomprimir(&[u8], usize) -> Result<Vec<u8>, ErroFfi>`, valida o limite de
16 MiB antes de alocar e confere se o tamanho devolvido por C cabe no buffer.
Nenhum `unsafe` aparece na assinatura pública: a fronteira insegura fica
concentrada nas poucas funções que chamam C.

```mermaid
flowchart TB
    accTitle: Camadas de um wrapper FFI seguro
    accDescr: A API publica Rust recebe slices e devolve Result sem unsafe. Dentro do crate, funcoes pequenas validam tamanhos, alocam buffers e chamam as funcoes C declaradas em unsafe extern C. O build.rs compila o arquivo C com cc e o linker liga os dois lados.
    API["API pública segura<br/>crc32c(&amp;[u8]) -> u32<br/>comprimir(&amp;[u8]) -> Result"] --> W["Funções internas<br/>validam tamanho e alocam buffer"]
    W --> E["unsafe extern &quot;C&quot;<br/>declarações dos símbolos"]
    E --> C["nativo.c<br/>CRC32C + RLE"]
    B["build.rs com cc"] --> C
```

### Gerando declarações com `bindgen`

Escrever `unsafe extern "C"` à mão é viável para três funções, mas um cabeçalho
C com dezenas de structs, enums e constantes passa a ser trabalhoso e fácil de
errar. O `bindgen` lê o cabeçalho `.h` em tempo de build e gera as declarações
Rust correspondentes. Ele gera só o *binding* (tipos, constantes e funções
`unsafe extern "C"`); o wrapper seguro, a validação de tamanhos e o contrato de
ownership continuam sendo escritos à mão.

O fluxo típico tem quatro passos:

1. adicione `bindgen` em `[build-dependencies]` (`cargo add --build bindgen`);
2. no `build.rs`, chame `bindgen::Builder::default().header("native/armazem_nativo.h")`, gere o código e escreva em `OUT_DIR`;
3. inclua o arquivo gerado num módulo privado com `include!(concat!(env!("OUT_DIR"), "/bindings.rs"))`;
4. revise os tipos gerados (`c_long`/`isize`, enums, alinhamento) e mantenha o wrapper seguro por cima.

O `bindgen` não substitui a revisão da ABI: ele traduz o cabeçalho que você
apontou, e se o cabeçalho ou os tipos de plataforma estiverem errados, o binding
gerado também estará. Para o laboratório deste módulo, as três funções são
pequenas e as declarações manuais deixam o contrato visível; em um projeto com
um cabeçalho grande, gerar e revisar o binding é o caminho prático.

## Checklist de revisão de uma chamada FFI

Antes de aprovar uma função que atravessa a fronteira, responda:

- a assinatura Rust corresponde exatamente ao cabeçalho C, incluindo tipos de
  tamanho variável e `const`?
- quem aloca cada buffer e quem libera? O libertador bate com o alocador?
- todos os ponteiros permanecem válidos e alinhados durante a chamada? C pode
  guardar algum deles depois?
- os tamanhos passados e devolvidos foram validados antes de criar slices?
- strings C foram tratadas como bytes até o NUL, sem assumir UTF-8?
- callbacks `extern "C"` contêm pânicos com `catch_unwind` e devolvem código
  de erro?
- existe um fallback ou teste que compara o resultado com uma implementação
  conhecida?

## Erros comuns

- **Passar `&str` direto para C como `char*`.** `&str` não tem terminador NUL
  e não garante o layout de string C. Use `CString` (dono) ou uma
  fatia/`CStr` quando o contrato pedir ponteiro + tamanho.
- **Devolver para C um ponteiro para dado temporário.** Se C guarda o
  ponteiro depois de a função retornar, o `Vec`/`CString` local já foi
  liberado. Documente quem é dono e até quando o ponteiro vale; quando C
  precisa guardar, aloque e combine o libertador.
- **Assumir que string C é UTF-8.** `CStr::to_str()` pode falhar. Trate o
  erro ou use `to_bytes()` se o campo for bytes arbitrários.
- **Deixar pânico atravessar `extern "C"`.** Envolva o corpo em
  `catch_unwind` e devolva um status. Teste o caminho de pânico como no
  exemplo, silenciando o hook apenas durante o teste.
- **Copiar uma declaração C "de memória" com tipos errados.** Um `long` em
  LP64 tem 8 bytes; em Windows LLP64 tem 4. Use os tipos de
  `std::ffi::{c_long, c_ulong, ...}` ou deixe o `bindgen` gerar a partir do
  cabeçalho e revise o resultado.
- **Achar que `unsafe extern "C"` valida a ABI.** O bloco só declara; o
  compilador não confere o símbolo, o número de argumentos nem o layout na
  outra ponta. Um símbolo ausente falha na linkagem; um tipo errado produz
  lixo em silêncio.

## Resumo

FFI é a ponte binária entre Rust e outra linguagem: os dois lados combinam uma
ABI (`extern "C"`), e o compilador Rust só verifica o lado Rust. Toda chamada
FFI é um contrato sem verificador: ponteiros válidos pelo tempo da chamada,
tamanhos corretos, ownership combinado e nenhum pânico atravessando a ABI.
`CString` e `CStr` resolvem texto, ponteiro + tamanho resolvem dados binários,
`catch_unwind` contém pânicos em callbacks e o crate `cc` compila C no
`build.rs`. O `armazem-ffi` do laboratório transforma três funções C nessa
mesma receita: validação de tamanho antes de alocar, buffers Rust donos da
memória, `Result` na API e testes que comparam o CRC da biblioteca C com o CRC
em Rust do `armazem-wal`.

<LessonComplete
    moduleId="rust-advanced-module-6"
    lessonId="4-ffi-c-ownership-callbacks"
/>
