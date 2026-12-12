---
sidebar_position: 1
sidebar_label: Threads, JoinHandle e escopo
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Threads, `JoinHandle` e `thread::scope`

## Objetivo

Ao final desta aula, você será capaz de:

- criar uma thread com `thread::spawn` e pegar o resultado com `join()`;
- explicar o que acontece quando a thread entra em panic;
- emprestar dados locais para threads com `thread::scope`, sem `move` nem
  `clone` desnecessários;
- ler um E0373 e decidir entre `move` e `thread::scope`.

## O problema: trabalho de CPU sequencial

Importar o catálogo é validar linha a linha: SKU vazio, quantidade zero,
preço zerado. Isso é CPU-bound e paraleliza bem, cada linha é independente.
Duas coisas precisam funcionar antes de qualquer sincronização:

1. **esperar** a thread terminar e pegar o resultado dela (sem isso, o
   programa pode acabar antes);
2. **acessar os dados locais** que estão na thread principal.

## `spawn` + `join`: a thread devolve um `Result`

`std::thread::spawn` cria uma thread 1:1 do sistema operacional e devolve um
`JoinHandle<T>`. O `join()` bloqueia quem chama até a thread terminar, e
devolve `Result<T, Box<dyn Any + Send>>`: `Ok(valor)` se ela concluiu, `Err`
contendo o payload do panic se ela caiu. Em Java, `Thread.join()` não devolve
valor nenhum; em Go, goroutine nem tem handle. Aqui, o retorno da thread é um
valor como outro qualquer.

```rust showLineNumbers
use std::thread;

fn main() {
    let handle = thread::spawn(|| 21 * 2);

    // join() espera a thread; unwrap() aqui significa "esta thread não
    // deveria cair, se cair, propago o panic para a main".
    let resposta = handle.join().unwrap();
    println!("resposta: {resposta}"); // resposta: 42
}
```

E se a thread cair no meio? O panic **não** derruba o programa sozinho: ele
viaja dentro do `Err` do `join`. A linha do panic continua indo para o
`stderr` (é o panic hook padrão), mas quem chamou decide o que fazer:

```rust showLineNumbers
use std::thread;

fn main() {
    let handle = thread::spawn(|| panic!("falhou na thread"));

    match handle.join() {
        Ok(()) => println!("ok"),
        Err(_) => println!("join devolveu Err: a thread caiu"),
    }
}
```

```text
join devolveu Err: a thread caiu
```

Tratar o `Err` (logar, tentar de novo, responder erro) em vez de `unwrap()` é
a diferença entre um worker pool resiliente e um que desaba em cascata,
voltamos a isso no laboratório.

:::warning[Handle descartado = thread solta]
Se você descartar o `JoinHandle` sem chamar `join()`, a thread continua
rodando solta (detached), e, quando a `main` termina, o processo encerra as
threads sem cerimônia, terminadas ou não. Resultado perdido e trabalho pela
metade são os sintomas clássicos.
:::

## O erro que todo mundo encontra primeiro: E0373

Tentar usar um `Vec` local dentro de `spawn` sem `move` não compila:

```rust showLineNumbers
use std::thread;

fn main() {
    let precos = vec![10, 25, 7, 40];
    // ERRO de propósito: não adicione `move` ainda.
    let handle = thread::spawn(|| precos.iter().sum::<i32>());
    println!("{}", handle.join().unwrap());
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `precos`, which is owned by the current function
  |
6 |     let handle = thread::spawn(|| precos.iter().sum::<i32>());
  |                                ^^ ------ `precos` is borrowed here
  |                                |
  |                                may outlive borrowed value `precos`
  |
note: function requires argument type to outlive `'static`
help: to force the closure to take ownership of `precos` (and any other referenced variables), use the `move` keyword
```

Leia assim: `spawn` exige closure `Send + 'static`, porque a thread pode
rodar depois que esta função retornar, um empréstimo local poderia apontar
para memória já liberada. As saídas são duas, e escolher entre elas é o
conteúdo desta aula:

