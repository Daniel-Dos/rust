---
sidebar_position: 3
sidebar_label: Mapas (HashMap)
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Mapas (`HashMap`)

Um vetor responde bem à pergunta "quais são os itens?". Mas e quando a pergunta
é "qual é o preço do produto de código 42?" Percorrer a lista inteira funciona,
porém cresce junto com o catálogo: quanto mais itens, mais comparações.

O **mapa** resolve isso associando cada **chave** a um **valor**. Em vez de
procurar, você pergunta direto.

## Objetivo

Ao final desta aula, você será capaz de:

- importar e criar um `HashMap`;
- inserir, consultar e remover entradas;
- percorrer o mapa e entender por que a ordem não é garantida;
- usar `entry().or_insert()` para inserir apenas quando a chave não existe;
- escolher entre `Vec` e `HashMap` para cada problema.

## Criando e usando

`HashMap<K, V>` guarda pares chave-valor. `K` é o tipo da chave e `V` o tipo do
valor. O mapa fica em `std::collections`, então o primeiro passo é o `use`. O
exemplo abaixo mostra o ciclo completo:

<InteractiveCodeSnippet
    src="code/mod2/hashmap.rs"
    allowExecute={true}
    allowEdit={true} />

Repare que as chaves são `String`, não `&str`: o mapa é dono dos textos, então
cada chave precisa de um valor próprio; a conversão com `String::from` foi
apresentada na [aula 2](./2-vetores.md).

| Operação | O que faz |
| --- | --- |
| `mapa.insert(k, v)` | insere ou substitui; devolve o valor antigo (`Option<V>`) |
| `mapa.get(&k)` | consulta; devolve `Option<&V>` |
| `mapa.get_mut(&k)` | consulta com permissão de alterar |
| `mapa.remove(&k)` | remove; devolve `Option<V>` |
| `mapa.contains_key(&k)` | `true` se a chave existe |
| `mapa.len()` | quantidade de pares |

O `insert` devolvendo `Option` é útil para detectar substituições:

```rust showLineNumbers
use std::collections::HashMap;

fn main() {
    let mut estoque = HashMap::new();
    estoque.insert("mouse", 25);

    let anterior = estoque.insert("mouse", 30);
    println!("Antes havia {anterior:?}"); // Antes havia Some(25)
}
```

O exemplo no início da aula também usa
`if let Some(quantidade) = estoque.get_mut("teclado")` para alterar o valor só
quando a chave existe. `if let` é um `match` de um braço só; a forma completa
aparece na aula 5.

## A ordem de iteração não é garantida

Ao percorrer um `HashMap`, os pares aparecem em uma ordem que depende de como as
chaves foram distribuídas internamente (o *hash*) e de uma semente escolhida
quando o programa inicia. Consequências práticas:

- a ordem pode mudar de uma execução para outra;
- a ordem não é alfabética nem de inserção;
- dois mapas com o mesmo conteúdo podem imprimir em ordens diferentes.

```rust showLineNumbers
use std::collections::HashMap;

fn main() {
    let mut votos: HashMap<&str, u32> = HashMap::new();
    votos.insert("rust", 10);
    votos.insert("go", 7);
    votos.insert("python", 5);

    // A saída pode vir em qualquer ordem.
    for (linguagem, quantidade) in &votos {
        println!("{linguagem}: {quantidade}");
    }
}
```

Se a ordem importa, ordene antes de exibir (com `sort`, no Módulo 07) ou use
`BTreeMap`, que mantém as chaves ordenadas, também visto mais adiante.

:::tip[Por que isso é bom]
A falta de ordem é o preço de uma busca muito rápida. O mapa não guarda os itens
"em fila": ele calcula onde cada chave deve ficar, então encontrar um valor não
depende do tamanho do mapa.
:::

## `entry`: inserir só se faltar

O padrão "se não existe, cria com zero; depois soma um" aparece o tempo todo.
Fazer isso com `get` e `insert` exige dois passos e um `match`. A API `entry`
resolve em uma linha:

<InteractiveCodeSnippet
    src="code/mod2/hashmap-entry.rs"
    allowExecute={true}
    allowEdit={true} />

- `entry(chave)` devolve a entrada daquela chave.
- `or_insert(0)` insere `0` **apenas** se a chave não existir.
- O retorno é `&mut u32`, por isso o `*` antes do `+=`. É a mesma desreferência
  da aula de vetores: sem ela, você tentaria somar em uma referência, não no
  número.

No fim do exemplo, o mapa de contagem guarda quantas vezes cada palavra
aparece, o caso de uso clássico de `entry`.

## Chaves precisam ser comparáveis e "hasheáveis"

Para funcionar como chave, o tipo precisa implementar `Hash` e `Eq`. Na prática:

- `String`, `&str`, inteiros, `char` e `bool` funcionam;
- `f64` **não** funciona como chave, porque não implementa `Eq`/`Hash`: `NaN` é
  diferente de si mesmo, o que quebraria a busca no mapa;
- structs e enums podem ser chave se derivarem `Hash` e `Eq`, assunto para
  depois de traits.

## `Vec` ou `HashMap`?

| Pergunta | Estrutura |
| --- | --- |
| Preciso manter a ordem de chegada? | `Vec` |
| Preciso de itens repetidos? | `Vec` |
| Preciso buscar por identificador único? | `HashMap` |
| Preciso contar ocorrências? | `HashMap` |
| Vou percorrer quase sempre, buscar raramente? | `Vec` |

No laboratório você vai implementar o mesmo CRUD nas duas versões e sentir a
diferença na prática.

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Esquecer o `use` | `cannot find type HashMap in this scope` | `use std::collections::HashMap;` |
| Somar sem `*` | `cannot use += on type &mut u32` | `*mapa.entry(k).or_insert(0) += 1` |
| Alterar o mapa durante a iteração | `cannot borrow as mutable because it is also borrowed as immutable` | coletar as mudanças e aplicar depois do laço |
| Indexar chave inexistente | pânico `no entry found for key` | usar `.get()` ou `entry()` |

O último erro acontece porque `mapa["chave"]` existe e compila, mas entra em
pânico se a chave não estiver lá:

:::danger[`mapa["chave"]` não é seguro]
```rust showLineNumbers
use std::collections::HashMap;

fn main() {
    let mapa: HashMap<&str, i32> = HashMap::new();
    println!("{}", mapa["a"]); // pânico: no entry found for key
}
```
Prefira `mapa.get("a")`, que devolve `Option`.
:::

## Resumo

- `HashMap<K, V>` associa chaves únicas a valores.
- `insert` grava, `get` consulta com `Option`, `remove` apaga.
- A ordem de iteração não é garantida.
- `entry().or_insert()` insere apenas quando falta e é ideal para contadores.
- `mapa["chave"]` entra em pânico; use `.get()` quando a chave pode faltar.

<LessonComplete
    moduleId="rust-basic-module-2"
    lessonId="3-mapas"
/>

Já sabemos guardar dados soltos. Falta dar **nome e forma** a eles. É o que as
[structs](./4-structs.md) fazem.
