---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: persistência com WAL e snapshot no `armazem`

<div className="row">
<div className="col">

**Objetivo:** evoluir o workspace do Módulo 04 em quatro etapas cumulativas:
formato do WAL, store persistente, snapshot com rotação e verificação com
testes de queda.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco ao lado de um segmento de WAL, um arquivo de snapshot e um relatório de verificação, representando a construção da persistência no armazem."
    caption="Quatro etapas cumulativas: cada uma adiciona uma garantia e testes que rodam sem depender de tempo."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Durabilidade e `fsync`](./1-durabilidade-fsync.md);
- [Formato do WAL](./2-formato-wal.md);
- [Segmentos, snapshot e recuperação](./3-segmentos-recuperacao.md);
- [Índice LSM e compactação](./4-indice-lsm.md);
- [Testes de crash e corrupção](./5-testes-crash.md).

Parta do workspace `armazem` terminado no Módulo 04 e acrescente duas crates:

```bash showLineNumbers
cd armazem
cargo new --lib crates/armazem-wal
cargo new --lib crates/armazem-persist
```

O `armazem-wal` não conhece rede nem runtime: ele só codifica e decodifica
registros, calcula CRC32C e lê segmentos. O `armazem-persist` depende de
`armazem-core`, `armazem-store` e `armazem-wal`; ele implementa a porta
`Armazem` gravando no WAL antes de confirmar. Atualize a lista de membros do
`Cargo.toml` da raiz:

```toml showLineNumbers
[workspace]
members = [
    "crates/armazem-core",
    "crates/armazem-store",
    "crates/armazem-import",
    "crates/armazem-cli",
    "crates/armazem-runtime",
    "crates/armazem-proto",
    "crates/armazem-wal",
    "crates/armazem-persist",
    "crates/armazem-server",
    "crates/armazem-client",
]
resolver = "3"
```

O formato do WAL do laboratório reaproveita a lição do protocolo binário:
cabeçalho de 20 bytes, `lsn u64`, `tipo u8`, `flags u8`, `reservado u16`,
`tamanho u32`, `crc32c u32`, payload com `chave_len u16` e,
no `Put`, `valor_len u32`. Segmentos são `wal-000000000001.log` em diante;
snapshot é `snapshot.bin` com magic `ARMS`, último LSN, entradas e CRC.

:::info[Código inicial e solução]
Os snippets marcados como “inicial” têm `TODO` e não passam nos testes até você
resolver. Os snippets de solução são arquivos autossuficientes, com testes
embutidos, e rodam com `rustc` sem depender do workspace. Use-os como
referência de layout e de comportamento. No workspace, separe o codec em
`armazem-wal/src/lib.rs`, a camada persistente em
`armazem-persist/src/lib.rs`, ligue o `armazem-server` com `--data-dir` e
`--fsync` e acrescente `verificar` à CLI.

