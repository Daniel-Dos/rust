---
sidebar_position: 3
sidebar_label: 3. Segmentos e recuperação
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Segmentos, snapshot e recuperação

## Objetivo

- rotacionar o WAL em segmentos por tamanho, sem perder a ordem dos LSN;
- gravar um snapshot atômico com o último LSN coberto;
- reproduzir segmentos de forma idempotente, aplicando só o que vem depois do
  snapshot;
- descartar segmentos antigos com segurança e sobreviver a uma queda entre o
  snapshot e o descarte.

## Quando o log sozinho não basta

<LessonFigure
    name="cargo"
    alt="Ferris ao lado de caixas numeradas e uma fotografia do estado, representando segmentos de WAL, snapshot e descarte de arquivos cobertos."
    caption="Snapshot guarda o estado até um LSN; os segmentos depois dele completam o replay."
    size="small"
    align="right"
/>

Um WAL append-only tem duas virtudes: confirma rápido e recupera fácil. O
problema aparece com o tempo. Se o `armazem` grava 10 mil `Put`s por minuto, o
arquivo cresce sem limite e toda inicialização relê um histórico que já não
interessa. Reproduzir tudo também deixa a subida cada vez mais lenta.

A solução é separar duas responsabilidades:

- **WAL** guarda o que mudou desde o último ponto consolidado;
- **snapshot** guarda o estado inteiro até um LSN, como uma fotografia.

O snapshot tem o LSN que ele cobre. Na abertura, o banco carrega o snapshot e
só aplica registros com LSN maior que esse. Registros repetidos são
ignorados, o que torna o replay idempotente: rodar de novo sobre os mesmos
arquivos produz o mesmo estado.

## Segmentos e rotação

Em vez de um arquivo gigante, o WAL usa segmentos numerados
(`wal-000000000001.log`, `wal-000000000002.log`, ...). Quando o segmento ativo
passa de um limite de bytes, o escritor fecha o atual e abre o próximo. A
ordem de recuperação é a ordem numérica dos ids, e os LSN crescem de forma
contínua entre eles.

O id do segmento e o LSN são coisas diferentes. O id só ordena arquivos; o
LSN ordena operações. Um segmento pode ter operações de vários clientes e
terminar no meio de uma sequência de LSN, desde que o próximo segmento
continue a partir do último valor. Guardar o maior LSN de cada segmento
permite decidir depois se ele já está coberto pelo snapshot.

```mermaid
flowchart LR
    accTitle: Rotação de segmentos e snapshot
    accDescr: O segmento ativo recebe registros até passar do limite e então um novo segmento é aberto. O snapshot guarda o estado e o último LSN. Segmentos cujo maior LSN é menor ou igual ao do snapshot são cobertos e podem ser apagados; os demais são reproduzidos na abertura.
    Novo["Registro novo<br/>LSN 5"] --> Ativo["Segmento ativo<br/>wal-...003.log"]
    Ativo --> Cheio{"passou do<br/>limite de bytes?"}
    Cheio -->|"não"| Ativo
    Cheio -->|"sim"| Proximo["Abre próximo segmento"]
    Snap["snapshot.bin<br/>estado + LSN 4"] --> Cobre["Segmentos com maior<br/>LSN <= 4 são descartáveis"]
    Proximo --> Replay["Na abertura:<br/>snapshot + segmentos > LSN 4"]
    Cobre --> Replay
```

## Snapshot atômico

O snapshot é um arquivo binário com:

| Campo | Tamanho | Descrição |
| --- | --- | --- |
| `magic` | 4 | `ARMS` |
| `ultimo_lsn` | 8 | último LSN coberto |
| `quantidade` | 4 | número de chaves |
| entradas | variável | `chave_len u16`, chave, `valor_len u32`, valor |
| `crc32c` | 4 | checksum de tudo antes dele |

