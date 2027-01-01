---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: protocolo binário versionado no `armazem`

<div className="row">
<div className="col">

**Objetivo:** evoluir o `armazem` do Módulo 03 em quatro etapas cumulativas:
codec binário com framing, handshake e sessão, servidor e cliente TCP com as
quatro operações, e robustez com fila limitada, half-close e testes de fluxo
simulado.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris montando um quadro binário com cabeçalho de 16 bytes ao lado de um cliente e um servidor TCP que trocam quadros numerados."
    caption="Quatro etapas: cada uma tem testes que rodam sem rede e uma integração curta em loopback."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Do stream ao frame](./1-stream-framing.md);
- [Codec binário do protocolo](./2-codec-binario.md);
- [Handshake de versão, sessão e compatibilidade](./3-handshake-sessao.md);
- [I/O parcial, timeout, backpressure e half-close](./4-io-robusto.md);
- [Cliente, servidor e testes com fluxo simulado](./5-cliente-testes.md).

Parta do workspace `armazem` terminado no Módulo 03 e acrescente duas crates:

```bash showLineNumbers
cd armazem
cargo new --lib crates/armazem-proto
cargo new --lib crates/armazem-client
mkdir -p crates/armazem-client/src/bin
```

O binário do cliente fica em `crates/armazem-client/src/bin/armazem-client.rs`;
a biblioteca em `src/lib.rs` concentra codec, handshake e o tipo `Cliente`.

Atualize a lista de membros do `Cargo.toml` da raiz:

```toml showLineNumbers
[workspace]
members = [
    "crates/armazem-core",
    "crates/armazem-store",
    "crates/armazem-import",
    "crates/armazem-cli",
    "crates/armazem-runtime",
    "crates/armazem-proto",
    "crates/armazem-server",
    "crates/armazem-client",
]
resolver = "3"
```

O `armazem-proto` não depende de nenhuma outra crate do workspace: ele só
transforma bytes em quadros e quadros em bytes. O `armazem-server` passa a
depender dele e usa o `armazem-runtime` para o socket assíncrono; o
`armazem-client` também depende do `armazem-proto`, mas fala `std::net`
sícrono, reutilizando o mesmo codec. As crates do Módulo 03 não mudam de
contrato. No `armazem-runtime`, ajuste o `Sinal` para acordar todos os
`Waker`s registrados: o shutdown precisa acordar o acceptor e cada conexão
ativa ao mesmo tempo.

:::info[Código inicial e solução]
Os snippets marcados como “inicial” têm `TODO` e não passam nos testes até você
resolver. Os snippets de solução são arquivos Rust autossuficientes, com testes
embutidos, que rodam com `rustc` sem depender do workspace. Use-os como
referência de layout e de comportamento; no workspace, separe o protocolo em
`armazem-proto/src/lib.rs`, o handshake em `sessao.rs` e o servidor no
`armazem-server`, trocando `std::net` pelo runtime do Módulo 03.