O workspace Cargo pronto, com `armazem-wal`, `armazem-persist`,
`armazem-server`, `armazem-cli`, `aulas` e os testes, está em
[`static/code/mod23/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod23/projeto)
(e espelhado em `lets-rust-codigo/avancado/mod23`). Os códigos iniciais e as
soluções isoladas ficam em `static/code/mod23/lab/`.
:::

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-avancado-modulo-5" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Formato do WAL" default>

  **Objetivo:** construir o codec do WAL com CRC32C e leitura que distingue
  cauda truncada de corrupção.

  **Tarefas:**

  1. Defina `TAM_CABECALHO = 20`, `MAX_PAYLOAD = 1 MiB`, os tipos `Put` e
     `Delete`, `Lsn(u64)` e o enum `Registro`.
  2. Implemente CRC32C em tabela gerada por `const fn`, com vetor de teste
     `"123456789"` igual a `0xE3069283`.
  3. Codifique o cabeçalho em big-endian e calcule o CRC sobre os 16 primeiros
     bytes mais o payload. O payload leva `chave_len u16`, chave e, no `Put`,
     `valor_len u32` e valor.
  4. Implemente `ler_segmento` devolvendo `registros`, `bytes_validos` e
     `cauda_truncada`. Valide `flags`, `reservado`, limite de payload, CRC e
     LSN estritamente crescente antes de entregar o registro.
  5. Escreva testes para ida e volta, corte em todos os bytes da cauda, byte
     alterado no meio, LSN repetido e tipo desconhecido.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod23/lab/passo-1-wal-formato-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod23/lab/passo-1-wal-formato-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  rustc --edition 2024 --test passo-1-wal-formato-solucao.rs -o /tmp/passo1
  /tmp/passo1
  ```

  Saída esperada: 5 testes passando (`crc32c_conhecido`, `ida_e_volta`,
  `corte_em_qualquer_ponto_da_cauda`, `corrupcao_no_meio_e_detectada`,
  `lsn_repetido_e_rejeitado`).

  </TabItem>

  <TabItem value="passo-2" label="2 · Store persistente">

  **Objetivo:** gravar no WAL antes de confirmar e reconstruir o mapa ao
  abrir o diretório.

  **Tarefas:**

  1. Crie `StorePersistente` com `dir`, `File` de append, `Fsync`, último
     LSN e `BTreeMap<String, Vec<u8>>`.
  2. Em `abrir`, leia `wal.log` se existir; aceite truncamento só na cauda
     (cortando o arquivo com `set_len`) e propague corrupção no meio.
  3. Em `inserir`, incremente o LSN, codifique o `Put`, escreva com
     `write_all`, chame `sync_data` quando `Fsync::Sempre` e só então altere
     o mapa.
  4. Em `remover`, não grave registro para chave ausente; para chave presente,
     grave `Delete`, sincronize e remova do mapa.
  5. Teste reabertura com `put` e `delete`, truncamento da cauda e corrupção
     no meio. Use diretório temporário único por teste.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod23/lab/passo-2-store-persistente-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod23/lab/passo-2-store-persistente-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  rustc --edition 2024 --test passo-2-store-persistente-solucao.rs -o /tmp/passo2
  /tmp/passo2
  ```

  Saída esperada: 8 testes passando (5 do WAL e 3 do store persistente).

  </TabItem>

  <TabItem value="passo-3" label="3 · Snapshot e rotação">

  **Objetivo:** rotacionar segmentos por tamanho, gravar snapshot atômico e
  reproduzir só o que veio depois dele.

  **Tarefas:**

  1. Nomeie segmentos como `wal-000000000001.log` e abra um segmento novo
     quando o ativo passar do limite de bytes.
  2. Codifique o snapshot com magic `ARMS`, último LSN, quantidade de chaves,
     entradas prefixadas por tamanho e CRC32C no fim.
  3. Em `tirar_snapshot`, sincronize o segmento ativo, grave o snapshot em
     temporário, chame `sync_all`, renomeie, sincronize o diretório,
     rotacione e apague os segmentos com maior LSN menor ou igual ao coberto.
  4. Em `abrir`, carregue o snapshot, valide CRC, leia segmentos em ordem de
     id, aceite truncamento só no último e aplique registros com LSN maior
     que o do snapshot.
  5. Teste snapshot com novos registros depois, segmento descartado,
     snapshot corrompido e cauda truncada no último segmento.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod23/lab/passo-3-snapshot-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod23/lab/passo-3-snapshot-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  rustc --edition 2024 --test passo-3-snapshot-solucao.rs -o /tmp/passo3
  /tmp/passo3
  ```

  Saída esperada: 11 testes passando, incluindo rotação com mais de um
  segmento, snapshot corrompido e truncamento na cauda.

  </TabItem>

  <TabItem value="passo-4" label="4 · Queda e corrupção">

  **Objetivo:** simular queda entre `write` e `fsync`, verificar o diretório
  sem alterar arquivos e rejeitar corrupção com erro claro.

  **Tarefas:**

  1. Modele `DiscoSimulado` com `cache`, `persistido` e contadores de `write`
     e `fsync`; injete falha depois de uma chamada escolhida.
  2. `gravar_confirmado` faz `write` e depois `fsync`. Uma queda antes do
     `fsync` perde o último registro; depois do `fsync`, ele aparece na
     reabertura.
  3. Implemente `verificar(dir)` sem escrita: valide snapshot, percorra
     segmentos em ordem, rejeite truncamento fora do último e conte registros.
  4. Teste queda antes e depois do `fsync`, corrupção no meio com
     `ErroVerificacao::Corrupcao` e cauda truncada aceita só no último.
  5. No workspace, ligue `Persistente` ao `armazem-server` com `--data-dir`,
     exponha `verificar` no `armazem-cli` e rode `cargo test --workspace`.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod23/lab/passo-4-crash-corrupcao-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod23/lab/passo-4-crash-corrupcao-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  rustc --edition 2024 --test passo-4-crash-corrupcao-solucao.rs -o /tmp/passo4
  /tmp/passo4
  ```

  Saída esperada: 15 testes passando. No workspace completo,
  `cargo test --workspace` cobre também o reinício do servidor com cliente
  binário.

  </TabItem>
</Tabs>

## Critérios de aceite

- Registro do WAL com CRC32C válido e corte em qualquer byte da cauda
  detectado como truncamento.
- Escrita confirmada só depois de `write_all` e do `fsync` conforme a
  política.
- Reabertura reconstrói o estado; snapshot com LSN ignora registros antigos.
- Corrupção no meio do log ou no snapshot falha com erro que aponta o motivo.
- Segmentos cobertos pelo snapshot são descartados sem que uma queda entre o
  snapshot e o descarte quebre a recuperação.
- `armazem-server --data-dir <dir>` preserva dados após reiniciar.
- `cargo test --workspace` passa.

<LessonComplete
    moduleId="rust-advanced-module-5"
    lessonId="6-laboratorio"
/>
