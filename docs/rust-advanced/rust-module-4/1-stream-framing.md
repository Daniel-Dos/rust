---
sidebar_position: 1
sidebar_label: 1. Do stream ao frame
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Do stream ao frame

## Objetivo

- explicar por que TCP é um fluxo de bytes e não uma fila de mensagens;
- comparar TCP e UDP pelo que cada um garante;
- reconhecer os três framing mais comuns e escolher um para o protocolo;
- implementar um decodificador por prefixo de tamanho que aceita pedaços
  arbitrários;
- rejeitar um quadro grande demais antes de alocar memória para o payload.

<LessonFigure
    name="rapido"
    alt="Ferris ao lado de um fluxo contínuo de bytes soltos, sem envelopes, representando o TCP sem fronteiras de mensagem."
    caption="O TCP entrega bytes na ordem, mas não avisa onde uma mensagem termina e a próxima começa."
    size="small"
    align="right"
/>

O `armazem-server` do Módulo 03 lê texto até encontrar `\n` e trata cada linha
como um comando. Isso funciona enquanto o cliente combina enviar linha inteira
e nada mais. Na rede real, um `write` de 20 bytes pode chegar em três `read`s,
e dois `write`s seguidos podem chegar em um único `read`. O protocolo textual
só não quebrava porque procurava o delimitador no buffer.

Neste módulo o `armazem` ganha um protocolo binário. Antes de escolher o
formato dos campos, é preciso resolver o problema anterior a ele: **como o
receptor descobre onde cada mensagem começa e termina?**

## TCP entrega um stream, UDP entrega datagramas

A diferença prática entre os dois protocolos começa no que cada um entrega à
aplicação:

| Característica | TCP | UDP |
| --- | --- | --- |
| Unidade entregue | fluxo de bytes | datagrama |
| Fronteira de mensagem | não preserva | preserva uma por `send`/`recv` |
| Ordem | garante a ordem dos bytes | não garante |
| Entrega | retransmite e garante, enquanto a conexão viver | pode perder, duplicar ou reordenar |
| Controle de fluxo | janela, retransmissão, congestionamento | não existe |
| Uso típico | protocolo de aplicação com sessão | consulta única, telemetria, jogos, DNS |

Um `send` no UDP vira um datagrama: ou chega inteiro, ou não chega. No TCP,
não existe correspondência entre chamadas de `write` de um lado e de `read` do
outro. Veja o que pode acontecer com dois `write`s do cliente:

```mermaid
sequenceDiagram
    accTitle: Dois writes viram três reads no TCP
    accDescr: O cliente escreve dois quadros. O fluxo TCP entrega os bytes em três reads, misturando o fim do primeiro quadro com o começo do segundo.
    participant C as Cliente
    participant T as Fluxo TCP
    participant S as Servidor
    C->>T: write(quadro 1)
    C->>T: write(quadro 2)
    Note over T: o TCP só garante a ordem dos bytes
    T->>S: read 1: 3 bytes do quadro 1
    T->>S: read 2: fim do quadro 1 + começo do quadro 2
    T->>S: read 3: resto do quadro 2
```

Por isso o servidor não pode tratar cada `read` como uma mensagem. Ele precisa
de uma regra de **framing**: uma convenção no próprio fluxo de bytes que diga
onde cada quadro termina. Essa regra é do protocolo, não do sistema
operacional.

## Três jeitos de marcar o fim de um quadro

Há três famílias clássicas de framing, cada uma com um trade-off diferente:

| Framing | Como funciona | Vantagem | Limitação |
| --- | --- | --- | --- |
| tamanho fixo | todo quadro tem N bytes | leitura simples | desperdiça espaço ou limita o payload |
| delimitador | um byte ou sequência marca o fim | fácil de inspecionar | o payload não pode conter o delimitador sem escape |
| prefixo de tamanho | os primeiros bytes dizem o tamanho do que vem | aceita payload binário arbitrário | precisa de limite máximo e de um decodificador que acumule bytes |

O protocolo do `armazem` usa **prefixo de tamanho**: todo quadro começa com um
cabeçalho de tamanho fixo, e o último campo do cabeçalho diz quantos bytes de
payload vêm depois. O payload pode ser qualquer sequência de bytes, inclusive
zeros, `\n` ou UTF-8 inválido.

