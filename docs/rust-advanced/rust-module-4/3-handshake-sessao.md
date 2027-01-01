---
sidebar_position: 3
sidebar_label: 3. Handshake e sessão
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Handshake de versão, sessão e compatibilidade

## Objetivo

- negociar a versão do protocolo com `HELLO` e `WELCOME` por faixa de versões;
- recusar versões sem interseção com um erro estruturado e fechar a conexão;
- modelar a conexão como máquina de estados (`AguardandoHandshake`, `Pronta`,
  `Fechada`);
- explicar quando um erro fecha a conexão e quando só responde e continua;
- correlacionar respostas com requisições pelo `id` e limitar o pipeline.

<LessonFigure
    name="match"
    alt="Ferris operando uma máquina de triagem que separa conexões por versão e estado, representando a negociação de versão e a máquina de estados da sessão."
    caption="Antes de qualquer operação, cliente e servidor combinam a versão; depois, cada sessão só aceita os estados válidos."
    size="small"
    align="right"
/>

O cabeçalho já tem um campo `versao`, mas isso não basta. Se o cliente abrir a
conexão já mandando `GET` com versão 2 e o servidor só entender a versão 1,
quem descobre o problema? E se os dois falarem versões diferentes de `PUT`,
com campos em posições diferentes? O handshake existe para resolver isso
**antes** de qualquer requisição de dados.

## Versão 0 e a negociação

O campo `versao` vale `0` apenas no `HELLO`. Ele significa "ainda não há
versão combinada". O payload do `HELLO` traz duas versões:

- `min`: a menor versão que o cliente aceita;
- `max`: a maior versão que o cliente aceita.

O servidor tem a própria faixa, por exemplo `1..=2`. Ele calcula a interseção e
escolhe a **maior** versão presente nos dois lados. Se a interseção for vazia,
responde `ERRO` com código `VERSAO_NAO_SUPORTADA` e fecha. Se houver, responde
`WELCOME` com a versão escolhida no cabeçalho e no payload, junto com o limite
de quadro que aceita.

```mermaid
sequenceDiagram
    accTitle: Handshake com sucesso e com falha
    accDescr: Cliente envia HELLO versão zero com faixa de versões. Na faixa com interseção o servidor responde WELCOME com a maior versão comum e as requisições seguem. Sem interseção o servidor responde ERRO de versão não suportada e fecha.
    participant C as Cliente
    participant S as Servidor
    Note over C,S: caso 1: faixas 1..=3 e 1..=2
    C->>S: HELLO (versao=0, min=1, max=3, id=1)
    S->>C: WELCOME (versao=2, id=1, max_quadro=1048576)
    C->>S: GET (versao=2, id=2, chave=sku-1)
    S->>C: VALOR (versao=2, id=2, valor=abc)
    Note over C,S: caso 2: faixas 3..=4 e 1..=2
    C->>S: HELLO (versao=0, min=3, max=4, id=1)
    S->>C: ERRO (versao=0, id=1, codigo=2, "servidor suporta 1..=2")
    S--xC: fecha a conexão
```

Negociar pela maior versão em comum é o que permite evoluir o protocolo sem
atualizar cliente e servidor no mesmo instante. Um cliente novo que aceita
`1..=2` conversa com um servidor antigo que só entende `1` e com um servidor
novo que entende `1..=2`; nos dois casos a versão escolhida é a maior que os
dois entendem.

## A máquina de estados da conexão

Cada conexão começa em `AguardandoHandshake`. Nesse estado, só `HELLO` com
versão `0` é aceito. Qualquer outro quadro, inclusive um `GET` com versão 1
"já pronta", gera `HANDSHAKE_OBRIGATORIO` e fecha a conexão: o cliente ainda
não provou que fala uma versão que o servidor entende.

```mermaid
stateDiagram-v2
    accTitle: Estados da conexão do armazem
    accDescr: A conexão começa aguardando handshake. Um HELLO com versão compatível leva a pronta. Um HELLO sem interseção, um quadro fora de ordem antes do handshake ou uma versão errada depois levam a fechada. Em pronta, requisições válidas são processadas e opcode desconhecido responde erro sem fechar.
    [*] --> AguardandoHandshake
    AguardandoHandshake --> Pronta: HELLO com versao em comum
    AguardandoHandshake --> Fechada: outro quadro ou faixa sem interseção
    Pronta --> Pronta: GET, PUT, DELETE ou SCAN
    Pronta --> Pronta: opcode desconhecido (responde ERRO)
    Pronta --> Fechada: HELLO de novo ou versao diferente
    Fechada --> [*]
```

O exemplo abaixo implementa a negociação como função pura e a máquina de
estados como um `enum`. Repare que a decisão de fechar vem junto com a
resposta: não adianta responder o erro e continuar lendo uma sessão que já
violou o contrato.

<InteractiveCodeSnippet
    src="code/mod22/handshake.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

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

No exemplo, o servidor suporta `1..=2` para mostrar a escolha da maior versão.
No laboratório, a versão 1 é a única implementada; a faixa `1..=1` continua
funcionando e o teste de `1..=2` já exercita a negociação.

