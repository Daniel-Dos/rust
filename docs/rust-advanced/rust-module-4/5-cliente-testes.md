---
sidebar_position: 5
sidebar_label: 5. Cliente e testes
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Cliente, servidor e testes com fluxo simulado

## Objetivo

- separar o codec do socket e do runtime (estilo sans-I/O);
- testar fragmentação, truncamento e entradas hostis sem abrir porta nem usar
  `sleep`;
- montar um leitor simulado que entrega o stream em pedaços controlados;
- integrar codec, sessão e armazém em um servidor TCP com cliente de teste;
- listar o que precisa ser testado em loopback e o que já foi provado no
  fluxo simulado.

<LessonFigure
    name="erros"
    alt="Ferris diante de uma placa de erro ao lado de fluxos simulados com quadros truncados e pedaços fora de ordem, representando testes de protocolo e detecção de erros."
    caption="O grosso dos testes roda em fluxo simulado: fragmentação, truncamento e entradas hostis sem abrir porta nem usar `sleep`."
    size="small"
    align="right"
/>

As aulas anteriores construíram as peças: framing, codec, handshake e um
escritor com fila limitada. Falta juntá-las e provar que funcionam. A maior
parte dos bugs de protocolo aparece em casos chatos de enquadramento (um byte
por vez, corte no meio, dois quadros colados), não no caminho feliz. Por isso
o grosso dos testes deve rodar sobre um **fluxo simulado**, sem rede de
verdade.

## Codec sans-I/O

A ideia do codec sans-I/O é simples: a biblioteca do protocolo não conhece
`TcpStream`, `mio`, Tokio nem `async`. Ela só converte bytes em quadros e
quadros em bytes. Quem faz I/O é o servidor:

```mermaid
flowchart LR
    accTitle: O codec fica entre o socket e o armazem
    accDescr: O socket entrega bytes ao decodificador, que devolve quadros prontos. A sessao valida handshake e versao. O handler executa GET, PUT, DELETE ou SCAN no armazem e devolve um quadro. O codificador transforma o quadro em bytes para a fila de escrita.
    S["Socket"] -->|"bytes"| D["Decodificador"]
    D -->|"Vec de Quadro"| SES["Sessao<br/>handshake e versao"]
    SES -->|"requisicao validada"| H["Handler<br/>GET, PUT, DELETE, SCAN"]
    H --> A["Armazem"]
    H -->|"Quadro de resposta"| E["Codificador"]
    E -->|"bytes"| F["Fila de escrita"]
    F --> S
```

Ganhos dessa separação:

- **teste determinístico:** para alimentar o decodificador, basta um vetor de
  bytes; não é preciso esperar o sistema operacional entregar nada;
- **mesmo codec em qualquer runtime:** o servidor do laboratório usa o runtime
  do Módulo 03, mas o codec funcionaria igual em Tokio, em `std::net` ou em
  um teste unitário;
- **um lugar para validar:** limites, versão e formato de payload ficam em uma
  biblioteca pequena, fácil de revisar.

## Um leitor simulado

O exemplo usa `std::io::Read` como fronteira. `LeitorSimulado` devolve no
máximo `por_vez` bytes por chamada de `read`, mesmo que o buffer do chamador
seja maior. `ler_tudo` lê até EOF e alimenta o decodificador. O teste percorre
todos os tamanhos de pedaço possíveis para o mesmo stream e exige a mesma
lista de mensagens no fim.

<InteractiveCodeSnippet
    src="code/mod22/teste-fluxo.rs"
    allowExecute={true}
    allowEdit={true} />

Saída do binário:

```text
por_vez= 1: 4 mensagens, todas iguais
por_vez= 2: 4 mensagens, todas iguais
por_vez= 3: 4 mensagens, todas iguais
por_vez= 7: 4 mensagens, todas iguais
por_vez=51: 4 mensagens, todas iguais
stream cortado: Err("EOF com 10 bytes pendentes")
```

O arquivo também tem testes embutidos. Rode com `rustc --edition 2024 --test
teste-fluxo.rs` e depois execute o binário gerado. Os três testes são:

```text
test testes::qualquer_tamanho_de_pedaco_produz_as_mesmas_mensagens ... ok
test testes::todo_ponto_de_corte_e_detectado_como_truncamento ... ok
test testes::quadro_grande_demais_falha_sem_ler_o_payload ... ok
```

O primeiro cobre a ida e volta do framing em todos os tamanhos de pedaço. O
segundo corta o stream em cada posição possível do último quadro, sempre com
um byte por `read`, e exige que todo corte seja detectado como truncamento. O
terceiro prova que o limite é checado só com o começo do cabeçalho, sem
esperar o payload inteiro.

:::tip[BufReader não resolve framing]
`BufReader` reduz o número de chamadas ao sistema, mas `fill_buf`/`consume`
não sabem onde uma mensagem termina. Ele pode ser usado por baixo do
decodificador, nunca no lugar dele. Se um `read_line` resolve o seu caso, é
porque o seu protocolo é textual e delimitado por linha, o que não é o caso
aqui.
:::

## Da biblioteca ao servidor

No laboratório, o servidor segue o mesmo desenho do `armazem-server` do
Módulo 03, com duas trocas: o protocolo textual vira `armazem-proto` e o
cliente ganha uma crate própria. O fluxo de uma conexão fica assim:

1. aceitar o socket e criar uma sessão em `AguardandoHandshake`;
2. ler pedaços em um buffer fixo, por exemplo 4 KiB, e alimentar o
   decodificador;
