# Módulo 22: Redes e protocolos binários (framing, codec, handshake e half-close)

Códigos espelhados do site do curso: [Módulo 04 da trilha avançada](https://daniel-dos.github.io/rust/rust-advanced/rust-module-4/).

**Objetivo do módulo:** evoluir o `armazem` do Módulo 03 trocando o protocolo
textual temporário por um protocolo binário versionado sobre TCP, com framing
por tamanho, handshake de versão, sessão por conexão, fila de escrita limitada,
timeouts, half-close e testes determinísticos com fluxo simulado.

O diretório é um workspace Cargo com três grupos de pacotes:

- `aulas/`: cópias dos snippets executáveis e testes das aulas (`mod22-aulas`).
- `armazem/crates/`: o estado final do laboratório opcional:
  - `armazem-core`, `armazem-store`, `armazem-import`, `armazem-cli`:
    inalterados do Módulo 03;
  - `armazem-runtime`: runtime do Módulo 03 com uma correção no `Sinal`, que
    agora acorda todos os `Waker`s registrados (o shutdown precisa cancelar o
    acceptor e várias conexões ao mesmo tempo);
  - `armazem-proto`: crate sem I/O com cabeçalho de 16 bytes, opcodes, payloads,
    `Quadro::codificar` e `Decodificador` incremental;
  - `armazem-server`: servidor TCP sobre o `armazem-runtime` com handshake,
    sessão, `GET`/`PUT`/`DELETE`/`SCAN`, fila limitada, timeout de ociosidade e
    shutdown gracioso;
  - `armazem-client`: biblioteca e binário `armazem-client` (síncrono sobre
    `std::net`) que faz handshake, correlaciona respostas por `id` e expõe
    `put`, `get`, `delete` e `scan`.
- `lab/intermediarios/`: códigos iniciais (com `TODO`) e soluções de
  referência das quatro etapas do laboratório, autossuficientes para rodar
  com `rustc --test` (não participam do build do workspace).

Os snippets de `aulas/exemplos/` foram copiados de
`Rust-curso-pt-br/static/code/mod22/`; os códigos iniciais e as soluções de
`lab/intermediarios/` foram copiados de `Rust-curso-pt-br/static/code/mod22/lab/`.

## Protocolo da versão 1

- Cabeçalho de 16 bytes, inteiros em big-endian:
  `magic` (`ARMZ`, 4), `versao` (u8), `opcode` (u8), `flags` (u16),
  `id` (u32) e `tamanho` (u32, bytes de payload).
- Limite total do quadro: `MAX_QUADRO = 1 MiB` (cabeçalho incluído).
- Opcodes: `HELLO 0x01`, `WELCOME 0x02`, `GET 0x10`, `PUT 0x11`,
  `DELETE 0x12`, `SCAN 0x13`, `OK 0x80`, `VALOR 0x81`, `PAGINA 0x82`,
  `ERRO 0x83`.
- Handshake: `HELLO` com versão `0` e payload `min u8, max u8`; o servidor
  escolhe a maior versão em comum (faixa `1..=1`) e responde `WELCOME` com a
  versão escolhida e `max_quadro u32`. Sem interseção, responde `ERRO` código
  `2` e fecha. Qualquer quadro antes do handshake gera código `1` e fecha.
- Códigos de erro: `1` handshake obrigatório, `2` versão não suportada,
  `3` opcode desconhecido, `4` payload inválido, `5` quadro grande demais,
  `6` não encontrado, `7` limite inválido, `8` interno.
- `SCAN`: cursor é o deslocamento na ordem ordenada das chaves; `limite` em
  `1..=64`; `proximo == 0` encerra a paginação.

## Aulas (`aulas/`)

| Snippet original (`static/code/mod22`) | Arquivo | Alvo Cargo |
| --- | --- | --- |
| `framing.rs` | `aulas/exemplos/framing.rs` | `aula-framing` |
| `codec.rs` | `aulas/exemplos/codec.rs` | `aula-codec` |
| `handshake.rs` | `aulas/exemplos/handshake.rs` | `aula-handshake` |
| `fluxo.rs` | `aulas/exemplos/fluxo.rs` | `aula-fluxo` |
| `cliente.rs` | `aulas/exemplos/cliente.rs` | `aula-cliente` |
| `teste-fluxo.rs` | `aulas/exemplos/teste-fluxo.rs` | `aula-teste-fluxo` (inclui 3 testes) |

Exemplos de execução:

```bash
cargo run -q -p mod22-aulas --bin aula-framing
cargo run -q -p mod22-aulas --bin aula-codec
cargo run -q -p mod22-aulas --bin aula-handshake
cargo run -q -p mod22-aulas --bin aula-fluxo
cargo run -q -p mod22-aulas --bin aula-cliente
cargo run -q -p mod22-aulas --bin aula-teste-fluxo
cargo test -p mod22-aulas --bin aula-teste-fluxo
```

Saídas de referência (resumidas):

```text
read 0: 3 bytes -> "\0\0\0"
read 1: 1 bytes -> "\r"
read 2: 15 bytes -> "PUT sku-1 abc\0\0"
  quadro completo: "PUT sku-1 abc"
read 3: 11 bytes -> "\0\tGET sku-1"
  quadro completo: "GET sku-1"
bytes parciais guardados no fim: 0
sem framing, o primeiro read viraria a mensagem "\0\0\0"
tamanho grande demais: Err("quadro maior que o limite")
```

```text
bytes: 41 52 4D 5A 01 11 00 00 00 00 00 07 00 00 00 0E 00 05 73 6B 75 2D 31 00 00 00 03 61 62 63
cabecalho: 16 bytes, payload: 14 bytes
primeiro pedaco: Ok([])
quadro decodificado: Quadro { versao: 1, opcode: 17, flags: 0, id: 7, payload: [0, 5, 115, 107, 117, 45, 49, 0, 0, 0, 3, 97, 98, 99] }
PUT: chave="sku-1" valor="abc"
payload com byte sobrando: Err(PayloadInvalido("bytes sobrando"))
magic errado: Err(MagicInvalido)
tamanho grande demais: Err(GrandeDemais(65537))
tamanho de um ERRO: 33 bytes
```

```text
cliente 1..=2, servidor 1..=2 -> Some(2)
cliente 1..=1, servidor 1..=2 -> Some(1)
cliente 3..=4, servidor 1..=2 -> None
1: [Welcome { versao: 2 }]
   estado=Pronta { versao: 2 }
2: [Ok]
   estado=Pronta { versao: 2 }
3: [Erro { codigo: "handshake_obrigatorio", fecha: true }]
   estado=Fechada
4: [Erro { codigo: "versao_nao_suportada", fecha: true }]
   estado=Fechada
5: [Erro { codigo: "payload_invalido", fecha: true }]
   estado=Fechada
```

```text
enfileira 1: Ok(())
enfileira 2: Ok(())
enfileira 3: Err("fila cheia: pare de ler ate esvaziar")
dois quadros em 8 writes, 24 bytes, fila vazia: true
enfileirar apos half-close: Err("escrita ja encerrada")
resposta ja na fila ainda sai (parcial): 3 de 6 bytes
EOF limpo: 1 quadro(s), pendentes=0, resultado="fim normal"
EOF no meio do quadro: pendentes=11, resultado="truncado"
```

## Laboratório (`armazem/` e `lab/`)

Cada etapa tem um arquivo `passo-N-...-inicial.rs` com `TODO` e um
`passo-N-...-solucao.rs` completo. A tabela abaixo lista os arquivos de
solução e onde o mesmo contrato aparece no workspace.

| Snippet original (`static/code/mod22/lab`) | Arquivo no repositório |
| --- | --- |
| `passo-1-protocolo-solucao.rs` | `lab/intermediarios/passo-1-protocolo-solucao.rs` e `armazem/crates/armazem-proto/src/lib.rs` |
| `passo-2-handshake-solucao.rs` | `lab/intermediarios/passo-2-handshake-solucao.rs` (o `Sessao` também está embutido em `armazem-server/src/lib.rs`) |
| `passo-3-servidor-solucao.rs` | `lab/intermediarios/passo-3-servidor-solucao.rs` (o workspace tem `armazem-server` + `armazem-client`) |
| `passo-4-robustez-solucao.rs` | `lab/intermediarios/passo-4-robustez-solucao.rs` (a `FilaEscrita` está em `armazem-server/src/lib.rs`) |

Rodar as soluções de referência direto com `rustc`:

```bash
cd lab/intermediarios
rustc --edition 2024 --test passo-1-protocolo-solucao.rs -o /tmp/passo1 && /tmp/passo1
rustc --edition 2024 --test passo-2-handshake-solucao.rs -o /tmp/passo2 && /tmp/passo2
rustc --edition 2024 --test passo-3-servidor-solucao.rs -o /tmp/passo3 && /tmp/passo3
rustc --edition 2024 --test passo-4-robustez-solucao.rs -o /tmp/passo4 && /tmp/passo4
```

O passo 2 usa `#[path = "passo-1-protocolo-solucao.rs"] mod protocolo;`; rode a
partir de `lab/intermediarios/` para que o caminho relativo funcione.

### Servidor no workspace

```bash
cargo run -q -p armazem-server -- --endereco 127.0.0.1:0 --shards 4 --timeout-ms 10000
```

Saída esperada (porta efêmera escolhida pelo SO):

```text
escutando=127.0.0.1:45177 shards=4 timeout_ms=10000
```

Em outra conexão, usando o cliente binário:

```bash
armazem-client --endereco 127.0.0.1:45177 put sku-1 abc
armazem-client --endereco 127.0.0.1:45177 put sku-2 def
armazem-client --endereco 127.0.0.1:45177 get sku-1
armazem-client --endereco 127.0.0.1:45177 scan --limite 1
armazem-client --endereco 127.0.0.1:45177 scan --limite 1 --cursor 1
armazem-client --endereco 127.0.0.1:45177 delete sku-1
```

```text
ok
ok
abc
sku-1=abc
proximo=1
sku-2=def
proximo=0
ok
```

`get` ou `delete` de chave ausente termina com código de saída `1`; erro de
protocolo ou de conexão termina com código `2` e mensagem em stderr. O servidor
sai com Ctrl+C (o `main` ainda não instala tratador de sinal) ou pelo `Sinal`
nos testes.

## Validação

Executar a partir deste diretório (`avancado/mod22`):

```bash
cargo check --workspace --all-targets
cargo test --workspace
```

Resumo da suíte no workspace:

- `armazem-proto`: 8 testes do codec e dos payloads;
- `armazem-server`: 8 testes unitários (config, sessão, handler e fila) e 9 de
  integração TCP em `tests/servidor.rs` (handshake, operações, pipeline,
  half-close, erros que fecham, opcode desconhecido, quadro grande demais,
  truncamento e timeout de ociosidade);
- `armazem-client`: 2 testes de ponta a ponta contra o servidor real;
- `mod22-aulas`: 3 testes em `aula-teste-fluxo`;
- `armazem-runtime` (9: 5 de executor e 4 de tempo), `armazem-core` (6),
  `armazem-store` (8 + 2 de concorrência + 1 de `loom`), `armazem-import` (4) e
  `armazem-cli` (9) continuam passando como nos módulos anteriores.

Os testes usam `127.0.0.1:0` e não dependem de porta fixa nem de `sleep`.

## Relação com o Módulo 03

O Módulo 04 parte do workspace do Módulo 03 e substitui o protocolo textual
temporário do `armazem-server`. `armazem-core`, `armazem-store`,
`armazem-import` e `armazem-cli` não mudam. O `armazem-runtime` mantém a API;
a única correção é o `Sinal` guardar uma lista de `Waker`s em vez de um só,
para que o shutdown acorde o acceptor e todas as conexões simultaneamente.

## Notas

- Rust edition 2024, `publish = false`, toolchain 1.100.
- Snippets das aulas e soluções do laboratório: apenas `std`.
- Workspace: `armazem-runtime` continua com `mio = "1.2"`; `armazem-client` usa
  `std::net` de propósito, para exercitar o mesmo codec em um cliente síncrono.
- O codec (`armazem-proto`) não importa `std::net`, `mio` nem Tokio.
- Tokio e `tokio_util::codec::LengthDelimitedCodec` aparecem só na Aula 5 como
  comparação, sem entrar no workspace.
