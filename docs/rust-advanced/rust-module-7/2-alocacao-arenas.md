---
sidebar_position: 2
sidebar_label: 2. Alocação, arenas e Cow
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Alocação, arenas e `Cow`

## Objetivo

- identificar alocações no caminho quente e explicar por que elas custam;
- usar arena de bytes com offsets para trocar muitas alocações pequenas por
  poucas grandes;
- escolher entre `String`/`Vec`, `Cow`, `SmallVec` e `Bytes` conforme o tempo
  de vida e o tamanho do dado;
- medir antes de trocar um tipo por outro.

## Onde o custo aparece

<LessonFigure
    name="owner"
    alt="Ferris ao lado de uma pilha de pequenos blocos alocados no heap e de uma arena única com vários registros contíguos."
    caption="Uma alocação por item parece barata no código, mas paga alocador, metadados e ponteiros espalhados."
    size="small"
    align="right"
/>

Cada `Vec::new`, `to_vec`, `String::from` ou `format!` no caminho quente chama
o alocador, que precisa encontrar um bloco livre, atualizar metadados e
devolver um ponteiro. Depois, no `drop`, o caminho se repete. Além do custo
direto, itens alocados separadamente ficam espalhados na memória: percorrê-los
puxa uma cache line por item em vez de trazer vários itens juntos.

O parser do `armazem-wal` é o exemplo didático: ao ler um segmento, ele cria um
`Vec<u8>` para cada chave e outro para cada valor. Em um log com milhares de
registros, isso é milhares de alocações, mesmo quando quem chamou só queria
validar o segmento ou contar registros. As alternativas do módulo atacam esse
custo em graus diferentes:

| Tipo | O que guarda | Quando usar |
| --- | --- | --- |
| `Vec<u8>` / `String` | dono no heap, sempre aloca | o dado precisa sobreviver ao buffer e ser modificado |
| `Cow<'a, [u8]>` | empresta ou é dono | a função pode devolver o original sem copiar |
| `SmallVec<[T; N]>` | até `N` itens inline; transborda para o heap | listas curtas e frequentes que quase nunca passam de `N` |
| `Bytes` | fatia compartilhada de um buffer com contagem de referências | pedaços de um mesmo buffer viajam por várias camadas |
| arena + offset | um `Vec<u8>` grande e índices | muitos itens de vida curta e tamanho variável |

## Ferramentas para o caminho quente

### `Cow`: emprestar quando dá, copiar quando precisa

`Cow<'a, T>` (copy-on-write) é um enum com duas variantes: `Borrowed` e
`Owned`. A função devolve `Cow::Borrowed` quando o dado de entrada já serve e
`Cow::Owned` só quando precisa transformar. Quem chama decide se guarda o
resultado ou descarta; nenhuma cópia acontece no caso comum.

### `SmallVec`: lista curta na pilha

`SmallVec<[T; N]>` guarda até `N` elementos inline, dentro do próprio valor, e
só aloca no heap quando passa de `N`. Para chaves curtas, `SmallVec<[u8; 16]>`
elimina uma alocação por item; `spilled()` informa se o buffer inline
transbordou. O custo é o tamanho fixo em cada valor: `N` grande pesa mesmo nos
itens que caberiam no heap sem problema.

### `Bytes`: fatias compartilhadas sem cópia

`Bytes` é uma fatia imutável com contagem de referências atômica. Clonar ou
cortar com `slice` cria outra visão do mesmo buffer, sem copiar os bytes; é o
tipo certo quando um quadro de rede ou snapshot grande é dividido em pedaços
que circulam por várias camadas. O preço é a contagem atômica em cada clone;
para um único dono e dados mutáveis, `Vec` continua mais simples.

### Arena: um buffer, offsets

Uma arena append-only mantém um `Vec<u8>` com todos os dados e um vetor de
pares `(inicio, tamanho)`. `internar` acrescenta os bytes e devolve um id;
`obter` recorta a fatia correspondente. Muitos itens pequenos passam a custar
uma alocação grande em vez de uma por item, e o offset continua válido quando o
`Vec` realoca, diferente de um ponteiro. Remover item do meio é o ponto fraco:
o espaço fica como lixo até uma compactação.

O exemplo executável junta as quatro ideias para comparar o custo num mesmo
formato de chave. Ele usa os crates `bytes` e `smallvec`; rode pelo workspace do
módulo.

<InteractiveCodeSnippet
    src="code/mod25/alocacao_hot_path.rs"
    allowExecute={false}
    allowEdit={true} />

Saída:

```text
normalizada curta: [115, 107, 117, 45, 49] (emprestada=true)
normalizada com espaços: [115, 107, 117, 45, 50] (emprestada=false)
SmallVec inline=5 (spilled=false), grande=22 (spilled=true)
Bytes fatia zero-copy: b"armazem"
arena: 10 bytes, chaves="sku-1", "sku-2"
```

