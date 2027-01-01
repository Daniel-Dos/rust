---
sidebar_position: 1
sidebar_label: 1. Cache lines e layout
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Cache lines e layout de dados

## Objetivo

- explicar por que a CPU transfere memória em cache lines e o que isso muda na
  escolha de structs e vetores;
- comparar AoS (*array of structs*) com SoA (*struct of arrays*) pelo padrão de
  acesso, não por preferência estética;
- medir tamanho, alinhamento e padding de tipos;
- reconhecer false sharing e alinhar contadores por cache line.

## O que a CPU enxerga

<LessonFigure
    name="rapido"
    alt="Ferris observando blocos de memória do tamanho de uma cache line, com um bloco marcado como carregado e os vizinhos descartados."
    caption="A CPU não busca um campo isolado: ela move cache lines inteiras entre a memória e os caches."
    size="small"
    align="right"
/>

Quando seu código lê um `u64`, a memória não viaja em blocos de 8 bytes. A
unidade de transferência entre os níveis de cache é a **cache line** (64 bytes
na maioria das CPUs x86_64 e ARM64 atuais, embora o valor possa variar). Ler um
campo traz os vizinhos junto. Se o próximo acesso estiver na mesma linha, ele
é praticamente grátis; se estiver em outra linha distante, é um novo acesso à
memória.

Três consequências práticas:

- **localidade espacial:** percorrer dados contíguos (um `Vec`, um slice) é
  mais rápido do que saltar por ponteiros espalhados pelo heap;
- **densidade:** quanto menos bytes inúteis por item, mais itens cabem em cada
  cache line. Um campo `bool` entre dois `u64` pode custar 8 bytes de padding;
- **alinhamento e cache line compartilhada:** duas threads escrevendo em campos
  diferentes da mesma linha disputam a posse dessa linha, mesmo sem compartilhar
  o dado.

## AoS e SoA: as duas formas de guardar a mesma tabela

Imagine que você precisa guardar milhões de registros com três campos:
`chave: u64`, `valor: u64` e `ativo: bool`. Existem duas formas naturais de
organizar essa tabela na memória, e elas têm nomes que descrevem exatamente a
estrutura:

- **AoS (*Array of Structs*, vetor de structs):** você define uma struct com
  todos os campos de um registro e guarda um `Vec` de structs. Cada item do
  vetor é um registro completo.
- **SoA (*Struct of Arrays*, struct de vetores):** você define uma struct que
  contém um vetor (ou outra coleção) para cada campo. Cada vetor é uma coluna
  da tabela.

Em Rust, a diferença fica assim:

```rust showLineNumbers
// AoS: um vetor onde cada elemento é um registro completo.
struct Registro {
    chave: u64,
    valor: u64,
    ativo: bool,
}

let registros: Vec<Registro> = Vec::new();

// SoA: uma struct onde cada campo é uma coluna com todos os valores.
struct Tabela {
    chaves: Vec<u64>,
    valores: Vec<u64>,
    ativos: Vec<bool>,
}

let tabela = Tabela {
    chaves: Vec::new(),
    valores: Vec::new(),
    ativos: Vec::new(),
};
```

A diferença de layout na memória é o que importa para o cache:

```text
AoS (um bloco contínuo de registros):
[ chave0 | valor0 | ativo0 | padding ][ chave1 | valor1 | ativo1 | padding ] ...

SoA (três blocos contínuos, um por coluna):
chaves  [ chave0 | chave1 | chave2 | ... ]
valores [ valor0 | valor1 | valor2 | ... ]
ativos  [ ativo0 | ativo1 | ativo2 | ... ]
```

Um registro AoS com dois `u64` e um `bool` ocupa 24 bytes (16 dos inteiros
mais 8 do `bool` com o padding final). Cada cache line desses 24 bytes carrega
`chave`, `valor` e `ativo` juntos. Se o loop só precisa saber se o registro
está ativo e, nesse caso, ler a chave, os valores ainda assim chegam à cache:
eles estão no mesmo bloco que a CPU obrigatoriamente carregou.

