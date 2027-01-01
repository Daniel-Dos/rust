---
sidebar_position: 0
sidebar_label: Persistência de baixo nível
pagination_label: 'Trilha avançada: Módulo 05'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Persistência de baixo nível

O `armazem` dos módulos anteriores guarda tudo em memória. Se o processo
cair, a máquina reiniciar ou o contêiner for recriado, as chaves somem. O
Módulo 05 ensina a resolver isso na camada de baixo nível: como escrever
dados que sobrevivem a uma queda, como detectar escrita pela metade ou
corrompida e como reconstruir o estado ao subir de novo.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="seguranca"
    alt="Ferris segurando um escudo diante de um disco com registros de log e um snapshot, representando dados que precisam sobreviver a quedas e corrupção."
    caption="Persistência é contrato: o que foi confirmado precisa voltar depois de uma queda, e o que estiver corrompido precisa ser detectado."
    size="small"
/>

</div>
</div>

O caminho passa por três peças que aparecem em bancos, filas e engines de
armazenamento reais:

- **WAL** (write-ahead log): registros append-only com LSN, tipo, payload e
  checksum. A escrita só é confirmada depois que o registro chega ao disco.
- **Snapshot e segmentos**: de tempos em tempos o estado é gravado em um
  arquivo atômico e os segmentos antigos do log podem ser descartados.
- **Índice em disco**: memtable, SSTable, índice esparso, tombstones e
  compactação para ler e escrever sem carregar tudo em memória.

O foco é o que muda quando o disco é a fonte da verdade. Não há tutorial de
`Result`, `serde` ou de sistema de arquivos. Cada aula apresenta um conceito
principal, um exemplo executável, um diagrama e os erros que aparecem com
mais frequência.

## Pré-requisitos

- Trilha básica e trilha intermediária completas.
- Módulo 02 (sharding, `Mutex`, `loom` e testes do store).
- Módulo 04 (protocolo binário, limites, codec e servidor TCP). O WAL é um
  formato binário de fluxo, e as lições de framing e validação de tamanho
  valem aqui também.

## Roteiro

O roteiro abaixo liga cada aula ao arquivo de exemplo correspondente no site:

| Aula | Tema | Código no site |
| --- | --- | --- |
| 1 | [Durabilidade e `fsync`](./1-durabilidade-fsync.md) | `code/mod23/durabilidade.rs` |
| 2 | [Formato do WAL](./2-formato-wal.md) | `code/mod23/wal_formato.rs` |
| 3 | [Segmentos, snapshot e recuperação](./3-segmentos-recuperacao.md) | `code/mod23/recuperacao.rs` |
| 4 | [Índice LSM e compactação](./4-indice-lsm.md) | `code/mod23/lsm.rs` |
| 5 | [Testes de crash e corrupção](./5-testes-crash.md) | `code/mod23/crash_testes.rs` |
| 6 | [Laboratório](./6-laboratorio.md) | `code/mod23/lab/` |
| 7 | [Conclusão](./7-conclusao.md) | - |

## O que você vai construir

Ao final, o `armazem` ganha um diretório de dados com:

- `armazem-wal`: crate sem I/O de rede que codifica e decodifica registros
  `Put` e `Delete`, valida CRC32C e distingue fim normal, cauda truncada e
  corrupção no meio.
- `armazem-persist`: camada que grava no WAL antes de confirmar a operação,
  reabre o diretório reproduzindo o log, tira snapshot atômico com `rename`
  e descarta segmentos já cobertos.
- `armazem-server`: aceita `--data-dir` e `--fsync`, sobe recuperando o
  estado e continua atendendo o mesmo protocolo binário do Módulo 04.
- `armazem-cli`: aceita `--modo arquivo --caminho <dir>` e ganha o comando
  `verificar`, que relê snapshot e segmentos sem alterar nada.

## Diagrama geral

```mermaid
flowchart LR
    accTitle: Caminho de uma escrita persistente
    accDescr: A aplicação chama put, que vira um registro no WAL; o fsync confirma no disco; só depois o estado em memória é atualizado e a resposta volta. Na reabertura, o snapshot e os segmentos do WAL são lidos e reproduzidos.
    App[Aplicação] --> Put["put(chave, valor)"]
    Put --> Reg["Registro: LSN + tipo + payload + CRC"]
    Reg --> Write["write_all no segmento"]
    Write --> Fsync["fsync (sync_data)"]
    Fsync --> Mem["Aplica no mapa em memória"]
    Mem --> Ok[Resposta confirmada]
    Fsync -. queda .-> Disco[(Disco)]
    Disco -. reabertura .-> Replay["Carrega snapshot e faz replay dos segmentos"]
    Replay --> Mem
```

A ordem importa: primeiro o log, depois a memória, depois a resposta. Se a
queda acontecer entre o `write` e o `fsync`, o registro pode nem existir no
disco; se acontecer depois do `fsync`, ele precisa ser reproduzido na
reabertura.

## Laboratório

O [laboratório](./6-laboratorio.md) é opcional e tem quatro etapas
cumulativas: formato do WAL, store persistente, snapshot com rotação e
testes de queda com corrupção. O código de referência fica em
[`static/code/mod23`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod23)
e o workspace completo, com `armazem-wal`, `armazem-persist` e servidor, em
[`static/code/mod23/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod23/projeto),
espelhado em
[`lets-rust-codigo/avancado/mod23`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod23).

## Fontes usadas

As aulas conferiram o comportamento das APIs em:

- [Rust `std::fs::File`](https://doc.rust-lang.org/std/fs/struct.File.html):
  `sync_all`, `sync_data`, `set_len` e `metadata`, incluindo a diferença
  entre sincronizar conteúdo e metadados.
- [Rust `std::fs::rename`](https://doc.rust-lang.org/std/fs/fn.rename.html):
  substituição do destino e restrição de mesmo sistema de arquivos.
- [Rust `std::fs::OpenOptions`](https://doc.rust-lang.org/std/fs/struct.OpenOptions.html):
  `append`, `truncate`, `create` e `create_new`.
- [SQLite: Write-Ahead Logging](https://sqlite.org/wal.html): commits
  append-only, checkpoint, durabilidade dependente de `fsync` e recuperação
  após queda.
- [Rust Book, capítulo 13](https://doc.rust-lang.org/book/ch13-03-improving-io-project.html)
  e [Rust Edition Guide](https://doc.rust-lang.org/edition-guide/): `Iterator`
  e captura de variáveis em closures na edition 2024, usados nos exemplos.