Para rodar:

```bash showLineNumbers
cd static/code/mod25/projeto
cargo run -q -p mod25-aulas --bin aula-alocacao-hot-path
```

Três leituras do exemplo:

- `chave_normalizada` devolve `Cow::Borrowed` quando não há espaços a cortar.
  Para a chave já limpa, zero alocação; para a chave com espaços, uma única
  alocação do tamanho exato.
- `ChaveCurta` usa `SmallVec<[u8; 16]>`. A chave de 5 bytes cabe no próprio
  valor na pilha; a de 22 bytes transborda para o heap e `spilled()` passa a
  devolver `true`. O ganho aparece quando a maioria das chaves é curta.
- `Bytes::from_static` cria uma fatia estática sem copiar; `base.slice(0..7)`
  produz outra fatia que compartilha o mesmo buffer. É o tipo certo quando um
  bloco grande (um quadro de rede, um snapshot) é dividido em pedaços que
  circulam por várias camadas.
- A arena `Arena` guarda todas as chaves em um único `Vec<u8>` e devolve um
  índice `usize`; `obter` recorta a fatia com `(inicio, tamanho)`. Duas chaves
  custaram uma alocação só.

## Arena: trade-offs explícitos

Uma arena append-only troca Many small allocations por one big allocation,
mas cobra preço:

- **índice em vez de referência:** você guarda `usize`/`u32` e precisa da arena
  viva para consultar o valor. O compilador não verifica mais o tempo de vida
  como faria com `&'a [u8]`.
- **crescimento:** se o `Vec` realocar, endereços mudam; por isso os offsets,
  não ponteiros, são a representação estável. Referências obtidas antes do
  crescimento não podem sobreviver a ele.
- **remoção:** apagar um item no meio deixa lixo. Arenas costumam ser
  imutáveis depois de construídas, ou usam compactação periódica.
- **limite de tamanho:** offsets em `u32` limitam a arena a 4 GiB. No
  `IndiceCompacto`, isso é validado com `try_from` na construção.

No `armazem`, o índice compacto é construído uma vez e não muda; é o cenário
ideal para arena. O WAL ativo continua usando `Vec<u8>` e arquivo, porque
cresce e é sincronizado a cada registro.

## Escolhendo sem exagerar

A ordem prática é:

1. **Meça:** se o perfil aponta alocador ou `malloc`/`free` no caminho quente,
   ataque a alocação.
2. **Comece por `Cow` e slices:** muitas vezes a API só precisa aceitar `&[u8]`
   em vez de `Vec<u8>` e devolver `Cow` em vez de `String`.
3. **`SmallVec` para listas curtas:** valide o limite `N` com dados reais. Se
   quase sempre transborda, só adicionou bytes à pilha e complexidade.
4. **Arena quando o item é pequeno, numeroso e imutável:** offsets em `u32`
   reduzem metadados e melhoram a localidade.
5. **`Bytes` quando o dado é compartilhado:** se vários donos precisam do mesmo
   bloco sem copiar, ele resolve; para dados exclusivos e mutáveis, `Vec` é
   mais simples.

## Erros comuns

- **Trocar tudo por arena sem medir.** Arena complica lifetimes, remoção e
  crescimento. Se o gargalo é CRC ou parsing, a alocação pode nem ser o
  problema.
- **Guardar ponteiro para dentro de uma arena que cresce.** A realocação do
  `Vec` invalida o ponteiro. Guarde offsets e consulte pela arena.
- **`SmallVec` com capacidade grande demais.** `SmallVec<[u8; 1024]>` na pilha
  aumenta o tamanho de cada item e pode causar cópia caríssima em movimentos.
  Prefira `N` pequeno e alinhe com a distribuição real.
- **Usar `Cow` e sempre chamar `.into_owned()`.** Isso copia mesmo quando a
  entrada era emprestada. Deixe quem chama decidir o momento da conversão.
- **Ignorar o custo de `format!` no hot path.** Formatar strings para log ou
  mensagem de erro no caminho comum aloca e formata; adie a mensagem para o
  ramo de erro.
- **Esquecer que `Bytes`/`Arc` tem contagem atômica.** Cada clone mexe em um
  contador; em um loop de um único dono, um slice basta.

## Resumo

Alocação no caminho quente custa no alocador, no `drop` e na localidade. `Cow`
permite devolver dado emprestado sem copiar; `SmallVec` evita heap para listas
curtas; `Bytes` compartilha pedaços de um buffer; arena com offsets substitui
muitas alocações pequenas por uma grande e contígua. A regra é sempre a mesma:
perfil primeiro, baseline para comparar e escolher a ferramenta pelo padrão de
vida útil do dado.

<LessonComplete
    moduleId="rust-advanced-module-7"
    lessonId="2-alocacao-arenas"
/>
