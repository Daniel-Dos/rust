---
sidebar_position: 2
sidebar_label: 2. Codec binário
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Codec binário do protocolo

## Objetivo

- definir um cabeçalho fixo com magic, versão, opcode, flags, id e tamanho;
- codificar inteiros em big-endian e payloads com campos prefixados por
  comprimento;
- escrever as funções de ida e volta de `GET`, `PUT`, `DELETE` e `SCAN`;
- explicar por que o decodificador precisa rejeitar bytes sobrando e tamanhos
  fora do limite;
- tratar erros do protocolo como respostas estruturadas, não como panic.

<LessonFigure
    name="quadro-negro"
    alt="Ferris apontando para um quadro-negro com o cabeçalho de 16 bytes e campos de um quadro binário, representando o contrato do codec."
    caption="O codec é a única camada que traduz entre `Quadro` e bytes; o cabeçalho e os payloads seguem a mesma convenção big-endian."
    size="small"
    align="right"
/>

Na Aula 1 o framing resolveu onde cada quadro termina. Agora os bytes dentro
do quadro ganham significado. O codec é a única parte do sistema que sabe
converter `Quadro` em bytes e bytes em `Quadro`; nem o servidor nem o cliente
deveriam sair montando `to_be_bytes` pelo caminho.

## O cabeçalho de 16 bytes

Todo quadro, dos dois lados, começa com os mesmos 16 bytes:

| Deslocamento | Campo | Tamanho | Para que serve |
| --- | --- | --- | --- |
| 0 | `magic` | 4 | constante `ARMZ` (`41 52 4D 5A`); pega lixo ou protocolo errado cedo |
| 4 | `versao` | 1 | versão do protocolo; `0` só no `HELLO` |
| 5 | `opcode` | 1 | diz como interpretar o payload |
| 6 | `flags` | 2 | bits opcionais; reservado para extensões compatíveis |
| 8 | `id` | 4 | correlação entre requisição e resposta |
| 12 | `tamanho` | 4 | bytes do payload; não inclui o cabeçalho |
| 16 | `payload` | `tamanho` | campos do opcode; inteiros em big-endian, chaves e valores como bytes crus |

Todos os inteiros vão em **big-endian** (ordem de rede), com `to_be_bytes` para
escrever e `from_be_bytes` para ler. A escolha é convenção: o que importa é
que os dois lados usem a mesma e que o formato esteja documentado. Um `u16` em
big-endian ocupa sempre 2 bytes, um `u32` ocupa sempre 4, independentemente da
arquitetura de quem compila.

O campo `id` é escolhido pelo cliente e repetido pelo servidor na resposta. O
zero pode ser usado em mensagens que não respondem a uma requisição, como um
`HELLO`; requisições de dados usam ids diferentes.

## Opcodes e payloads da versão 1

A versão 1 define opcodes de controle, de dados e de resposta; o payload de
cada um é:

| Opcode | Nome | Direção | Payload |
| --- | --- | --- | --- |
| `0x01` | `HELLO` | cliente para servidor | `min u8`, `max u8` |
| `0x02` | `WELCOME` | servidor para cliente | `versao u8`, `max_quadro u32` |
| `0x10` | `GET` | cliente para servidor | `chave_len u16`, `chave` |
| `0x11` | `PUT` | cliente para servidor | `chave_len u16`, `chave`, `valor_len u32`, `valor` |
| `0x12` | `DELETE` | cliente para servidor | `chave_len u16`, `chave` |
| `0x13` | `SCAN` | cliente para servidor | `cursor u32`, `limite u16` |
| `0x80` | `OK` | servidor para cliente | vazio |
| `0x81` | `VALOR` | servidor para cliente | `valor_len u32`, `valor` |
| `0x82` | `PAGINA` | servidor para cliente | `proximo u32`, `quantidade u16`, itens |
| `0x83` | `ERRO` | servidor para cliente | `codigo u16`, mensagem em UTF-8 até o fim |

Cada item de `PAGINA` repete o formato de `PUT`: `chave_len u16`, `chave`,
`valor_len u32`, `valor`. Chaves e valores são bytes arbitrários; o protocolo
não exige UTF-8 para eles. Só a mensagem textual de `ERRO` é UTF-8, porque
existe para ser lida por uma pessoa.

O `SCAN` pagina com `cursor`. Na versão 1 o cursor é um deslocamento na ordem
ordenada das chaves: `0` começa do início, `proximo` na resposta diz onde
continuar e `0` significa que acabou. O `limite` precisa ficar entre `1` e
`64`; assim toda resposta de página cabe em um quadro pequeno e o cliente não
consegue pedir o banco inteiro de uma vez.

:::info[Por que não usar JSON ou bincode?]
JSON é fácil de depurar, mas paga texto, aspas e parsing em cada campo. Um
formato binário próprio, com cabeçalho fixo e campos de tamanho explícito, é
determinístico, aceita bytes arbitrários e tem custo previsível. Crates como
`postcard` ou `bincode` resolvem o mesmo problema, mas escondem o layout; aqui
o layout é o assunto da aula. Em produção, escolha uma crate madura se não
houver requisito de compatibilidade com um formato já existente.
:::

## O decodificador como máquina de estados