3. para cada quadro devolvido, pedir uma ação à sessão: responder, processar
   ou fechar;
4. processar `GET`, `PUT`, `DELETE` e `SCAN` no `Armazem` e codificar a
   resposta;
5. enfileirar a resposta na fila limitada da conexão e drenar a fila quando o
   socket estiver pronto para escrita;
6. no EOF, se o decodificador tiver bytes pendentes, registrar truncamento e
   fechar; se estiver vazio, drenar a fila e fechar;
7. no timeout de ociosidade ou de handshake, fechar a conexão e liberar a
   sessão.

O cliente é o espelho: mantém um decodificador, uma fila de quadros já
recebidos (porque um `read` pode trazer várias respostas), gera `id`
crescentes e guarda a versão escolhida no `WELCOME` para usar nos quadros
seguintes. A biblioteca do cliente pode ser síncrona ou assíncrona por fora;
por dentro, usa o mesmo codec.

O exemplo abaixo implementa esse cliente sobre qualquer `Read + Write`. O
`FluxoFalso` entrega as respostas do servidor em pedaços de 3, 7 e do tamanho
total, e o cliente precisa devolver o mesmo `get("sku-1")` nos três casos,
correlacionando as respostas pelo `id` mesmo quando elas chegam quebradas ou
coladas.

<InteractiveCodeSnippet
    src="code/mod22/cliente.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
por_vez= 3: versao=1 get="abc" ids=[1, 2, 3] pendentes=0
por_vez= 7: versao=1 get="abc" ids=[1, 2, 3] pendentes=0
por_vez=60: versao=1 get="abc" ids=[1, 2, 3] pendentes=0
```

Os `ids` enviados são `1` (`HELLO`), `2` (`PUT`) e `3` (`GET`). No workspace,
o cliente real fica em `armazem-client/src/lib.rs`; a diferença é que ele
recebe um `TcpStream` com timeout e expõe operações como `inserir`, `obter`,
`remover` e `scan`.

## O que testar em cada camada

Cada camada tem um tipo de teste que dá diagnóstico mais preciso; o fluxo
simulado cobre o grosso e o loopback fecha o resto:

| Camada | Teste | O que prova |
| --- | --- | --- |
| codec | ida e volta de cada payload | campos preservados, inclusive bytes não UTF-8 |
| codec | magic errado, tamanho acima do limite, payload faltando ou sobrando | erro de protocolo sem panic e sem alocação excessiva |
| framing | todos os tamanhos de pedaço e todos os pontos de corte do último quadro | nada depende de um `read` por quadro |
| sessão | `HELLO` com e sem interseção, requisição antes do handshake, versão errada depois | transições da máquina de estados e fechamento correto |
| fila | encher, drenar com escrita parcial, enfileirar depois de half-close | backpressure e ordem preservada |
| integração TCP | duas conexões simultâneas, pipeline, paginação de `SCAN` | codec, sessão e armazém funcionando juntos |
| integração TCP | half-close depois de um `GET`, quadro truncado, versão rejeitada | erros de borda reais, sem `sleep` para sincronizar |

O teste de integração usa `127.0.0.1:0` para pegar uma porta efêmera e não
depende de Docker, rede externa nem ordem de execução. Os testes de fluxo
simulado continuam sendo os primeiros a rodar, porque dão mensagem de erro
mais precisa e executam em microssegundos.

## Comparação com Tokio

Se o projeto usasse Tokio, `tokio_util::codec::LengthDelimitedCodec` faria o
papel do framing e `Framed` juntaria leitura, decodificação e escrita em um
`Stream`/`Sink`. A ideia é a mesma: um codec sem I/O e um adaptador que o liga
ao socket. A diferença é que aqui o codec é escrito à mão para o layout do
`armazem`, com cabeçalho próprio, e o loop roda no runtime do Módulo 03. Saber
o que existe pronto ajuda a escolher; entender o que o codec faz ajuda a
depurar quando o quadro chega torto.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| teste passa só com o stream inteiro de uma vez | fixture entrega tudo em um `read` | usar leitor com tamanho de pedaço variável e testar todos |
| teste de integração intermitente | dependência de `sleep` ou porta fixa | porta `:0` e sincronização por evento ou resposta |
| cliente perde a segunda resposta | um `read` trouxe dois quadros e o cliente devolveu só um | manter fila de quadros pendentes no cliente |
| teste de truncamento falha no meio do stream | corte caiu entre quadros, o que é fim normal | cortar dentro de um quadro e checar `pendentes()` |
| código do protocolo importa `TcpStream` | codec misturado com I/O | mover socket para o servidor e deixar o codec sem I/O |

## Resumo

- Codec sans-I/O converte bytes em quadros e quadros em bytes sem conhecer
  socket nem runtime.
- Fluxo simulado testa fragmentação e truncamento de forma determinística; o
  leitor simulado controla o tamanho de cada pedaço.
- A mesma lista de mensagens tem que sair para qualquer divisão do stream.
- O servidor liga socket, decodificador, sessão, handler e fila de escrita; o
  cliente liga socket, decodificador, fila de respostas e geração de `id`.
- Integração em loopback cobre o que o fluxo simulado não cobre: portas,
  conexões simultâneas, half-close e timeout reais.
- `LengthDelimitedCodec`/`Framed` do Tokio seguem a mesma separação entre
  codec e transporte.

No laboratório você junta as peças em quatro etapas cumulativas e termina com
o `armazem` falando o protocolo binário versionado de ponta a ponta.

<LessonComplete
    moduleId="rust-advanced-module-4"
    lessonId="5-cliente-testes"
/>