No SoA, a coluna `ativos` inteira fica em um vetor compacto: o loop de filtro
percorre um byte por item, sem carregar a coluna `valores`. Só quando precisa
da chave de um item ativo é que acessa `chaves[i]`. O custo aparece quando o
loop precisa de todos os campos do mesmo registro: aí ele visita três vetores
diferentes, possivelmente três linhas de cache, em vez de uma.

O código abaixo mostra as duas versões lado a lado, imprime o tamanho dos
metadados e soma os mesmos ativos nas duas. Os números são de `size_of` e
`align_of`, então não dependem de tempo nem de compilação otimizada.

<InteractiveCodeSnippet
    src="code/mod25/cache_layout.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
cache line considerada: 64 bytes
Aos: 24 bytes (align 8): chave, valor e ativo juntos
Soa: 72 bytes (3 Vec, align 8): campos separados por coluna
soma AoS: 999000
soma SoA: 999000
ContadoresJuntos: 16 bytes: dois atomicos na mesma linha
ContadorAlinhado: 64 bytes: um atomic por linha
```

O que observar no exemplo:

- `Aos` ocupa 24 bytes: dois `u64` (16) mais um `bool` que, com o padding final
  para múltiplo de 8, ocupa 8. Com 2.000 entradas, o vetor AoS usa 48.000 bytes
  de dados, e o loop de ativos percorre todos eles, inclusive os `valores` que
  o cálculo ignora.
- `Soa` tem 72 bytes de **metadados** (três cabeçalhos de `Vec`, 24 bytes cada).
  Esses 72 bytes são só os objetos `Vec`; os dados estão em três alocações
  separadas. A coluna `ativos` tem 2.000 bytes (um byte por item), e o loop de
  ativos a lê inteira sem tocar na coluna `valores`. As chaves só são lidas
  quando o item está ativo.
- As duas versões calculam a mesma soma (`999000`), o que mostra que a escolha
  de layout é de desempenho e memória, não de correção.
- `ContadoresJuntos` ocupa 16 bytes: dois `AtomicU64` dividem a mesma cache
  line. Se duas threads incrementarem `a` e `b` ao mesmo tempo, a linha fica
  alternando de núcleo (o famoso *false sharing*).
- `ContadorAlinhado` força 64 bytes de tamanho e alinhamento com
  `#[repr(align(64))]`; cada contador ocupa a própria linha.

```mermaid
flowchart TB
    accTitle: AoS versus SoA
    accDescr: No AoS ha um unico vetor de structs, com chave, valor e ativo de cada item juntos na memoria. No SoA ha um vetor separado para cada coluna, entao o loop que so usa ativo e chave nao carrega a coluna valores.
    subgraph AoS["AoS (Array of Structs): um vetor de structs"]
        direction LR
        A1["Registro 0<br/>chave | valor | ativo"]
        A2["Registro 1<br/>chave | valor | ativo"]
        A3["Registro 2<br/>chave | valor | ativo"]
    end
    subgraph SoA["SoA (Struct of Arrays): uma struct com um vetor por campo"]
        direction LR
        S1["chaves:  chave0 | chave1 | chave2 | ..."]
        S2["valores: valor0 | valor1 | valor2 | ..."]
        S3["ativos:  ativo0 | ativo1 | ativo2 | ..."]
    end
```

## Escolhendo entre AoS e SoA

Não há resposta universal. A pergunta é **qual padrão de acesso domina**:

| Situação | Layout tende a |
| --- | --- |
| O loop sempre usa todos os campos do item | AoS |
| O loop usa um ou dois campos de muitos itens | SoA |
| A struct é uma fronteira de API ou precisa de `#[repr(C)]` | AoS |
| Há filtros ou agregações sobre colunas | SoA |
| O item é pequeno e o acesso é aleatório | AoS |