```text
+----------------+---------------------------+
| tamanho (4 B)  | payload (tamanho bytes)   |
+----------------+---------------------------+
```

No protocolo completo da Aula 2, o prefixo faz parte de um cabeçalho de 16
bytes com magic, versão, opcode, flags e id. O princípio é o mesmo: primeiro
leio um tamanho conhecido, depois leio exatamente aquele tanto de payload.

## Um decodificador incremental

O exemplo abaixo simula dois `write`s do cliente e quatro `read`s do servidor.
O decodificador guarda o que sobrou de um read incompleto e só devolve um
quadro quando tem o cabeçalho e o payload inteiros.

<InteractiveCodeSnippet
    src="code/mod22/framing.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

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

Três detalhes do exemplo valem para qualquer protocolo real:

1. **O buffer é do decodificador, não do `read`.** Um read pode trazer o fim de
   um quadro e o começo do próximo; o que sobra fica no buffer para a próxima
   chamada.
2. **O limite é checado antes de esperar o payload.** Se o campo de tamanho
   dissesse 4 GiB, guardar esses bytes para depois checar seria um ataque de
   memória. O exemplo rejeita `MAX_QUADRO + 1` assim que lê o prefixo.
3. **O limite vale para o quadro inteiro.** Decide se `MAX_QUADRO` inclui ou
   não o cabeçalho e documenta isso. No protocolo do `armazem`, o limite de
   1 MiB inclui os 16 bytes do cabeçalho.

:::info[E se o cliente fechar a conexão no meio de um quadro?]
Se o `read` devolve zero (EOF) e ainda há bytes no buffer do decodificador, o
fluxo terminou no meio de um quadro. Isso é **truncamento**, não fim normal. O
tratamento certo é reportar erro e descartar a conexão. A Aula 4 trata disso
junto com o half-close.
:::

## Escolhas que o framing não resolve sozinho

O prefixo de tamanho resolve a fronteira, mas ainda deixa perguntas para o
cabeçalho:

- **endianness:** em que ordem os bytes de um `u32` são escritos?
- **versão:** cliente e servidor podem falar versões diferentes do formato?
- **tipo de mensagem:** como distinguir `GET` de `PUT`?
- **correlação:** se o cliente enviar várias requisições antes de ler as
  respostas, como sabe qual resposta é de qual pedido?
- **limites:** qual é o maior payload aceito e quem paga por ele?

As próximas três aulas respondem essas perguntas com um cabeçalho fixo, um
handshake de versão e um `id` de requisição. Antes de avançar, garanta que o
decodificador incremental ficou claro: é ele que aparece em todo o resto do
módulo.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| funciona em `localhost` e quebra em rede real | tratar cada `read` como uma mensagem | usar decodificador incremental com buffer |
| mensagem cortada no meio | `read` devolve menos que o pedido; é normal | acumular até completar o quadro |
| memória cresce com entrada hostil | alocar o payload antes de validar o tamanho | checar o limite no cabeçalho, antes de esperar o resto |
| segundo quadro some | o `read` trouxe dois quadros e o código usou só o primeiro | devolver uma lista de quadros ou manter uma fila |
| payload com `\n` ou zero quebra o parser | framing por delimitador com payload binário | usar prefixo de tamanho |

## Resumo

- TCP é fluxo de bytes: ordem garantida, fronteiras não garantidas. UDP
  preserva datagramas, mas não garante entrega nem ordem.
- Framing é uma regra do protocolo para achar o fim de cada quadro. O
  `armazem` usa prefixo de tamanho.
- O decodificador acumula bytes parciais em um buffer e só entrega quadros
  completos.
- O tamanho máximo é validado antes de alocar ou esperar pelo payload.
- EOF com bytes pendentes é truncamento; EOF com buffer vazio é fim normal.

Na próxima aula você define o cabeçalho de 16 bytes, os opcodes e os payloads
de `GET`, `PUT`, `DELETE` e `SCAN`.

<LessonComplete
    moduleId="rust-advanced-module-4"
    lessonId="1-stream-framing"
/>
