---
sidebar_position: 4
sidebar_label: Slices
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import MemoryDiagram from '@site/src/components/MemoryDiagram';

# Slices

Uma referência aponta para um valor inteiro. Mas muitas vezes você quer apontar
para **parte** de um texto ou de uma coleção: a primeira palavra, os itens a
partir do terceiro, a linha inteira. Fazer isso com índices soltos é frágil,
porque o número não tem vínculo com o dado. Fatias (**slices**) resolvem isso.

## Objetivo

Ao final desta aula, você será capaz de:

- criar fatias de `String` com `&texto[..]` e ranges;
- explicar por que literais são `&str`;
- devolver uma fatia de dentro de uma função;
- usar `&[T]` e `&mut [T]` em parâmetros;
- trocar `&String` por `&str` e `&Vec<T>` por `&[T]` nas suas APIs.

## O problema do índice solto

Imagine uma função que devolve a posição do fim da primeira palavra:

```rust showLineNumbers
fn primeira_palavra(s: &str) -> usize {
    match s.find(' ') {
        Some(indice) => indice,
        None => s.len(),
    }
}

fn main() {
    let mut frase = String::from("Rust é seguro");
    let fim = primeira_palavra(&frase);
    frase.clear();
    println!("os primeiros {fim} bytes eram de uma frase que não existe mais");
}
```

O código compila, mas `fim` continua valendo depois do `clear()`. O número ficou
solto: não há relação entre ele e o texto. Fatias criam esse vínculo.

## Fatias de texto

Uma fatia de `String` é escrita como `&str` e criada com um range entre
colchetes:

<InteractiveCodeSnippet
    src="code/mod4/slices-ranges.rs"
    allowExecute={true}
    allowEdit={true} />

Os ranges são os mesmos que você usa em `for`:

| Forma | Significado |
| --- | --- |
| `&texto[a..b]` | do byte `a` até `b`, sem incluir `b` |
| `&texto[..b]` | do início até `b` |
| `&texto[a..]` | de `a` até o fim |
| `&texto[..]` | o texto inteiro |

Um literal como `"Rust"` já é `&str`: os bytes ficam no binário e a fatia aponta
para eles. É por isso que `&str` aparece como parâmetro de quase toda função
que só lê texto.

<MemoryDiagram
    variant="slice"
    caption="A fatia aponta para o byte 6 e guarda o tamanho 5, sem copiar os bytes."
/>

## Limites e UTF-8

O índice de uma fatia é em **bytes**, não em caracteres. `"é"` ocupa dois bytes,
então `&texto[5..7]` pode ser válido enquanto `&texto[5..6]` corta um caractere
no meio. Nesse caso, o programa entra em pânico em tempo de execução.

Para evitar o pânico, use `get`, que devolve `Option<&str>`:

```rust showLineNumbers
let texto = "Rust é seguro";

match texto.get(5..7) {
    Some(parte) => println!("ok: {parte}"),
    None => println!("corte inválido"),
}
```

`texto.chars().count()` conta caracteres; `texto.len()` conta bytes. Os dois
números são diferentes em qualquer texto com acento.

## Devolvendo uma fatia

O ganho real aparece quando a função devolve `&str` em vez de um índice:

<InteractiveCodeSnippet
    src="code/mod4/primeira-palavra.rs"
    allowExecute={true}
    allowEdit={true} />

O retorno é um empréstimo de dentro do parâmetro. O compilador passa a impedir
que o texto seja alterado enquanto a fatia estiver em uso. Na próxima aula você
vai ver a regra que faz esse vínculo funcionar sem anotação.

## Fatias de coleções

Vetores e arrays também podem ser fatiados. O tipo é `&[T]` para leitura e
`&mut [T]` para escrita:

<InteractiveCodeSnippet
    src="code/mod4/slices-vetor.rs"
    allowExecute={true}
    allowEdit={true} />

`total(&vendas)` e `total(&amostra)` mostram a vantagem de `&[T]`: a mesma função
aceita `Vec<T>` e array. Uma função escrita com `&Vec<T>` recusaria o array.

Era esse o aviso de `clippy::ptr_arg` no laboratório do Módulo 03: para ler uma
sequência, prefira `&[T]`; para ler texto, prefira `&str`. O parâmetro fica mais
geral e o chamador não precisa de conversão.

:::info[Dois empréstimos mutáveis em um vetor]
`&mut vendas[..2]` e `&mut vendas[2..]` são trechos disjuntos, mas o compilador
não prova isso sozinho. Use `vendas.split_at_mut(2)` para obter as duas metades
mutáveis de forma segura.
:::

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Cortar no meio de um caractere | pânico em runtime: `byte index ... is not a char boundary` | usar `get` ou conferir limites |
| Índice além do fim | pânico: `byte index ... is out of bounds` | validar antes ou usar `get` |
| Passar `&String` onde se espera `&str` | `expected &str, found &String` | passar `&s` ou `s.as_str()` |
| Usar `&Vec<T>` em parâmetro | aviso `clippy::ptr_arg` | trocar por `&[T]` |
| Alterar o texto com fatia ativa | `E0502: cannot borrow ... as mutable` | terminar o uso da fatia antes |

## Resumo

- Fatia é uma referência a um trecho contíguo: ponteiro mais tamanho.
- `&str` é fatia de texto; literais são `&str`.
- Ranges aceitam `a..b`, `..b`, `a..` e `..`.
- Índices são em bytes; cortar caractere ao meio causa pânico.
- Use `&str` e `&[T]` em parâmetros para aceitar mais tipos.
- `&mut [T]` permite alterar um trecho sem tomar posse do vetor.

<LessonComplete
    moduleId="rust-basic-module-4"
    lessonId="4-slices"
/>

Fatias devolvem empréstimos, e empréstimos precisam de garantia de validade.
É hora de encarar os [lifetimes e o borrow checker](./5-lifetimes-funcoes.md).