O decodificador nunca tem o quadro inteiro de uma vez. Ele recebe bytes aos
poucos e mantém o que ainda não formou um quadro completo. O estado pode ser
pensado assim:

```mermaid
stateDiagram-v2
    accTitle: Estados do decodificador incremental
    accDescr: O decodificador acumula bytes até ter 16 para o cabeçalho, valida magic e limite, acumula o payload até o tamanho declarado e então entrega um quadro pronto, voltando ao início para o próximo.
    [*] --> Cabecalho
    Cabecalho --> Cabecalho: menos de 16 bytes
    Cabecalho --> Erro: magic invalido ou tamanho acima do limite
    Cabecalho --> Payload: cabecalho valido e tamanho maior que zero
    Cabecalho --> Pronto: tamanho igual a zero
    Payload --> Payload: ainda faltam bytes
    Payload --> Pronto: payload completo
    Pronto --> Cabecalho: entrega o quadro
    Erro --> [*]
```

No código, esse estado é só o buffer de bytes mais um laço. A cada chamada de
`alimentar`, o decodificador consome quantos quadros completos existirem,
devolve a lista e guarda o resto.

<InteractiveCodeSnippet
    src="code/mod22/codec.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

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

Repare nos bytes do exemplo: `41 52 4D 5A` é `ARMZ`, `01` é a versão, `11` é
`PUT`, os dois bytes de `flags` são zero, o `id` é `00 00 00 07` e o tamanho é
`00 00 00 0E` (14 bytes de payload). O payload começa com `00 05` (chave de 5
bytes), `73 6B 75 2D 31` (`sku-1`), `00 00 00 03` (valor de 3 bytes) e
`61 62 63` (`abc`).

## Regras de validação do payload

O decodificador de cabeçalho só garante que o quadro chegou inteiro. Quem
interpreta o payload precisa validar de novo:

- **comprimento exato:** depois de ler `chave_len` e `chave`, o campo seguinte
  é `valor_len`; se o payload terminar antes ou sobrar byte no fim, é erro. O
  `Leitor` do exemplo devolve `bytes faltando` ou `bytes sobrando`.
- **soma sem overflow:** `pos + n` usa `checked_add`; um comprimento vindo da
  rede nunca pode causar `panic` por overflow de `usize`.
- **limite por campo:** uma chave cabe em `u16`, mas o valor usa `u32`. Antes
  de converter `u32` para `usize` e antes de alocar, confira se o valor cabe no
  limite do quadro.
- **sem alocação pelo tamanho declarado:** o `Vec::with_capacity` de itens usa
  `quantidade.min(64)`, não a quantidade crua. Um payload malicioso pode dizer
  `quantidade = 65535` sem trazer os itens.
- **erro estruturado:** quando a requisição tem `id`, a resposta de erro repete
  o `id` e leva `codigo u16` mais uma mensagem curta. O cliente decide o que
  fazer pelo código, não pelo texto.

Um código de erro é um contrato. Os usados no laboratório:

| Código | Constante | Quando aparece |
| --- | --- | --- |
| 1 | `HANDSHAKE_OBRIGATORIO` | veio requisição antes do `HELLO` |
| 2 | `VERSAO_NAO_SUPORTADA` | nenhuma versão em comum |
| 3 | `OPCODE_DESCONHECIDO` | opcode fora da versão negociada |
| 4 | `PAYLOAD_INVALIDO` | campos faltando, sobrando ou fora do formato |
| 5 | `QUADRO_GRANDE` | quadro ou página passa do limite |
| 6 | `NAO_ENCONTRADO` | `GET` ou `DELETE` de chave ausente |
| 7 | `LIMITE_INVALIDO` | `SCAN` com limite fora de `1..=64` |
| 8 | `INTERNO` | falha inesperada no servidor |

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| funciona em uma máquina e quebra em outra | um lado usa little-endian | fixar big-endian e usar `to_be_bytes`/`from_be_bytes` |
| chave com acento ou byte zero corrompe o próximo campo | parser trata o payload como texto | comprimento explícito e bytes crus |
| pânico com pacote malformado | `unwrap` em `try_into` ou índice direto | `Leitor` com checagem de limites e erro de protocolo |
| alocação gigante antes de rejeitar | `Vec::with_capacity(tamanho)` vindo da rede | validar contra o limite e limitar a capacidade inicial |
| cliente ignora erro e continua lendo lixo | servidor respondeu `ERRO` mas manteve um estado inconsistente | decidir por erro se a conexão fecha ou continua |

## Resumo

- O cabeçalho tem 16 bytes fixos: `magic`, `versao`, `opcode`, `flags`, `id` e
  `tamanho`; inteiros em big-endian.
- `GET`, `PUT`, `DELETE` e `SCAN` têm payloads com comprimento explícito;
  chaves e valores são bytes arbitrários.
- O decodificador acumula até completar o payload e valida magic e limite
  antes de esperar o resto.
- Payload é validado com comprimento exato, sem overflow e sem confiar em
  quantidades declaradas.
- `ERRO` é um quadro como outro qualquer, com código estável e mensagem curta.

Na próxima aula o cabeçalho ganha vida: como cliente e servidor combinam a
versão antes de trocar requisições.

<LessonComplete
    moduleId="rust-advanced-module-4"
    lessonId="2-codec-binario"
/>
