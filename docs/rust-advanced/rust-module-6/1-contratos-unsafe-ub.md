---
sidebar_position: 1
sidebar_label: 1. Contratos de unsafe e UB
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Contratos de `unsafe` e UB

## Objetivo

- diferenciar comportamento indefinido de bug comum e listar as invariantes
  que o compilador assume;
- entender que `unsafe` desliga verificações pontuais, não a checagem de
  empréstimo inteira;
- escrever `unsafe fn` com contrato explícito e `unsafe` blocks com
  comentário `SAFETY`;
- encapsular a operação insegura em uma função segura que valida a entrada
  uma vez e testa o resultado contra a versão segura.

## O que `unsafe` muda e o que não muda

<LessonFigure
    name="seguranca"
    alt="Ferris ao lado de uma placa com três colunas: validade, aliasing e inicialização, protegida por uma cerca que representa o wrapper seguro."
    caption="O bloco unsafe é um contrato local: quem o escreve garante as invariantes que o compilador não consegue provar."
    size="small"
    align="right"
/>

Rust verifica ownership, lifetimes e exclusividade de `&mut` em todo o
programa, com ou sem `unsafe`. O que as operações inseguras dispensam é a
prova automática de uma precondição específica: desreferenciar ponteiro cru,
ler memória sem alinhamento, interpretar bytes como `str`, chamar função
externa, implementar `Send`/`Sync` manualmente. Em troca, o programador
assume a obrigação de garantir que essa precondição vale em todos os caminhos.

