---
sidebar_position: 5
sidebar_label: 5. mmap com memmap2 e auditoria
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# `mmap` com `memmap2` e auditoria

## Objetivo

- explicar o que `mmap` faz e por que mapear um arquivo é uma operação
  `unsafe`;
- encapsular `memmap2::Mmap` em uma API que só empresta `&[u8]` e nunca expõe
  `&mut [u8]` ao arquivo;
- tratar arquivo vazio sem chamar `mmap` e validar limites antes de
  interpretar cabeçalhos;
- reconhecer o risco de `SIGBUS` quando o arquivo é truncado enquanto está
  mapeado e definir o contrato de imutabilidade.

## O que muda com `mmap`

<LessonFigure
    name="rapido"
    alt="Ferris segurando um mapa de um arquivo que aponta direto para páginas de memória, pulando uma pilha de cópias intermediárias, representando leitura sem cópia."
    caption="mmap aproxima o arquivo da memória, mas troca a cópia por um contrato de vida útil: o arquivo não pode mudar enquanto estiver mapeado."
    size="small"
    align="right"
/>

Ler um arquivo com `fs::read` copia todos os bytes para o heap antes de
interpretá-los. Em um segmento de WAL de alguns megabytes, essa cópia custa
tempo e memória. `mmap` (no Unix, `mmap(2)`; no Windows, `CreateFileMapping`)
pede ao kernel que associe o conteúdo do arquivo a uma faixa de endereços do
processo. A partir daí, ler `&[u8]` naquela faixa faz o kernel carregar
páginas do arquivo sob demanda, sem cópia intermediária para o heap.

O preço é um contrato novo: o slice aponta para memória cujo conteúdo está
ligado ao arquivo. Se outro descritor (no mesmo processo ou em outro) truncar
o arquivo enquanto o mapa está vivo, acessar uma página que ficou além do
novo tamanho gera `SIGBUS` no Unix, um sinal que normalmente encerra o
processo, não um erro `Result`. Se alguém escrever no arquivo enquanto você lê,
você pode ver uma mistura de versões. É por isso que `MmapOptions::map(&file)`
é `unsafe`: o compilador não tem como provar que ninguém vai mexer no
arquivo.

No `armazem`, o diretório de dados segue um contrato explícito: durante uma
verificação ou leitura mapeada, ninguém escreve no diretório. Segmentos são
imutáveis depois de fechados, o `rename` do snapshot troca um arquivo inteiro
(e o mapa antigo, se existir, continua apontando para o inode antigo) e o
`armazem-server` valida com `mmap` **antes** de abrir o `Persistente` para
escrita.

```mermaid
flowchart LR
    accTitle: Leitura por mmap e o risco de SIGBUS
    accDescr: O arquivo no disco e associado pelo kernel a paginas na memoria virtual do processo. O Rust le um slice somente leitura sem copiar para o heap. Se o arquivo for truncado enquanto esta mapeado, a pagina acessada alem do novo tamanho gera SIGBUS.
    Disco[(Arquivo no disco)] -->|"MmapOptions::map"| Paginas["Páginas mapeadas<br/>somente leitura"]
    Paginas -->|"&[u8]"| Valida["ler_segmento<br/>valida CRC, limites, LSN"]
    Valida --> Reg["&[Registro]"]
    Outro["Outro processo trunca<br/>o arquivo"] -.->|"página além do<br/>novo tamanho"| SIGBUS["SIGBUS<br/>processo encerra"]
```

## Encapsulando com `memmap2`

`memmap2` é o crate mantido a partir do antigo `memmap`. A API usada no
`armazem-mmap` é pequena:

```rust showLineNumbers
use memmap2::{Mmap, MmapOptions};

let arquivo = File::open(caminho)?;
// SAFETY: o arquivo não é alterado durante a vida do mapa; não criamos
// &mut a partir dele e não o expomos.
let mapa = unsafe { MmapOptions::new().map(&arquivo)? };
```

O mapa mantém a região válida mesmo depois que o `File` é fechado (no Unix,
o kernel segura uma referência ao inode), mas o contrato de imutabilidade
continua valendo. O wrapper `armazem-mmap` vai além e esconde o tipo
`Conteudo` interno:

```rust showLineNumbers
enum Conteudo {
    Vazio,
    Mapa(Mmap),
}

pub struct ArquivoMapeado {
    caminho: PathBuf,
    conteudo: Conteudo,
}
```

Dois detalhes aparecem nesse desenho:

