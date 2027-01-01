---
sidebar_position: 4
sidebar_label: 4. I/O robusto
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# I/O parcial, timeout, backpressure e half-close

## Objetivo

- distinguir leitura curta de EOF e saber o que `read_exact` e `write_all`
  realmente garantem;
- escolher timeouts separados para handshake, ociosidade e escrita;
- aplicar backpressure com fila de escrita limitada, sem acumular memória;
- reconhecer um ataque de lentidão (slowloris) e conter o custo;
- tratar half-close corretamente, separando fim normal de truncamento.

<LessonFigure
    name="owner"
    alt="Ferris administrando baldes com cadeados e uma comporta de capacidade limitada, representando fila de escrita limitada e controle de acesso aos recursos da conexão."
    caption="Timeouts e fila limitada são decisões explícitas: uma conexão lenta não pode consumir memória sem limite."
    size="small"
    align="right"
/>

Um protocolo correto no papel ainda falha se o código de I/O assume que o
mundo é síncrono e generoso. O cliente pode enviar um byte por segundo, o
receptor pode parar de ler, a rede pode cair no meio de um quadro e um dos
lados pode fechar a escrita enquanto ainda espera respostas. Esta aula trata
desses casos com o codec da Aula 2 e o estado de sessão da Aula 3.

## Leitura curta e escrita curta

`Read::read(&mut buf)` devolve quantos bytes foram lidos, de `0` até
`buf.len()`. Devolver menos do que o buffer cabe é normal: o socket pode ter
recebido menos bytes naquele instante. `Ok(0)` só acontece no fim do fluxo
(EOF). Já `Write::write(&buf)` pode escrever só um pedaço do que foi oferecido;
o restante precisa ser reenviado.

| Chamada | O que faz | Quando devolve erro |
| --- | --- | --- |
| `read` | lê o que houver, até o tamanho do buffer | erro de rede, timeout ou interrupção |
| `read_exact` | repete `read` até completar o buffer | EOF antes de completar (`UnexpectedEof`) |
| `write` | tenta escrever e devolve quantos bytes aceitou | erro de rede ou timeout |
| `write_all` | repete `write` até enviar tudo | erro de rede ou timeout, sem dizer quanto saiu |

`read_exact` e `write_all` simplificam o loop, mas não mudam o contrato da
rede. `write_all` terminar significa que os bytes foram entregues ao buffer do
sistema operacional, não que o servidor os leu, processou ou respondeu. E
`read_exact` em um quadro completo não impede que o próximo `read` traga bytes
do quadro seguinte.

Por isso o decodificador da Aula 2 é melhor que `read_exact`: ele aceita
qualquer pedaço, não assume que o próximo `read` pertence ao quadro atual e
devolve todos os quadros que couberem no buffer.

## Três timeouts diferentes

Um timeout só faz sentido se disser **o que** ele limita. No `armazem`:

| Timeout | Limita | Valor de partida | O que acontece ao estourar |
| --- | --- | --- | --- |
| handshake | tempo entre aceitar e receber `HELLO` + `WELCOME` | 1 s | fecha a conexão antes de criar sessão |
| ociosidade | tempo sem nenhum byte novo em uma conexão pronta | 30 s | fecha conexão parada, libera recursos |
| escrita | tempo para um `write` aceitar bytes | 1 s | cliente lento demais; fecha e descarta a fila |
| operação | orçamento total de uma requisição | definido pelo chamador | responde `ERRO` ou cancela, sem deixar a conexão presa |

O timeout de ociosidade não deve ser confundido com o timeout de uma
requisição lenta: um `SCAN` grande pode demorar mais que o intervalo entre
bytes, mas enquanto o cliente está esperando a resposta a conexão não está
"ociosa". Escolha o timeout pelo efeito que a espera tem no servidor. Um
handshake sem prazo é um convite a slowloris: o atacante abre conexões e
manda um byte a cada dez segundos.

## Backpressure: quem para de ler quando o outro não acompanha

O cliente pode enviar requisições mais rápido do que o servidor processa, e o
servidor pode responder mais rápido do que o cliente lê. Sem limite, algum
buffer cresce até acabar a memória. **Backpressure** é a decisão de parar de
consumir quando a fila de saída está cheia, em vez de continuar lendo e
acumulando.

```mermaid
flowchart LR
    accTitle: Backpressure da conexão ao store
    accDescr: O cliente escreve no socket. O servidor lê requisições e processa no store. As respostas entram em uma fila limitada por conexão. Enquanto o cliente lê as respostas, a fila esvazia e o servidor volta a ler. Se o cliente para de ler, a fila enche, o servidor para de ler requisições e a janela TCP do cliente fecha.
    C["Cliente"] -->|"requisições"| TCP["Socket TCP"]
    TCP -->|"lê quando há espaço"| S["Servidor"]
    S -->|"GET/PUT/DELETE/SCAN"| A["Armazem"]
    A -->|"respostas"| F["Fila de escrita<br/>limitada por conexão"]
    F -->|"write_all"| TCP
    TCP -->|"respostas"| C
```