O [Rust Reference](https://doc.rust-lang.org/reference/behavior-considered-undefined.html)
lista o que é **comportamento indefinido** (UB), entre outros:

- ler valor não inicializado ou inválido para o tipo (`bool` fora de `0`/`1`,
  `char` fora de escalar Unicode, referência nula ou desalinhada);
- acessar memória fora de um objeto vivo, inclusive após o `drop`;
- criar duas referências `&mut` que se sobrepõem, ou ler por `&` enquanto um
  `&mut` está ativo;
- violar `Send`/`Sync` de um tipo ao movê-lo ou compartilhá-lo entre threads;
- atravessar a ABI C com um pânico, ou chamar função C com ponteiro ou
  tamanho que ela não aceita.

UB não é "resultado imprevisível só naquela linha". O compilador pode assumir
que o código não executa UB em nenhum caminho e otimizar em volta. Um
ponteiro nulo lido depois de `if ptr.is_null()` pode ser eliminado por causa
dessa suposição. Por isso o código inseguro precisa ser pequeno, revisável e
coberto por testes, o que o Rustonomicon chama de `unsafe` *sound*: qualquer
código seguro que use o wrapper não consegue disparar UB.

```mermaid
flowchart LR
    accTitle: Fronteira entre codigo seguro e operacao insegura
    accDescr: A funcao publica segura recebe um slice, valida tamanho e alinhamento, chama um bloco unsafe pequeno com comentario SAFETY e devolve um valor comum. Quem chama de fora nunca escreve unsafe e nao consegue violar a precondicao.
    Pub["fn publica segura<br/>recebe &[u8]"] --> Val["Valida<br/>tamanho / indices / UTF-8"]
    Val -->|"precondicao ok"| Unsafe["bloco unsafe<br/>SAFETY: contrato documentado"]
    Val -->|"precondicao falha"| Erro["None / Err<br/>sem tocar em unsafe"]
    Unsafe --> Out["Resultado seguro<br/>u32 / &str / Vec"]
```

## `unsafe fn`, `unsafe` block e `SAFETY`

Há três marcas diferentes e é comum confundi-las:

- **`unsafe fn`** diz que *chamar* a função exige que o chamador cumpra um
  contrato, documentado na seção `# Safety` do comentário de documentação.
- **`unsafe { ... }`** é o bloco onde o programador afirma que o contrato
  está satisfeito. Deve vir acompanhado de um comentário `// SAFETY: ...`
  explicando **por que** está satisfeito naquele contexto.
- **`#[unsafe(no_mangle)]`** e outros atributos de FFI viraram atributos
  inseguros na edition 2024; a sintaxe correta é `#[unsafe(no_mangle)]`,
  conforme o [Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-attributes.html).

Na edition 2024, o lint `unsafe_op_in_unsafe_fn` passa a **avisar por padrão**
quando uma operação insegura aparece dentro de `unsafe fn` sem um bloco
`unsafe` explícito. O bloco implícito continua existindo para compatibilidade,
mas o aviso existe para que o contrato de cada linha fique visível. Os snippets
deste módulo usam `#![deny(unsafe_op_in_unsafe_fn)]`, que transforma o aviso em
erro e obriga a escrever `unsafe { ... }` com um `SAFETY` local:

```rust showLineNumbers
/// # Safety
///
/// `ptr` precisa ser válido para leitura de exatamente 4 bytes durante a
/// chamada. O endereço não precisa estar alinhado a 4.
unsafe fn ler_quatro_bytes(ptr: *const u8) -> u32 {
    // SAFETY: garantido pelo contrato da função; `read_unaligned` não exige
    // alinhamento e não cria referência.
    let nativo = unsafe { ptr.cast::<u32>().read_unaligned() };
    u32::from_le(nativo)
}

pub fn ler_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let fim = offset.checked_add(4)?;
    let fatia = bytes.get(offset..fim)?;
    // SAFETY: `fatia` tem exatamente 4 bytes vivos durante a chamada.
    Some(unsafe { ler_quatro_bytes(fatia.as_ptr()) })
}
```

A função pública `ler_u32` é segura e concentra a validação; `ler_quatro_bytes`
documenta a precondição que o chamador precisa cumprir e deixa o bloco inseguro
mínimo visível. É esse desenho de duas camadas que o exemplo executável
completa a seguir.

## Exemplo executável

O exemplo lê um `u32` little-endian de posições arbitrárias de um vetor de
bytes, inclusive desalinhadas. A função pública valida o tamanho antes de
chamar a função insegura; a versão segura equivalente serve de oráculo nos
testes.

<InteractiveCodeSnippet
    src="code/mod24/unsafe_contratos.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
offset 0: cru=Some(573785258) seguro=Some(573785258)
offset 1: cru=Some(287454020) seguro=Some(287454020)
offset 2: cru=Some(3138462259) seguro=Some(3138462259)
offset 3 (só 3 bytes restantes): None
utf8 válido: Ok("armazem")
utf8 inválido: true
```

Três detalhes do código:

- `ler_u32_nao_alinhado` usa `checked_add` e `bytes.get(..)`; se faltar byte,
  devolve `None` sem chamar nada inseguro. Só depois do corte garantido ela
  chama `ler_quatro_bytes`, cuja seção `# Safety` exige "exatamente 4 bytes
  válidos, alinhamento livre".
- `read_unaligned` é a operação correta para bytes que podem estar em
  qualquer endereço. Transformar `fatia.as_ptr()` em `&u32` com `cast` e
  desreferenciar exigiria alinhamento e seria UB nos offsets 1 e 2, além de
  violar a regra de criar referência a partir de ponteiro possivelmente
  desalinhado.
- `texto_utf8` valida com `std::str::from_utf8` e depois chama
  `from_utf8_unchecked`. Em produção, `from_utf8` já devolve o `&str`; o
  padrão "valide uma vez, use `unsafe` depois" aparece quando a validação
  precisa ser reaproveitada por outro motivo.

## Erros comuns

- **Achar que `unsafe` desliga o borrow checker.** `&mut` exclusivo,
  lifetimes e movimentos continuam verificados. O bloco só libera as
  operações pontuais; as regras de aliasing valem inclusive dentro dele.
- **Usar `unsafe` onde a biblioteca padrão tem versão segura.**
  `u32::from_le_bytes`, `bytes.get(..)` e `from_utf8` resolvem a maioria dos
  casos. O `unsafe` aparece quando o custo medido ou a fronteira externa o
  exigem, não como atalho.
- **Escrever `unsafe { ... }` sem `SAFETY`.** O comentário não é burocracia:
  é a única documentação de por que a precondição vale. Na revisão, um bloco
  sem justificativa é tratado como suspeito.
- **Confundir contrato de `unsafe fn` com validação de entrada.** Uma função
  `unsafe fn` transfere a obrigação ao chamador; a API pública deve oferecer
  uma versão segura que valide e chame a insegura, em vez de obrigar todos os
  clientes a escrever `unsafe`.
- **Colocar pânico em código `extern "C"`.** Um pânico que tenta desenrolar
  pela ABI C é UB (ou aborta, dependendo do panic strategy). A Aula 4 mostra
  como conter com `catch_unwind` antes do retorno.

## Resumo

`unsafe` não desliga o modelo de ownership: ele apenas isenta operações
específicas da prova automática de precondições. Validade, aliasing,
inicialização e thread-safety continuam obrigatórias. O padrão é sempre o
mesmo: função pública segura, validações no topo, bloco inseguro mínimo com
comentário `SAFETY` e `#![deny(unsafe_op_in_unsafe_fn)]` para não esconder
operações inseguras dentro de `unsafe fn`. A função `ler_u32_nao_alinhado`
mostra o contrato em três linhas e será reutilizada nos leitores de binário
do `armazem`.

<LessonComplete
    moduleId="rust-advanced-module-6"
    lessonId="1-contratos-unsafe-ub"
/>