- **Arquivo vazio.** Mapear zero bytes é recusado em várias plataformas
  (`EINVAL`). O wrapper consulta `metadata().len()` e usa a variante `Vazio`,
  cujo `bytes()` devolve `&[]`. Assim um segmento de zero bytes não vira
  erro de I/O.
- **Sem `&mut [u8]`.** A única forma de obter o conteúdo é `bytes(&self) ->
  &[u8]`, somente leitura. Um mapa mutável permitiria escrever no arquivo
  por baixo de um `&[u8]` emprestado e quebraria o aliasing do Rust. Se o
  `armazem` precisar escrever, usa `write_all` no segmento ativo, não mmap
  mutável.

O `SegmentoMapeado` junta o mapa com o leitor do `armazem-wal`: na abertura
ele chama `ler_segmento(arquivo.bytes())`, que valida cabeçalhos, CRC, limite
de payload e ordem de LSN, e só então expõe `registros()`. Um byte alterado no
meio do segmento falha em `abrir`; uma cauda truncada no último registro é
aceita e aparece em `cauda_truncada()`, como no leitor do Módulo 05. Em
`armazem-persist`, `verificar_com_mmap` usa `ArquivoMapeado` para o snapshot e
`SegmentoMapeado` para cada segmento; o `armazem-cli` e o `armazem-server`
escolhem esse caminho com a flag `--mmap`.

## Exemplo executável

O exemplo abaixo é autossuficiente (depende de `memmap2`) e mostra o wrapper
mínimo, a leitura de um cabeçalho com validação de tamanho e o arquivo curto
tratado sem pânico.

<InteractiveCodeSnippet
    src="code/mod24/mmap_seguro.rs"
    allowExecute={false}
    allowEdit={true} />

Saída:

```text
tamanho mapeado: 27
cabeçalho: Some((1, 42))
arquivo curto: None
```

Para executar com `memmap2`, use o workspace do módulo:

```bash showLineNumbers
cd static/code/mod24/projeto
cargo run -p mod24-aulas --bin aula-mmap-seguro
```

O `ler_cabecalho` usa `bytes.get(0..2)` e `bytes.get(2..10)` antes de
`try_into`; nada de indexar direto nem de `from_raw_parts`. O arquivo de
teste tem 27 bytes, e um corte para 4 bytes devolve `None` em vez de entrar em
pânico.

## Erros comuns

- **Mapear um arquivo e depois abri-lo para escrita no mesmo processo.**
  Truncar o arquivo enquanto o mapa está ativo pode gerar `SIGBUS` na próxima
  leitura de uma página além do novo fim. Feche o mapa antes de mexer no
  arquivo, ou garanta que o arquivo é imutável enquanto o mapa existe.
- **Expor `Mmap` ou `&mut [u8]` na API pública.** Quem recebe o mapa pode
  mantê-lo além do contrato ou escrever por baixo de empréstimos. O wrapper
  deve devolver `&[u8]` ou slices validados e manter o mapa como campo
  privado.
- **Mapear arquivo vazio.** `map` falha com `EINVAL` em várias plataformas.
  Consulte o tamanho antes e trate zero bytes como slice vazio.
- **Interpretar o arquivo sem validar antes.** `mmap` não valida formato. Um
  arquivo corrompido ou malicioso tem que passar pelo mesmo leitor estrito do
  WAL (CRC, tamanho, LSN, magic do snapshot) antes de virar dados.
- **Confiar no `Drop` do mapa para sincronizar escritas.** `mmap` somente
  leitura não substitui `fsync` na escrita; o WAL continua usando
  `write_all`, `sync_data` e o snapshot atômico do Módulo 05.
- **Assumir que o arquivo some quando o `File` fecha.** O mapa segura a
  referência ao inode; o arquivo só desaparece do diretório quando o nome é
  removido, e o espaço só é liberado quando o último mapa fecha.

## Resumo

`mmap` troca uma cópia por um contrato: o arquivo precisa ficar imutável
enquanto o mapa existe, sob pena de `SIGBUS`. `MmapOptions::map` é `unsafe`
porque essa garantia não é verificável pelo compilador. O wrapper seguro
mantém o `Mmap` privado, expõe só `&[u8]`, trata arquivo vazio sem chamar o
kernel e delega a validação ao leitor estrito do WAL. No `armazem`, a leitura
mapeada passa a ser opcional em `verificar` e na subida do servidor com
`--mmap`, sempre antes de qualquer escrita no diretório.

<LessonComplete
    moduleId="rust-advanced-module-6"
    lessonId="5-mmap-memmap2-auditoria"
/>