O workspace Cargo pronto, com `armazem-proto`, `armazem-server`,
`armazem-client`, `aulas` e os testes, está em
[`static/code/mod22/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod22/projeto)
(e espelhado em `lets-rust-codigo/avancado/mod22`). Os códigos iniciais e as
soluções isoladas ficam em `static/code/mod22/lab/`.
:::

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-avancado-modulo-4" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Codec binário" default>

  **Objetivo:** construir `armazem-proto` com o cabeçalho de 16 bytes, o
  decodificador incremental e os payloads de todos os opcodes.

  **Tarefas:**

  1. Defina as constantes `MAGIC`, `TAM_CABECALHO`, `MAX_QUADRO` (1 MiB,
     incluindo o cabeçalho), os opcodes e os códigos de erro.
  2. Implemente `Quadro::codificar`, com `to_be_bytes` em todos os inteiros e
     erro se o payload passar do limite.
  3. Implemente `Decodificador::alimentar`: acumule bytes, valide magic e
     tamanho assim que houver 16 bytes, devolva todos os quadros completos e
     guarde o resto.
  4. Implemente `Leitor` com `u8`, `u16`, `u32`, `bytes(n)` e `fim()`, usando
     `checked_add` e recusando bytes faltando ou sobrando.
  5. Codifique e decodifique `HELLO`/`WELCOME`, `GET`/`DELETE` (chave),
     `PUT` (chave e valor), `SCAN` (cursor e limite), `VALOR`, `PAGINA` e
     `ERRO`.
  6. Escreva testes para: ida e volta de quadro grande, um byte por vez, magic
     inválido, tamanho acima do limite só com cabeçalho, payload com byte
     sobrando e chave/valor com bytes não UTF-8.

  Código inicial (arquivo de referência, sem `main`):

  <InteractiveCodeSnippet
      src="code/mod22/lab/passo-1-protocolo-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod22/lab/passo-1-protocolo-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  rustc --edition 2024 --test passo-1-protocolo-solucao.rs -o /tmp/passo1
  /tmp/passo1
  ```

  Saída esperada (resumo):

  ```text
  running 8 tests
  test testes::um_byte_por_vez_produz_os_mesmos_quadros ... ok
  test testes::tamanho_acima_do_limite_falha_sem_esperar_o_payload ... ok
  test result: ok. 8 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-2" label="2 · Handshake e sessão">

  **Objetivo:** validar `HELLO`/`WELCOME`, negociar a versão e manter o estado
  da conexão.

  **Tarefas:**

  1. Implemente `Sessao::nova` com estado inicial `AguardandoHandshake` e
     faixa suportada `versao::MINIMA..=versao::MAXIMA`.
  2. Antes do handshake, aceite só `HELLO` com versão `0`; qualquer outro
     quadro gera `HANDSHAKE_OBRIGATORIO` e fecha.
  3. Calcule a interseção das faixas e escolha a maior versão comum. Sem
     interseção, responda `VERSAO_NAO_SUPORTADA` e feche.
  4. Em `Pronta`, recuse `HELLO` repetido ou versão diferente da negociada
     fechando a conexão; aceite `GET`, `PUT`, `DELETE` e `SCAN`; para opcode
     desconhecido, responda `OPCODE_DESCONHECIDO` sem fechar.
  5. Devolva uma ação explícita (`Responder`, `Processar` ou `Fechar`) em vez
     de já escrever no socket.
  6. Teste handshake com sucesso, requisição antes do `HELLO`, faixa sem
     interseção, versão errada depois e opcode desconhecido.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod22/lab/passo-2-handshake-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod22/lab/passo-2-handshake-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  rustc --edition 2024 --test passo-2-handshake-solucao.rs -o /tmp/passo2
  /tmp/passo2
  ```

  Saída esperada (resumo): 14 testes passando, incluindo os 8 do protocolo e
  6 de sessão.

  </TabItem>

  <TabItem value="passo-3" label="3 · Servidor e cliente">

  **Objetivo:** falar o protocolo sobre TCP de verdade, com `GET`, `PUT`,
  `DELETE`, `SCAN` paginado e cliente que correlaciona respostas por `id`.

  **Tarefas:**

  1. Crie `Armazem` com `BTreeMap<Vec<u8>, Vec<u8>>` atrás de um `Mutex` para
     que `SCAN` tenha ordem estável.
  2. No loop de conexão, leia em buffer de 4 KiB, alimente o `Decodificador`
     e trate cada quadro com o handshake embutido.
  3. Implemente as operações: `GET` devolve `VALOR` ou `NAO_ENCONTRADO`;
     `PUT` devolve `OK`; `DELETE` devolve `OK` ou `NAO_ENCONTRADO`; `SCAN`
     valida limite `1..=64`, devolve `PAGINA` e `proximo = 0` no fim.
  4. No cliente, mantenha `Decodificador`, uma fila de quadros já recebidos,
     a versão negociada e um contador de `id`. Um `read` pode trazer várias
     respostas.
  5. Teste em `127.0.0.1:0`: handshake, três requisições em pipeline com
     respostas fora de ordem de leitura, paginação de `SCAN`, `DELETE` de
     chave ausente e versão sem interseção.
  6. Teste half-close: envie um `GET`, chame `shutdown(Write)`, ainda receba
     `VALOR`.
  7. Adicione o binário `armazem-client` com `--endereco` e os subcomandos
     `put`, `get`, `delete` e `scan --limite N`; a saída é uma linha por
     resposta, e erro de protocolo sai com código diferente de zero.

  Código inicial (servidor e cliente com `std::net`):

  <InteractiveCodeSnippet
      src="code/mod22/lab/passo-3-servidor-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod22/lab/passo-3-servidor-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  rustc --edition 2024 --test passo-3-servidor-solucao.rs -o /tmp/passo3
  /tmp/passo3
  rustc --edition 2024 passo-3-servidor-solucao.rs -o /tmp/passo3-demo
  /tmp/passo3-demo
  ```

  A demonstração imprime o endereço efêmero e o resultado de `PUT`, `GET`,
  `SCAN`, half-close e versão recusada. A suíte soma 11 testes.

  :::info[No workspace do curso]
  O arquivo de referência usa `std::net` e uma thread por conexão para rodar
  com `rustc` sozinho. No workspace, o accept e o loop de leitura usam o
  `armazem-runtime` e o `Sessao` do passo 2; o handler continua o mesmo.
  :::

  </TabItem>

  <TabItem value="passo-4" label="4 · Robustez">

  **Objetivo:** fechar as pontas de I/O: fila limitada, escrita parcial,
  half-close e truncamento.

  **Tarefas:**

  1. Crie `FilaEscrita` com limite em bytes. `enfileirar` falha quando a
     fila encher e quando a escrita já foi encerrada por half-close.
  2. Implemente `escrever_ate(&mut destino, limite)` tratando `Write` parcial:
     se o socket aceitar menos bytes, o restante continua na frente da fila.
  3. Quando a fila encher, pare de ler daquela conexão até esvaziar. Não
     responda `ERRO` no meio de uma fila cheia.
  4. Ao receber EOF, diferencie `pendentes() == 0` (drenar e fechar) de
     `pendentes() > 0` (truncamento: registrar e descartar).
  5. Use prazos explícitos em vez de `sleep`: compare `Instant` para timeout
     de handshake, ociosidade e escrita, e teste a comparação com instantes
     escolhidos.
  6. Teste fila cheia, escrita de 2 em 2 bytes reconstruindo os mesmos
     quadros, enfileirar depois do half-close, EOF limpo e EOF truncado.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod22/lab/passo-4-robustez-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod22/lab/passo-4-robustez-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  rustc --edition 2024 --test passo-4-robustez-solucao.rs -o /tmp/passo4
  /tmp/passo4
  ```

  Saída esperada (resumo): 13 testes passando, sendo 8 do protocolo e 5 de
  robustez.

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] `armazem-proto` não importa `std::net`, `mio` nem Tokio.
- [ ] Todo inteiro do protocolo é escrito e lido em big-endian.
- [ ] Magic errado e tamanho acima de `MAX_QUADRO` falham só com o cabeçalho.
- [ ] Payload com bytes faltando ou sobrando é rejeitado, sem `panic`.
- [ ] Handshake negocia a maior versão comum; faixa sem interseção fecha com
      `VERSAO_NAO_SUPORTADA`.