No `armazem`, o índice do laboratório guarda chaves e valores em duas arenas e
os offsets em vetores paralelos. É SoA: a busca binária só precisa comparar
chaves, sem trazer valores para o cache. O snapshot e o WAL, por outro lado,
são formatos serializados: ali o layout é definido byte a byte e não depende de
`#[repr(Rust)]`.

## False sharing

Quando duas threads escrevem em variáveis diferentes que caem na mesma cache
line, o protocolo de coerência precisa invalidar e transferir a linha entre os
núcleos a cada escrita. O programa está correto, mas o desempenho cai como se
houvesse contenção no mesmo `AtomicU64`.

```mermaid
sequenceDiagram
    accTitle: False sharing entre dois contadores
    accDescr: Duas threads escrevem em campos diferentes da mesma cache line. Cada escrita invalida a copia da outra thread e a linha precisa ser transferida novamente.
    participant T1 as Thread 1
    participant L as Cache line compartilhada
    participant T2 as Thread 2
    T1->>L: write contador_a (posse exclusiva)
    T2->>L: write contador_b (invalida a linha de T1)
    T1->>L: write contador_a (invalida a linha de T2)
    T2->>L: write contador_b (invalida de novo)
```

A correção é separar as variáveis em linhas distintas:

```rust showLineNumbers
#[repr(align(64))]
struct ContadorAlinhado(AtomicU64);

struct Shards {
    // cada shard em sua própria cache line
    contadores: Vec<ContadorAlinhado>,
}
```

`#[repr(align(64))]` garante que o endereço do tipo seja múltiplo de 64. É
possível também usar um wrapper de biblioteca (como `crossbeam_utils::CachePadded`),
mas o princípio é o mesmo. Sempre meça: em um único thread, alinhar pode só
aumentar o tamanho sem ganho.

## Exemplo de leitura: medir antes de mudar

Se você suspeita de layout, primeiro confirme com `size_of`, `align_of` e
`#[test]` de layout. Só depois compare iterações com dados reais. Trocar AoS
por SoA em um loop que já usa todos os campos tende a piorar a localidade; e
trocar `Vec<T>` por índices em arena só ajuda se a alocação por item estiver
realmente aparecendo no perfil.

## Erros comuns

- **Assumir que cache line tem sempre 64 bytes.** x86_64 e ARM64 atuais
  costumam usar 64, mas o valor pode variar e o compilador não expõe uma
  constante portátil. Meça com `std` ou `perf`/cachegrind na máquina alvo.
- **Fazer SoA sem medir o padrão de acesso.** Se o código lê chave, valor e
  timestamp juntos em loop, separar em três vetores multiplica os acessos à
  memória. SoA vence quando o loop filtra ou agrega uma coluna.
- **Ignorar padding.** `bool` e `u8` no meio de campos maiores geram buracos.
  Ordene campos por alinhamento decrescente quando o layout importa e teste o
  tamanho com `size_of`.
- **Confundir tamanho da struct com tamanho dos dados.** `Vec` é só um
  cabeçalho (ponteiro, tamanho, capacidade); o conteúdo está em outra alocação.
- **Investir em alinhamento sem evidência de false sharing.** Com uma única
  thread não existe disputa de linha. Perfil ou contadores de cache antes de
  pagar o custo de memória do padding.

## Resumo

A CPU trabalha em cache lines, não em campos isolados. O layout decide quanta
memória útil chega junto em cada acesso e se threads diferentes disputam a
mesma linha. AoS é o padrão natural para itens usados por inteiro; SoA é o
padrão para filtros e agregações sobre colunas. False sharing se combate
separando variáveis em linhas distintas, e só depois de medir. No laboratório,
o índice do `armazem` usa SoA para que a busca binária carregue apenas chaves.

<LessonComplete
    moduleId="rust-advanced-module-7"
    lessonId="1-cache-linhas-layout"
/>