A troca do arquivo segue a receita da Aula 1: escreve em
`snapshot.bin.tmp`, chama `sync_all`, renomeia para `snapshot.bin` e
sincroniza o diretório. Uma queda antes do `rename` deixa o snapshot antigo
intacto; depois do `rename`, o novo já está inteiro. Não existe estado em que
o arquivo final tenha metade do conteúdo.

O snapshot só pode ser tirado com o escritor parado ou segurando o mesmo lock
das escritas. Se uma operação entrar entre a cópia do mapa e a gravação do
`ultimo_lsn`, o snapshot diria cobrir uma operação que não contém. No
`armazem-persist`, tirar snapshot acontece sob o mesmo `Mutex` que serializa
`put` e `delete`.

## Replay e descarte seguro

A sequência de abertura é:

1. se existe `snapshot.bin`, decodifica e valida o CRC; carrega o mapa e o
   LSN coberto;
2. lista os segmentos em ordem de id;
3. lê cada segmento tolerando truncamento apenas no último;
4. aplica os registros com LSN maior que o último aplicado;
5. abre um segmento novo para as próximas escritas.

Se um segmento do meio estiver truncado, não é queda normal: o writer só abre
o próximo depois de fechar e sincronizar o anterior. Abertura falha com erro
claro. Se o último segmento estiver truncado, o leitor corta o arquivo no
último registro válido (`set_len`) e segue; aqueles bytes nunca chegaram a
ser confirmados.

Depois de gravar o snapshot, os segmentos cujo maior LSN é menor ou igual ao
LSN do snapshot podem ser apagados. Se a queda acontecer depois do `rename`
do snapshot e antes de apagar, a próxima abertura encontra o snapshot novo e
os segmentos antigos; o replay ignora tudo que já está coberto. É essa
idempotência que permite fazer o descarte em qualquer momento posterior, sem
correr atrás de uma transação de exclusão.

## Exemplo executável

<InteractiveCodeSnippet
    src="code/mod23/recuperacao.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
segmentos antes do snapshot: [1, 2]
segmentos descartados: [1, 2]
snapshot: lsn=4, chaves=4
segmento ativo: 3
replay aplicou 1 registro(s), ultimo_lsn=5
estado recuperado: a=1 b=2 c=3 d=4 e=5
replay com segmentos antigos: 1 registro(s) novo(s)
```

O exemplo simula o disco em memória para ser determinístico. As regras são as
mesmas de arquivos reais: limite de tamanho para rotacionar, snapshot com LSN,
segmento novo depois do snapshot e replay que ignora LSN já coberto.

## Erros comuns

- **Apagar o segmento antes de o snapshot estar durável.** Se o snapshot
  ainda está no cache e a máquina cai, sobram só segmentos já removidos.
  Sempre `sync_all` do snapshot, `rename`, sincronizar diretório e só então
  descartar.
- **Guardar no snapshot o LSN errado.** O LSN precisa ser o da última operação
  incluída na cópia do mapa, não o próximo a ser atribuído. Errar por um faz
  o replay pular uma escrita ou aplicar duas vezes uma operação não
  idempotente.
- **Tratar segmento antigo truncado como queda normal.** Só o último segmento
  pode ter corte de cauda. Segmento do meio truncado indica perda de arquivo
  ou gravação fora de ordem.
- **Assumir que a ordem dos LSN é a ordem dos arquivos.** A leitura ainda
  valida o LSN contra o último aplicado; o id do arquivo não substitui essa
  verificação.

## Resumo

Segmentos limitam o tamanho de cada arquivo do WAL e ordenam a leitura.
Snapshot é uma fotografia atômica do estado com o último LSN coberto. A
abertura carrega o snapshot e reproduz segmentos, ignorando registros já
cobertos. Truncamento só é aceito na cauda do último segmento; segmento
coberto pode ser apagado depois que o snapshot está durável.

<LessonComplete
    moduleId="rust-advanced-module-5"
    lessonId="3-segmentos-recuperacao"
/>
