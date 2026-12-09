---
sidebar_position: 1
sidebar_label: Modelo de memória
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';
import MemoryDiagram from '@site/src/components/MemoryDiagram';

# Modelo de memória

Todo valor precisa morar em algum lugar. Em Java ou Go, quem decide isso é o
runtime, e o coletor de lixo limpa o que ninguém usa. Em Rust, o programador
controla onde cada dado vive, e o compilador garante que ninguém use memória
liberta. Para entender as regras de ownership, comece pelo mapa: **stack** e
**heap**.

## Objetivo

Ao final desta aula, você será capaz de:

- explicar o que vai para a stack e o que vai para o heap;
- descrever a representação de uma `String` (ponteiro, tamanho e capacidade);
- diferenciar `len` de `capacity`;
- explicar por que Rust não precisa de coletor de lixo nem de `free` manual.

## Stack e heap

São duas regiões de memória com comportamentos diferentes:

| | Stack | Heap |
| --- | --- | --- |
| Organização | LIFO, como uma pilha de pratos | alocador escolhe um espaço livre |
| Tamanho | conhecido em tempo de compilação | conhecido só em execução |
| Velocidade | rápida, sem busca | mais lenta, exige alocar e seguir ponteiro |
| Liberação | automática ao sair do escopo | depende do dono do valor |

Tipos de tamanho fixo (`i32`, `f64`, `bool`, `char`, arrays e tuplas de tipos
fixos) cabem inteiros na stack. Dados que podem crescer, como o texto de uma
`String` ou os itens de um `Vec<T>`, precisam do heap.

Em Java, quase todo objeto vive no heap e o GC decide quando liberar. Em Go, o
escape analysis decide, mas o GC também entra em cena. Em Rust, o valor carrega
a responsabilidade: **um dono** libera a memória no fim do escopo.

## Como uma `String` é representada

`String` não guarda os caracteres dentro de si. Na stack ficam três campos:
ponteiro para os bytes, tamanho usado e capacidade reservada. Os bytes ficam no
heap:

<InteractiveCodeSnippet
    src="code/mod4/memoria-valores.rs"
    allowExecute={true}
    allowEdit={true} />

A saída mostra `String ocupa 24 bytes na stack`: três palavras de 8 bytes em uma
máquina 64 bits, uma para cada campo. O texto `hello` ocupa outros 5 bytes no
heap. O ponteiro impresso com `{:p}` é o endereço do primeiro byte desse texto.

<MemoryDiagram
    variant="stack-heap"
    caption="A String guarda ponteiro, tamanho e capacidade na stack; os bytes ficam no heap."
/>

Essa separação explica várias mensagens do compilador: mover uma `String` copia
apenas os três campos, nunca os bytes. Copiar o texto inteiro é uma decisão
explícita, feita com `clone` na próxima aula.

## Tamanho e capacidade

`len()` é quantos bytes estão em uso. `capacity()` é quanto espaço foi reservado
no heap. Quando o texto cresce além da capacidade, o `String` aloca um bloco
maior e copia os bytes:

<InteractiveCodeSnippet
    src="code/mod4/string-capacidade.rs"
    allowExecute={true}
    allowEdit={true} />

No exemplo, a capacidade começa em 4, acompanha o tamanho em `"rust"` e cresce
quando o texto passa de 4 bytes. Os valores exatos dependem da implementação:
não conte com eles. O que importa é a ideia: **capacidade maior ou igual ao
tamanho**, e realocação quando o tamanho ultrapassa a capacidade.

Se você já sabe o tamanho final, `String::with_capacity(n)` evita realocações.
`Vec::with_capacity(n)` faz o mesmo para vetores.

## Por que isso importa

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Com um dono único, o compilador sabe exatamente quando chamar `drop`, a função
que devolve a memória ao alocador. Não há GC varrendo o heap, nem `free` manual
esquecido no meio do código.

O preço é que você não pode ter dois donos do mesmo valor. É essa restrição que
a próxima aula formaliza com as regras de ownership e com o `move`.

</div>
<div className="col col--5">

<LessonFigure
    name="owner"
    alt="Ferris segurando uma chave ao lado de uma caixa etiquetada, representando o dono único de um valor."
    caption="Um dono por valor: a chave passa adiante em um move."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Achar que a `String` guarda o texto | nenhum erro, mas o modelo mental fica errado | lembrar dos três campos na stack |
| Confundir `len` com `capacity` | nenhum erro, mas o código realoca à toa | reservar com `with_capacity` |
| Guardar `as_ptr()` para usar depois | ponteiro pode ficar inválido após realocar | não guarde ponteiros crus |
| Supor que todo valor vive no heap | nenhum erro, mas leva a `clone` desnecessário | tipos fixos são copiados |

## Resumo

- A stack guarda valores de tamanho fixo e é liberada ao sair do escopo.
- O heap guarda dados que crescem e é acessado por ponteiro.
- `String` tem ponteiro, tamanho e capacidade na stack; os bytes ficam no heap.
- `len` é o uso atual; `capacity` é o espaço reservado.
- Um dono único permite liberar a memória sem GC e sem `free` manual.

<LessonComplete
    moduleId="rust-basic-module-4"
    lessonId="1-modelo-memoria"
/>

Agora que você sabe onde os dados vivem, veja as regras que decidem quem é o
[dono de cada valor](./2-ownership-move.md).