- [ ] Requisição antes do `HELLO` fecha com `HANDSHAKE_OBRIGATORIO`.
- [ ] Opcode desconhecido responde `ERRO` sem fechar a sessão.
- [ ] `GET`, `PUT`, `DELETE` e `SCAN` funcionam com cliente e servidor reais em
      `127.0.0.1:0`; `SCAN` pagina até `proximo == 0`.
- [ ] Pipeline de três requisições recebe as três respostas com os `id`
      corretos.
- [ ] Fila de escrita limitada: enche, para de ler e esvazia sem perder bytes.
- [ ] Half-close: o cliente ainda recebe as respostas pendentes; EOF no meio
      de um quadro é reportado como truncamento.
- [ ] Os testes de fluxo simulado não usam `sleep` nem porta fixa.

## Desafio extra (opcional)

Adicione a versão 2 do protocolo com um campo opcional em `PUT` ativado por
uma flag, por exemplo um tempo de expiração. Implemente a negociação escolhendo
versão 2 quando os dois lados a suportarem, mantenha a versão 1 funcionando e
escreva um teste em que cliente 2 conversa com servidor 1 e recebe
`OPCODE_DESCONHECIDO` ou ignora o campo conforme a flag.

<LessonComplete
    moduleId="rust-advanced-module-4"
    lessonId="6-laboratorio"
/>
