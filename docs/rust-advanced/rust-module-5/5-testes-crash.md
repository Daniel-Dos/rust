---
sidebar_position: 5
sidebar_label: 5. Testes de crash
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Testes de crash e corrupção

## Objetivo

- identificar em quais pontos entre `write` e `fsync` uma queda pode acontecer;
- testar cada ponto com um disco simulado determinístico, sem `sleep`;
- verificar corte em todos os bytes do último registro;
- injetar corrupção no meio do log e exigir erro claro na abertura.

## O que uma queda pode deixar para trás

<LessonFigure
    name="erros"
    alt="Ferris diante de uma placa de erro ao lado de um disco simulado com registros íntegros e um registro corrompido, representando a injeção de falhas e a detecção de corrupção."
    caption="Teste de crash separa cache de disco persistido e exige erro claro quando o checksum não bate."
    size="small"
    align="right"
/>

"Simular queda" não é matar o processo com `kill -9`. Matar o processo testa
o que fica no page cache do sistema operacional, que continua vivo. Uma queda
de energia ou de máquina perde também o que estava no cache do kernel. Para
testar o contrato de durabilidade, o disco simulado precisa de dois espaços:

- `cache`: o que o processo escreveu e o kernel aceitou;
- `persistido`: o que sobrevive a uma queda.

`write` copia bytes para `cache`; `fsync` copia `cache` para `persistido`.
Depois de "reiniciar", o leitor só enxerga `persistido`. Sem `fsync`, um
registro que o cliente recebeu como confirmado pode desaparecer.

```mermaid
sequenceDiagram
    accTitle: Pontos de queda em uma escrita confirmada
    accDescr: O cliente envia put, o servidor grava no cache com write, chama fsync para persistir e então responde ok. Uma queda antes do fsync pode perder o registro aceito; uma queda depois do fsync precisa preservá-lo na reabertura.
    participant C as Cliente
    participant S as Servidor
    participant K as Cache do SO
    participant D as Disco persistido
    C->>S: put(chave, valor)
    S->>K: write_all(registro)
    Note over S,K: queda aqui: registro pode sumir, cliente ainda sem resposta
    S->>D: sync_data()
    Note over S,D: queda aqui: registro já persistiu, precisa voltar no replay
    S->>C: ok
```

Existem ainda dois acidentes possíveis na camada do arquivo:

- **Corte de cauda**: o arquivo termina no meio do último registro. Vem de
  queda durante o `write` ou de um `set_len` interrompido. Deve ser aceito
  somente no último segmento, descartando o registro incompleto.
- **Corrupção no meio**: um byte muda dentro de um registro que já estava
  completo. O CRC não bate e a abertura precisa falhar com erro indicando
  offset e motivo, não seguir adiante com estado parcial.

## Injeção de falha no exemplo

<InteractiveCodeSnippet
    src="code/mod23/crash_testes.rs"
    allowExecute={true}
    allowEdit={true} />

O `DiscoSimulado` tem dois ganchos: `falhar_apos_write` e
`falhar_apos_fsync`. O primeiro dispara depois que o `write` aceitou o
registro 2, antes do `fsync`; o segundo dispara depois que o `fsync` copiou o
registro para o disco persistido. O programa lê o disco persistido como se o
processo tivesse subido de novo.

Saída:

```text
queda simulada: queda depois do write, antes do fsync
visiveis apos reiniciar: [1]
queda simulada: queda depois do fsync
visiveis apos reiniciar: [1, 2]
corte no ultimo registro: 24/24 pontos detectados
corrupcao no meio: Corrupcao { offset: 25, motivo: "checksum não bate" }
```

O laço de truncamento corta o log em todos os pontos entre o início do
segundo registro e o último byte. Em todos os casos o leitor responde
`CaudaTruncada`, nunca `Ok` com um registro inventado. O último caso altera
um byte do payload do segundo registro e exige `Corrupcao` com o offset onde
o registro começa.

## Testes no workspace

No projeto do módulo, os mesmos cenários aparecem em três níveis:

- `armazem-wal`: testes puros de `ler_segmento`, tabela de CRC, corte em
  todos os bytes e LSN fora de ordem;
- `armazem-persist`: testes com diretório temporário real, abertura após
  snapshot, truncamento do último segmento, corrupção no meio e snapshots
  cobrindo segmentos antigos;
- `armazem-server/tests/persistencia.rs`: sobe o servidor com `--data-dir`,
  grava pelo cliente binário do Módulo 04, encerra com o sinal de shutdown,
  sobe de novo no mesmo diretório e confirma que os dados voltaram.

Para rodar somente a parte de persistência:

```bash showLineNumbers
cargo test -p armazem-wal -p armazem-persist
cargo test -p armazem-server --test persistencia
```

Um teste de crash bom é determinístico e rápido. Nada de `sleep` para esperar
o disco: o ponto de falha é injetado por contador de chamadas. Nada de matar
processo no meio do teste de unidade: o estado é reconstruído a partir dos
bytes persistidos.

## Erros comuns

- **Testar só o caminho feliz.** Salvar, fechar, abrir e ver o dado não
  permite distinguir um WAL correto de um arquivo que simplesmente nunca teve
  queda. Injete falha em cada passo.
- **Usar `sleep` para simular atraso de disco.** Teste fica lento e sujeito a
  flutuação. Modele o cache e o persistido de forma explícita.
- **Aceitar truncamento em qualquer segmento.** Isso esconde perda de um
  arquivo já fechado. Só o último segmento pode ter cauda incompleta.
- **Manter um arquivo temporário de teste vivo entre execuções.** Use um
  diretório único por teste e remova no fim; testes paralelos não podem
  compartilhar caminho fixo.
- **Comparar mensagem de erro como texto frágil.** Prefira variantes de enum e
  asserções sobre `offset` e variante; o texto é para humanos.

## Resumo

O disco simulado separa cache de persistido e injeta queda depois do `write`
e depois do `fsync`. Antes do `fsync`, o registro pode sumir; depois dele,
precisa sobreviver. O teste de truncamento percorre todos os pontos da cauda
e exige `CaudaTruncada`; a corrupção no meio exige erro de checksum com
offset. O mesmo contrato é verificado do WAL ao servidor reiniciando com o
mesmo diretório de dados.

<LessonComplete
    moduleId="rust-advanced-module-5"
    lessonId="5-testes-crash"
/>