- **`move`**: a closure leva a posse do dado. Bom quando a thread precisa do
  valor depois do escopo atual (e você não usa mais o original).
- **`thread::scope`**: o escopo garante que toda thread termina (com join
  automático) **antes** de retornar, então emprestar dados locais é seguro.
  Bom quando o dado continua sendo seu.

O defeito vizinho também aparece como recusa de lifetime: um empréstimo que
sobrevive ao dono vira **E0597** (`value does not live long enough`), e
devolver um handle de thread com escopo para fora do bloco dá o erro gêmeo
sem código (`lifetime may not live long enough`). A cura é a mesma: tudo o
que nasce dentro do `thread::scope` é resolvido dentro dele.

## Exemplo: escopo para emprestar, `spawn` para mover

<InteractiveCodeSnippet
    src="code/mod11/threads-scope.rs"
    allowExecute={true}
    allowEdit={true} />

```text
escopo: 35 + 47 = 82
spawn + join (move): 82
```

Repare nas duas metades:

- No `thread::scope`, as duas threads **emprestam** fatias de `precos` ao
  mesmo tempo (vários `&` compartilhados, como nas regras de borrowing do
  básico) e o escopo faz join das duas antes de devolver. Se uma delas
  entrar em panic e você não tiver chamado `join`, o próprio `scope` entra
  em panic ao final, a falha nunca passa despercebida.
- No `thread::spawn` com `move`, a closure leva `precos` embora; depois do
  `join`, o vetor foi consumido pela thread. No `scope`, nenhuma das duas
  closures é dona do vetor: as duas apenas o emprestam para leitura e cada
  uma lê uma fatia diferente.

:::info[Edition 2024 e captura de closures]
A captura disjunta (closure que captura só o campo usado, não a variável
inteira) vale desde a edition 2021 e continua na 2024. Na prática, com
`thread::scope` isso significa que duas threads podem ler campos diferentes
da mesma struct ao mesmo tempo. Detalhes no Edition Guide, capítulo de
disjoint capture in closures.
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| E0373 em `spawn` | closure empresta dado local, mas precisa ser `'static` | `move` (posse) ou `thread::scope` (empréstimo) |
| E0597 | empréstimo quer sobreviver ao dono (handle de `scope` devolvido para fora dá o erro gêmeo de lifetime) | resolva tudo dentro do bloco/`scope` |
| `main` termina antes | handle descartado sem `join` | guarde o handle e faça `join` |
| panic da thread "sumiu" | `join` devolveu `Err` e ninguém olhou | trate o `Err` do `join` |
| `move` e depois usar o original | E0382 (valor movido) | empreste com `scope` ou mova de propósito |

</div>
<div className="col col--5">

<LessonFigure
    name="owner"
    alt="Ferris segurando uma chave ao lado de uma caixa etiquetada, representando a posse transferida para uma thread ou emprestada com escopo."
    caption="Spawn move a posse; scope empresta com prazo, o dono local continua mandando."
    size="medium"
/>

</div>
</div>

## Resumo

- `thread::spawn` devolve `JoinHandle<T>`; `join()` espera e devolve
  `Result<T, Box<dyn Any + Send>>`, panic da thread vira `Err`, não queda do
  processo.
- `spawn` exige `'static`: ou a closure **move** os dados, ou você usa
  `thread::scope`, que garante o join no fim do bloco e permite **emprestar**.
- E0373/E0597 são o compilador recusando empréstimo que pode sobreviver ao
  dono, escolha `move` para posse e escopo para empréstimo.

<LessonComplete
    moduleId="rust-middle-module-1"
    lessonId="1-threads-escopo"
/>

Na próxima aula, threads trocam dados por canal em vez de compartilhar
memória: [Canais e backpressure](./2-canais-backpressure.md).