No exemplo abaixo, a fila aceita no máximo 2 quadros. Quando o terceiro chega,
`enfileirar` devolve erro em vez de crescer. Em um servidor real, esse erro
vira uma decisão: parar de ler daquele socket até a fila esvaziar, e não
responder `ERRO` no meio de uma resposta que ainda nem saiu. A consequência
chega ao cliente pelo próprio TCP: a janela de recepção fecha e o `write` do
cliente bloqueia ou fica pendente. É a contrapressão subindo a pilha.

O tamanho da fila é uma escolha de operação. Fila grande demais só transfere o
problema para a memória; pequena demais derruba conexões legítimas com picos
curtos. Comece com algo como 64 KiB por conexão e meça.

## Half-close: fechar a escrita sem fechar a leitura

`TcpStream::shutdown(Shutdown::Write)` envia um FIN: o lado que chamou não
escreve mais nada, mas a leitura continua funcionando. Do outro lado, o
próximo `read` devolve `0` depois de entregar todos os bytes já enviados.
Esse é o half-close. Ele é útil quando o cliente já mandou todas as
requisições e quer sinalizar "acabou", mas ainda espera as respostas ou os
eventos de um stream.

```mermaid
sequenceDiagram
    accTitle: Half-close com respostas pendentes
    accDescr: O cliente envia um GET e fecha a escrita. O servidor lê o GET, responde, vê EOF no próximo read, termina as respostas pendentes e só então fecha a conexão.
    participant C as Cliente
    participant S as Servidor
    C->>S: GET id=7
    C->>S: shutdown(Write) envia FIN
    Note over S: lê o GET, processa e enfileira a resposta
    S->>C: VALOR id=7
    S->>S: próximo read devolve 0 (EOF)
    Note over S: buffer vazio: fim normal da entrada
    S-->>C: fecha a conexão depois de esvaziar a fila
```

A regra para o servidor é:

- `read` devolveu `0` e o decodificador tem **zero** bytes pendentes: o cliente
  terminou de enviar. Processe e responda o que já foi recebido, esvazie a
  fila de escrita e feche.
- `read` devolveu `0` e o decodificador tem **algum** byte pendente: o cliente
  fechou no meio de um quadro. É truncamento. Não existe requisição completa
  para responder; registre o erro, descarte a conexão e não tente "consertar"
  o quadro com os bytes que faltam.

Chamadas de `shutdown` não descartam dados já enfileirados no socket; o FIN
vem depois deles. Mas no servidor a ordem é sua responsabilidade: não feche a
conexão inteira (`Shutdown::Both` ou `drop`) antes de a fila de respostas
esvaziar.

## O exemplo com fila limitada e half-close

<InteractiveCodeSnippet
    src="code/mod22/fluxo.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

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

O `Escritor` do exemplo usa uma fila de duas mensagens e simula um socket que
aceita só 3 bytes por `write`. Dois quadros de 12 bytes cada levam 8 chamadas
de escrita. O ponto didático é que o loop de escrita não pode assumir que uma
chamada esvazia a fila: ele escreve o que couber, tira da frente o que saiu e
deixa o resto para o próximo evento de "socket pronto para escrita".

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| conexão trava para sempre | `read` sem timeout em conexão ociosa | timeout de ociosidade e de handshake |
| memória sobe sem parar | respostas enfileiradas sem limite | fila limitada e parar de ler quando encher |
| cliente lento derruba todos | uma thread ou task bloqueada em `write_all` sem limite | timeout de escrita e fila por conexão |
| slowloris ocupa todas as conexões | quadro enorme ou handshake sem prazo | limite de quadro validado cedo e timeout de handshake |
| resposta chega depois do FIN do servidor | servidor fechou antes de esvaziar a fila | drenar a fila de escrita antes de fechar |
| truncamento tratado como requisição vazia | EOF com bytes no decodificador | checar `pendentes() > 0` e reportar erro |

## Resumo

- `read` curto é normal; `Ok(0)` é EOF. `read_exact` e `write_all` escondem o
  loop, mas não criam fronteiras de mensagem nem confirmam processamento.
- Use timeouts separados para handshake, ociosidade, escrita e orçamento da
  operação.
- Backpressure é fila limitada mais a decisão de parar de ler quando ela enche;
  o TCP propaga a pressão ao cliente.
- Half-close fecha só a escrita: o EOF depois dos quadros completos é fim
  normal; EOF com bytes pendentes é truncamento.
- Antes de fechar, esvazie a fila de respostas.

A última aula junta tudo em testes determinísticos com fluxo simulado e na
integração do codec com o servidor e o cliente.

<LessonComplete
    moduleId="rust-advanced-module-4"
    lessonId="4-io-robusto"
/>
