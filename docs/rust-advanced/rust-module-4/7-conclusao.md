---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 04

O `armazem` deixou de falar linhas de texto e passou a falar quadros binários
versionados. Você começou com o problema de fronteira do TCP, construiu um
codec incremental, negociou versão, tratou I/O parcial e fechou as bordas com
timeouts, fila limitada, backpressure e half-close. O protocolo agora tem
contrato, limites e testes que rodam sem rede.

## O que você aprendeu

- **TCP é stream, não mensagem.** Dois `write`s podem virar três `read`s, e o
  framing é uma regra do protocolo, não do sistema operacional. UDP preserva
  datagramas, mas não garante ordem nem entrega.
- **Framing por tamanho precisa de limite.** O campo de tamanho é validado
  antes de esperar ou alocar o payload; EOF com bytes pendentes é truncamento,
  não fim normal.
- **Codec binário é layout e validação.** Cabeçalho de 16 bytes em big-endian,
  payloads com comprimento explícito, chaves e valores como bytes arbitrários,
  erros estruturados e nenhum `unwrap` em entrada de rede.
- **Handshake resolve versão antes dos dados.** `HELLO` com versão `0` traz a
  faixa aceita, o servidor escolhe a maior versão em comum e responde em
  `WELCOME`; sem interseção, responde erro e fecha.
- **A sessão é uma máquina de estados.** `AguardandoHandshake`, `Pronta` e
  `Fechada`. Erro de enquadramento ou de versão fecha; opcode desconhecido e
  payload inválido de um quadro bem enquadrado podem só responder `ERRO`.
- **I/O tem quatro tempos e um limite.** Timeouts de handshake, ociosidade,
  escrita e operação; fila de escrita limitada para propagar backpressure pelo
  TCP em vez de crescer a memória.
- **Half-close não é fechamento total.** `shutdown(Write)` envia FIN; o lado
  que recebe ainda lê os bytes anteriores, termina as respostas e só então
  fecha. Antes de fechar, drene a fila.
- **Teste de protocolo mora no fluxo simulado.** O codec sem I/O permite testar
  todos os tamanhos de pedaço e todos os pontos de corte em microssegundos; o
  loopback cobre portas, conexões simultâneas e half-close reais.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que tratar cada <code>read</code> como uma mensagem funciona em teste local e quebra na rede?</summary>

Porque o TCP não preserva fronteiras de `write`. Em loopback e com mensagens
pequenas, muitas vezes um `write` vira um `read` por acaso. Na rede, o fluxo
pode ser dividido em pedaços de qualquer tamanho e dois `write`s podem chegar
juntos. O decodificador incremental com buffer e prefixo de tamanho resolve
isso.

</details>

<details>
<summary>2. Por que validar o campo <code>tamanho</code> antes de completar o payload?</summary>

Porque um valor como 4 GiB induziria o servidor a esperar e talvez alocar
memória gigante antes de perceber que o quadro é inválido. O limite faz parte
do contrato e pode ser checado só com os 16 bytes do cabeçalho; entradas acima
dele são rejeitadas na hora.

</details>

<details>
<summary>3. Qual a diferença entre um erro que fecha a conexão e um que só responde <code>ERRO</code>?</summary>

Se o receptor ainda sabe onde o próximo quadro começa, a conexão pode
continuar. É o caso de um opcode desconhecido ou de um payload malformado
dentro de um quadro bem enquadrado. Se magic, tamanho, versão ou ordem do
handshake estão errados, o enquadramento ou o contrato deixam de ser
confiáveis, e o servidor responde o erro e fecha.

</details>

<details>
<summary>4. O que <code>write_all</code> garante quando retorna <code>Ok</code>?</summary>

Que todos os bytes foram aceitos pelo sistema operacional local ao longo de
uma ou mais chamadas de `write`. Não garante que o par remoto recebeu, leu,
processou ou respondeu. Confirmação de processamento só vem com a resposta do
protocolo.

</details>

<details>
<summary>5. Como funciona a backpressure quando o cliente para de ler as respostas?</summary>

As respostas se acumulam na fila de escrita limitada da conexão. Quando ela
enche, o servidor para de ler novas requisições daquele socket. O cliente
continua escrevendo até a janela de recepção do TCP fechar, e então o `write`
do cliente fica pendente ou bloqueia. A pressão sobe a pilha em vez de virar
memória acumulada no servidor.

</details>

<details>
<summary>6. Por que EOF com o decodificador vazio é diferente de EOF com bytes pendentes?</summary>

No primeiro caso, o cliente enviou quadros completos e fechou a escrita; o
servidor pode drenar as respostas e fechar com normalidade (half-close). No
segundo, o fluxo terminou no meio de um quadro e faltam bytes que nunca vão
chegar. Não há requisição completa para processar: é truncamento e a conexão
deve ser descartada com erro.

</details>

<details>
<summary>7. Por que o cliente deve casar respostas pelo <code>id</code> e não pela posição?</summary>

Porque com pipeline o cliente envia várias requisições antes de ler a primeira
resposta. Na versão 1 o servidor responde em ordem, mas o cliente não deveria
depender disso para identificar o que recebeu, e uma versão futura pode
responder fora de ordem. O `id` é o vínculo explícito entre pedido e resposta.

</details>

## Próximos passos

O `armazem` agora tem um protocolo binário versionado, com codec sem I/O,
handshake, sessão e testes de fluxo simulado. O próximo módulo troca o store
em memória por persistência de baixo nível: WAL com registros e checksum,
segmentos, `fsync`, recuperação e testes de crash. O protocolo desta aula
continua sendo a borda; o que muda é o que acontece antes de responder `OK`.

Consulte a [estrutura da trilha](../estrutura.md), a
[ementa completa](../conteudo.md) e os códigos em
[`static/code/mod22`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod22).

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-advanced-module-4"
    moduleName="Módulo 04: Redes e protocolos binários"
/>

## O que vem depois

O Módulo 05 aprofunda persistência: WAL, checksum, `fsync`, índice e
recuperação. A trilha avançada tem 10 módulos; o projeto final integra todos
os estágios no `armazem` completo.

Até a próxima!