## Erro que fecha e erro que continua

Nem todo erro é igual. A diferença está em saber ou não onde o próximo quadro
começa:

| Situação | Resposta | Fecha? | Por quê |
| --- | --- | --- | --- |
| `GET` antes do `HELLO` | `HANDSHAKE_OBRIGATORIO` | sim | a sessão ainda não existe |
| `HELLO` sem versão em comum | `VERSAO_NAO_SUPORTADA` | sim | não há formato combinado para continuar |
| `HELLO` repetido com sessão pronta | `PAYLOAD_INVALIDO` | sim | muda o contrato no meio da conversa |
| requisição com versão diferente da negociada | `PAYLOAD_INVALIDO` | sim | o layout do quadro não é mais confiável |
| opcode desconhecido | `OPCODE_DESCONHECIDO` | não | o cabeçalho foi entendido e o próximo quadro começa no lugar certo |
| payload de `PUT` malformado | `PAYLOAD_INVALIDO` | não | o quadro chegou inteiro; só o conteúdo está errado |
| magic inválido ou tamanho acima do limite | `ERRO` e fecha | sim | não dá para confiar em nada depois disso |

O caso do opcode desconhecido é a base da extensão compatível: um cliente
mais novo pode enviar uma operação que o servidor ainda não conhece, receber
um erro claro e continuar usando as operações que existem. Já um erro de
enquadramento (magic errado, tamanho absurdo, quadro truncado) impede saber
onde o próximo quadro começa, então só resta fechar.

## Sessão, `id` e pipeline

Depois do `WELCOME`, a conexão carrega um pequeno estado de sessão:

- a versão negociada, que é conferida em todo quadro recebido;
- o limite de quadro anunciado no `WELCOME`;
- o próximo `id` do cliente e o conjunto de requisições em voo.

O `id` permite **pipeline**: o cliente envia as requisições 1, 2 e 3 sem
esperar a resposta da 1. O servidor da versão 1 processa em ordem e responde
na mesma ordem, mas o cliente identifica cada resposta pelo `id`, e não pela
posição. Um cliente não deve reutilizar um `id` enquanto a resposta daquele
`id` não chegou.

Pipeline melhora a latência em rede com ida e volta alta, mas também cria um
risco: um cliente mal-intencionado pode enviar milhares de requisições sem ler
as respostas. Por isso a janela é limitada. O cliente não deixa passar de, por
exemplo, 32 requisições sem resposta, e o servidor para de ler quando a fila
de escrita da conexão enche. A Aula 4 trata dessa contrapressão.

## Compatibilidade entre versões

A regra prática para evoluir o protocolo sem quebrar clientes antigos:

1. **Nunca mude o significado de um campo existente.** Um `tamanho` que virasse
   "tamanho mais cabeçalho" na versão 2 quebraria a versão 1.
2. **Campo novo entra como opcional e é ativado por `flags`.** Quem não conhece
   o bit ignora o campo extra, desde que o payload continue do mesmo tamanho.
3. **Operação nova ganha opcode novo.** Cliente novo com servidor antigo
   recebe `OPCODE_DESCONHECIDO`, não corrupção.
4. **Mudança incompatível exige versão maior.** Se o layout de `PUT` mudar, a
   versão 2 tem outro formato e o handshake decide qual usar.
5. **O servidor só aceita versões que implementa.** Não tente "adivinhar" a
   versão de um quadro pelo tamanho; pergunte no handshake.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| cliente antigo quebra depois de atualizar o servidor | mudança incompatível sem subir versão | versionar o formato e negociar no `HELLO` |
| servidor aceita `GET` antes do `HELLO` | máquina de estados não valida o estado atual | só aceitar `HELLO` em `AguardandoHandshake` |
| erro de versão deixa a conexão aberta e dessincronizada | respondeu `ERRO` mas não fechou | fechar sempre que o enquadramento ou a versão forem duvidosos |
| resposta vai para o pedido errado | cliente casa resposta por posição e há pipeline | casar pelo `id` e limitar requisições em voo |
| `HELLO` com `min > max` é aceito | faltou validar a faixa | rejeitar com `PAYLOAD_INVALIDO` |

## Resumo

- `HELLO` usa versão `0` e traz a faixa de versões aceitas pelo cliente; o
  servidor escolhe a maior versão em comum e responde em `WELCOME`.
- Sem interseção, o servidor responde `VERSAO_NAO_SUPORTADA` e fecha.
- A conexão tem três estados: aguardando handshake, pronta e fechada.
- Erro de enquadramento, versão ou ordem fecha a conexão; opcode desconhecido
  e payload inválido de uma requisição bem enquadrada podem só gerar `ERRO`.
- O `id` correlaciona respostas e permite pipeline com janela limitada.
- Evolução compatível adiciona campos opcionais por `flags` e opcodes novos;
  mudança incompatível sobe a versão.

A próxima aula cuida do que acontece quando os bytes chegam devagar, quando o
receptor não acompanha o emissor e quando um lado fecha a escrita no meio da
conversa.

<LessonComplete
    moduleId="rust-advanced-module-4"
    lessonId="3-handshake-sessao"
/>
