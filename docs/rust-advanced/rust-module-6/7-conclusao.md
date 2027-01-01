---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 06

O `armazem` passou a atravessar duas fronteiras que o compilador não verifica
sozinho: memória crua e código C. Você aprendeu a delimitar o `unsafe` em
funções pequenas, provar as precondições com validação e testes e devolver
uma API segura para o resto do sistema. O snapshot agora é comprimido por uma
biblioteca C nativa e a verificação pode ler snapshot e segmentos por `mmap`
sem copiar o arquivo inteiro.

## O que você aprendeu

- **`unsafe` não desliga o borrow checker.** Ele isenta operações pontuais da
  prova automática. Validade, aliasing, inicialização e thread-safety continuam
  obrigatórias em todos os caminhos. O bloco inseguro mínimo leva comentário
  `SAFETY`; `#![deny(unsafe_op_in_unsafe_fn)]` deixa visível cada operação
  insegura dentro de `unsafe fn`.
- **UB é contrato global, não efeito local.** Um ponteiro nulo lido ou um
  `bool` com valor `2` pode fazer o compilador eliminar o código de checagem
  em volta. Validar antes, uma vez, na fronteira segura, é o padrão confiável.
- **Layout é contrato quando cruza ABI ou arquivo.** `#[repr(C)]` fixa ordem
  e alinhamento; padding existe e não deve ser lido nem serializado.
  `offset_of!`, `size_of` e `align_of` permitem testar o layout esperado, e
  `#[repr(Rust)]` nunca deve ser exposto.
- **`MaybeUninit<T>` adia a existência de um `T`.** Escreva pelos ponteiros e
  chame `assume_init` só quando todos os bytes forem válidos. `ManuallyDrop<T>`
  desliga o `Drop` automático e exige liberação explícita e única com
  `drop_in_place`.
- **`Send`/`Sync` manuais exigem argumento.** `UnsafeCell` permite mutação via
  `&self`; a segurança vem de uma máquina de estados e do par `Release`/`Acquire`
  que publica o valor antes de marcar o estado pronto. O `Drop` só libera se o
  estado ainda contiver valor.
- **FFI é contrato sem verificador.** `CString` é dona, `CStr` empresta,
  `CStr::to_str` valida UTF-8. Callbacks `extern "C"` contêm pânico com
  `catch_unwind` antes de voltar para C. `cc` compila C no `build.rs` e
  `bindgen` pode gerar declarações, mas o wrapper seguro é escrito à mão.
- **`mmap` troca cópia por imutabilidade.** O arquivo não pode ser truncado
  enquanto o mapa vive, sob pena de `SIGBUS`. O wrapper esconde `Mmap`, expõe
  só `&[u8]`, trata arquivo vazio sem chamar o kernel e valida os bytes com o
  mesmo leitor estrito do WAL.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que <code>unsafe</code> não permite criar duas referências <code>&amp;mut</code> para o mesmo dado?</summary>

Porque a regra de exclusividade continua valendo dentro de `unsafe`. O bloco
inseguro só dispensa a prova automática de precondições específicas, como
alinhamento de ponteiro ou validade de FFI. Criar aliasing `&mut` é UB mesmo
em código inseguro, e o compilador pode otimizar assumindo que isso nunca
acontece.

</details>

<details>
<summary>2. Por que não se deve enviar a struct inteira de um snapshot com <code>slice::from_raw_parts</code>?</summary>

Porque o padding entre campos e no fim da struct pode conter bytes não
inicializados. Ler esses bytes é UB, mesmo que o código ignore os valores, e o
conteúdo do padding pode mudar entre execuções. Serialize campo a campo ou
use `repr(C)` com um formato que não leia o padding.

</details>

<details>
<summary>3. Qual a diferença entre <code>MaybeUninit::assume_init</code> e <code>assume_init_read</code>?</summary>

`assume_init` consome o `MaybeUninit<T>` e devolve o `T` por movimento, sem
chamar `Drop` do `MaybeUninit` (ele não tem). `assume_init_read` lê um `T` a
partir de um empréstimo/ponteiro sem consumir o container, também movendo o
valor. Nesse segundo caso o armazenamento original não tem mais um `T` válido
e não deve ser lido nem liberado de novo; é exatamente o que a `CelulaUnica`
controla com o estado `CONSUMIDO`.

</details>

<details>
<summary>4. Por que a <code>CelulaUnica&lt;T&gt;</code> implementa <code>Sync</code> apenas com <code>T: Send</code>, e não <code>T: Sync</code>?</summary>

Porque o valor nunca é acessado por referências compartilhadas simultâneas.
Ele é escrito por uma thread e movido para outra; o acesso é exclusivo em
cada fase. O que importa é que o `T` possa ser movido entre threads, isto é,
`T: Send`. Se o tipo expusesse `&T` para várias threads, aí sim precisaria de
`T: Sync`.

</details>

<details>
<summary>5. Por que um callback <code>extern "C"</code> precisa de <code>catch_unwind</code>?</summary>

Porque o pânico Rust não pode atravessar a ABI C. Se o unwind chegar ao
limite `extern "C"`, o runtime aborta o processo (e o comportamento não é
parte do contrato da ABI). `catch_unwind` dentro do callback converte o pânico
em um código de erro ou valor de fallback que C consegue receber.

</details>

<details>
<summary>6. O que acontece se o arquivo for truncado enquanto um <code>Mmap</code> está ativo?</summary>

A leitura de uma página que ficou além do novo tamanho do arquivo gera
`SIGBUS` no Unix, normalmente encerrando o processo em vez de devolver um
erro. Por isso o contrato do `armazem` mantém o diretório imutável durante a
leitura mapeada, e o servidor valida com `mmap` antes de abrir o armazém para
escrita.

</details>

<details>
<summary>7. Qual é a vantagem de <code>verificar_com_mmap</code> em relação a <code>verificar</code>?</summary>

A verificação mapeada evita copiar snapshot e segmentos para o heap antes de
validar CRC, tamanho e LSN. O ganho é de memória e de cópia em arquivos
grandes, ao preço do contrato de não alterar o arquivo enquanto o mapa vive.
O relatório produzido tem que ser idêntico ao da leitura comum, e os testes
comparam os dois.

</details>

<ModuleCertificate
    moduleId="rust-advanced-module-6"
    moduleName="Módulo 06: unsafe, memória e FFI"
/>

## O que vem depois

O Módulo 07 trata de performance de baixo nível e data-oriented design: cache
lines, layout SoA/AoS, alocação no caminho quente, parsing zero-copy, SIMD e
medição contra baseline. O `armazem` que você endureceu com `unsafe`
encapsulado, layout controlado e leitura mapeada será o alvo das otimizações
medidas.
