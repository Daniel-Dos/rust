---
sidebar_position: 3
sidebar_label: Borrowing e referências
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';
import MemoryDiagram from '@site/src/components/MemoryDiagram';

# Borrowing e referências

Mover o valor para uma função e devolvê-lo depois funciona, mas é cerimônia
demais. O normal é **emprestar**: passar uma referência que permite ler ou
alterar o valor sem tirar a posse dele. É o que você já fazia com `&self` e
`&mut self` nos métodos, sem saber as regras completas.

## Objetivo

Ao final desta aula, você será capaz de:

- criar referências imutáveis (`&`) e mutáveis (`&mut`);
- aplicar a regra "um `&mut` ou vários `&`";
- explicar por que um empréstimo termina no último uso (NLL);
- reconhecer o borrow checker e ler os diagnósticos dele;
- usar `*` e reborrow sem sustos;
- resolver conflitos de empréstimo reduzindo escopo ou reorganizando o código.

## Emprestar em vez de mover

Uma referência é um endereço para um valor que pertence a outra variável. Quem
empresta mantém a posse; quem recebe só pode usar enquanto o empréstimo durar:

<InteractiveCodeSnippet
    src="code/mod4/referencias.rs"
    allowExecute={true}
    allowEdit={true} />

`medir(&texto)` não move `texto`; `adicionar_exclamacao(&mut texto)` altera o
valor no lugar. Em ambos os casos, `texto` continua sendo o dono.

## A regra um-ou-vários

Em cada momento, para um mesmo valor, você pode ter:

- **vários empréstimos imutáveis** (`&`), porque só leitura não interfere; ou
- **exatamente um empréstimo mutável** (`&mut`), porque escrita precisa de
  exclusividade.

Não pode haver `&` e `&mut` ao mesmo tempo sobre o mesmo valor. Essa restrição é
o que impede duas partes do código de mexerem no mesmo dado sem coordenação, e é
a base da segurança de memória sem locks.

<MemoryDiagram
    variant="borrow"
    caption="Vários leitores convivem; um escritor exige exclusividade."
/>

## NLL: o empréstimo termina no último uso

O compilador usa **non-lexical lifetimes (NLL)** para decidir quando um
empréstimo acaba. Ele não espera o fim do bloco: para no **último uso** da
referência.

<InteractiveCodeSnippet
    src="code/mod4/nll.rs"
    allowExecute={true}
    allowEdit={true} />

Isso compila porque `primeiro` não é mais usado depois do `println!`. Se você
usar a referência depois de alterar o vetor, aí o empréstimo ainda está ativo e o
código é rejeitado:

```text
error[E0502]: cannot borrow `dados` as mutable because it is also borrowed as immutable
  |
4 |     let primeiro = &dados[0];
  |                     ------ immutable borrow occurs here
6 |     dados.push(4);
  |     ^^^^^^^^^^^^^ mutable borrow occurs here
7 |     println!("{primeiro}");
  |                -------- immutable borrow later used here
```

:::tip[Como ler essa mensagem]
Três linhas importam: onde o empréstimo imutável começou, onde o mutável tentou
entrar e onde o imutável ainda é usado. Mover o último `println!` para antes do
`push` resolve o conflito, sem `clone`.
:::

## Quem aplica essas regras: o borrow checker

O **borrow checker** é a análise do `rustc` que valida empréstimos e lifetimes.
Ele roda durante a compilação e verifica, para cada referência, se o dado
original continua vivo e se as regras de exclusividade foram respeitadas.

Três consequências práticas:

- **não há checagem em runtime**: o programa compilado não gasta tempo com isso;
- **não há como "desligar"** a checagem em produção: ou o código compila ou
  não há binário;
- **o diagnóstico é o contrato**: a mensagem indica os pontos de conflito e
  costuma sugerir a correção.

Para cada código de erro há uma explicação oficial no próprio compilador:

```bash showLineNumbers
rustc --explain E0502
```

## Lendo o diagnóstico

Volte ao exemplo da `String` emprestada e depois alterada:

```text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  |
3 |     let p = primeira(&s);
  |                      -- immutable borrow occurs here
4 |     s.clear();
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{p}");
  |                - immutable borrow later used here
```

O borrow checker não está sendo pessimista: `p` aponta para dentro de `s`. Se
`s.clear()` esvaziasse o texto enquanto `p` ainda fosse usado, `p` apontaria
para memória que não existe mais. O compilador prefere recusar.

## `*` e reborrow

Você viu `*` no Módulo 02, ao iterar com `&mut`. Ele **desreferencia** a
referência e chega ao valor. O `*` não copia: ele acessa o valor apontado.

Já o **reborrow** acontece quando uma `&mut` é emprestada de novo para outra
chamada, sem mover a referência original:

<InteractiveCodeSnippet
    src="code/mod4/reborrow.rs"
    allowExecute={true}
    allowEdit={true} />

Em `adicionar(r)`, o compilador cria um reborrow de `*r`; por isso `r` continua
utilizável na segunda chamada. Do mesmo jeito, chamar um método em `produto`
aplica o autoref que o Módulo 03 mostrou: `produto.ajustar()` vira
`Produto::ajustar(&mut produto)`.

:::info[Two-phase borrows]
Chamadas como `v.push(v.len())` compilam porque o empréstimo para a leitura de
`v.len()` termina antes da escrita de `push`. Esse caso é tratado pelo
compilador e não precisa de anotação. Se você encontrar um erro parecido em
código mais complexo, separar a leitura em uma variável resolve.
:::

## Como satisfazer o checker

Quando um empréstimo entra em conflito, tente nesta ordem:

1. **Reduza o escopo**: mova o último uso da referência para antes da escrita.
2. **Separe leitura de escrita**: calcule o valor primeiro, altere depois.
3. **Divida a estrutura**: empreste campos diferentes em vez do struct inteiro.
4. **Use uma referência no lugar do valor**: evite mover e devolver.
5. **Clone** só quando a cópia for realmente necessária e barata o bastante.

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Ler depois de alterar | `E0502: cannot borrow ... as mutable because it is also borrowed as immutable` | reordenar o último uso |
| Dois `&mut` simultâneos | `E0499: cannot borrow ... as mutable more than once at a time` | encerrar o primeiro antes do segundo |
| Alterar variável não `mut` | `E0596: cannot borrow ... as mutable, as it is not declared as mutable` | declarar com `let mut` |
| Mover valor emprestado | `E0505: cannot move out of ... because it is borrowed` | terminar o empréstimo antes do move |
| Referência a dado que morre antes | `E0597: ... does not live long enough` | aumentar o escopo do dado ou devolver o valor |

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## Resumo

- `&` lê sem mover; `&mut` altera sem mover.
- Em cada momento: vários `&` ou um `&mut`, nunca os dois.
- NLL encerra o empréstimo no último uso, não no fim do bloco.
- O borrow checker roda em tempo de compilação e não custa em runtime.
- `*` desreferencia; reborrow empresta a `&mut` de novo sem movê-la.
- Muitos conflitos somem ao reduzir escopo, sem `clone`.

</div>
<div className="col col--5">

<LessonFigure
    name="seguranca"
    alt="Ferris com um escudo protegendo uma caixa, representando as garantias do borrow checker em tempo de compilação."
    caption="O checker barra o conflito antes de o programa rodar."
    size="medium"
/>

</div>
</div>

<LessonComplete
    moduleId="rust-basic-module-4"
    lessonId="3-borrowing"
/>

As referências que você criou apontam para um valor inteiro. Agora veja como
apontar para [partes de um texto ou de uma coleção](./4-slices.md).
