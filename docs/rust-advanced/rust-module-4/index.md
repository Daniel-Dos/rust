---
sidebar_position: 0
sidebar_label: Redes e protocolos binários
pagination_label: 'Trilha avançada: Módulo 04'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Redes e protocolos binários

O Módulo 03 deixou o `armazem` com runtime assíncrono próprio e um servidor
TCP que fala um protocolo textual temporário, com uma linha por comando. Ele
funciona na demonstração, mas não sobrevive a payload binário, cliente que
manda requisições em pipeline, quadro gigante ou conexão que fecha a escrita
no meio da conversa.

O Módulo 04 troca o texto por um protocolo binário versionado: cabeçalho de
16 bytes, framing por tamanho, handshake de versão, `GET`, `PUT`, `DELETE` e
`SCAN` paginado. No caminho você implementa o codec sem I/O, testa com fluxo
simulado e liga tudo a um servidor TCP com limites, timeouts, backpressure e
half-close.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="seguranca"
    alt="Ferris segurando um escudo entre um cliente e um servidor que trocam quadros binários numerados, representando um protocolo com limites e validação."
    caption="Um protocolo binário é um contrato: bytes, versão, limites e erros combinados dos dois lados."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`static/code/mod22`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod22). O workspace Cargo completo do laboratório fica em [`static/code/mod22/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod22/projeto) e também no repositório [`lets-rust-codigo/avancado/mod22`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod22). Os snippets de aula e as soluções em `lab/` são arquivos Rust autossuficientes: rode com `rustc --edition 2024 arquivo.rs -o /tmp/exemplo && /tmp/exemplo` ou compile os testes com `--test`.

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- explicar por que TCP é um stream de bytes e UDP é um protocolo de
  datagramas, e por que o `armazem` precisa de framing próprio;
- implementar um decodificador incremental por prefixo de tamanho que aceita
  pedaços arbitrários e rejeita quadros grandes demais cedo;
- definir um cabeçalho binário com magic, versão, opcode, flags, id e tamanho,
  com inteiros em big-endian e payloads prefixados por comprimento;
- negociar versão com `HELLO` e `WELCOME`, modelar a conexão como máquina de
  estados e decidir quando um erro fecha a conexão;
- lidar com leitura e escrita parciais, timeouts separados, fila de escrita
  limitada, backpressure e half-close;
- testar o codec com fluxo simulado, sem socket e sem `sleep`, e integrá-lo ao
  servidor e a um cliente com correlação por `id`.

## Aulas

1. [Do stream ao frame](./1-stream-framing.md): TCP versus UDP, framing por
   tamanho, decodificador incremental e limite validado antes da alocação.
2. [Codec binário do protocolo](./2-codec-binario.md): cabeçalho de 16 bytes,
   big-endian, payloads de `GET`, `PUT`, `DELETE` e `SCAN`, erros estruturados
   e validação sem `panic`.
3. [Handshake de versão, sessão e compatibilidade](./3-handshake-sessao.md):
   negociação por faixa, `WELCOME`, máquina de estados, erros que fecham e
   erros que não fecham, pipeline com `id`.
4. [I/O parcial, timeout, backpressure e half-close](./4-io-robusto.md):
   `read_exact`/`write_all`, timeouts, fila limitada, slowloris, EOF limpo
   versus truncamento.
5. [Cliente, servidor e testes com fluxo simulado](./5-cliente-testes.md):
   codec sans-I/O, leitor simulado, matriz de testes, integração TCP e
   comparação com `LengthDelimitedCodec`.
6. [Laboratório](./6-laboratorio.md) (opcional): quatro etapas cumulativas com
   `armazem-proto`, handshake, servidor/cliente e fila limitada.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O `armazem` chega do Módulo 03 assim:

- `armazem-core`: domínio, erros e `Metricas`;
- `armazem-store`: `ArmazemSharded` com shards e lock por shard;
- `armazem-runtime`: executor, reactor `mio`, timers, `TcpListener` e
  `TcpStream` assíncronos;
- `armazem-server`: servidor TCP concorrente com protocolo textual temporário
  (`inserir`, `obter`, `remover`, `listar`, `saude`, `encerrar`), timeout de
  ociosidade e shutdown gracioso.

No Módulo 04 ele ganha:

1. **`armazem-proto`**: cabeçalho, opcodes, payloads, codificador e
   decodificador incremental, sem dependência de socket ou runtime;
2. **`armazem-server` binário**: handshake obrigatório, sessão por conexão,
   `GET`, `PUT`, `DELETE`, `SCAN` paginado, tratamento de erros e limites;
3. **`armazem-client`**: biblioteca e binário de linha de comando que faz o
   handshake, correlaciona respostas por `id` e expõe as quatro operações;
4. **robustez**: fila de escrita limitada, timeouts de handshake, ociosidade e
   escrita, half-close com drenagem e rejeição de quadro truncado ou grande
   demais.

```mermaid
flowchart LR
    accTitle: Evolucao do armazem no Modulo 04
    accDescr: O armazem do Modulo 03 tinha runtime e servidor com protocolo textual. No Modulo 04 ganha armazem-proto com codec binario, armazem-client e um servidor binario que usa o runtime, o core e o store.
    M3["Módulo 03<br/>runtime + servidor textual"] --> PROTO["armazem-proto<br/>cabeçalho, codec, payloads"]
    PROTO --> SRV["armazem-server<br/>handshake + sessão + operações"]
    PROTO --> CLI["armazem-client<br/>handshake + id + operações"]
    M3 --> RUNTIME["armazem-runtime<br/>API estável"]
    RUNTIME --> SRV
    CORE["armazem-core e store<br/>inalterados"] --> SRV
```

O protocolo textual deixa de ser a borda do serviço. O `armazem-core` e o
`armazem-store` continuam com o mesmo contrato; quem muda é a camada de
transporte e apresentação. No `armazem-runtime`, a API não muda, mas confira o
`Sinal`: ele precisa acordar **todos** os `Waker`s registrados, porque o
shutdown agora acorda o acceptor e várias conexões ao mesmo tempo.

## Infraestrutura local

Os snippets de aula usam apenas `std`; o laboratório de referência também usa
`std::net` e threads para manter o foco no protocolo. No workspace do curso, o
servidor roda sobre o `armazem-runtime` do Módulo 03 e o cliente é síncrono
sobre `std::net`, reutilizando o mesmo `armazem-proto`, sem Tokio. A única
dependência externa citada é `tokio-util`, como comparação na Aula 5, e não
entra no projeto.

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

Tudo roda em `127.0.0.1:0` (porta efêmera): nada depende de Docker, de rede
externa ou de porta fixa.

## Pré-requisitos

Conclua a [trilha básica](../../rust-basic/estrutura.md), a
[trilha intermediária](../../rust-middle/estrutura.md) e os módulos
[01](../rust-module-1/index.md), [02](../rust-module-2/index.md) e
[03](../rust-module-3/index.md) da trilha avançada. Este módulo assume
`Future`/`async`/`await`, o runtime do Módulo 03, `TcpListener`/`TcpStream`
assíncronos e os testes determinísticos com `RelogioManual`. O foco agora é o
que trafega no socket, não como o runtime agenda tarefas.

## Como usar os códigos

Cada snippet de aula é um arquivo Rust completo, com `main` e às vezes testes
embutidos. Para rodar direto:

```bash showLineNumbers
cd static/code/mod22
rustc --edition 2024 framing.rs -o /tmp/framing
/tmp/framing
rustc --edition 2024 --test teste-fluxo.rs -o /tmp/teste-fluxo
/tmp/teste-fluxo
```

Os arquivos do laboratório em `static/code/mod22/lab/` são soluções de
referência autossuficientes:

```bash showLineNumbers
cd static/code/mod22/lab
rustc --edition 2024 --test passo-1-protocolo-solucao.rs -o /tmp/passo1
/tmp/passo1
rustc --edition 2024 passo-3-servidor-solucao.rs -o /tmp/passo3
/tmp/passo3
```

## Dependências do módulo

- Snippets e laboratório de referência: apenas `std`.
- Workspace do curso: `armazem-runtime` do Módulo 03 (que já depende de `mio`)
  e as crates internas do próprio workspace.
- Nenhuma serialização externa obrigatória: o codec é escrito à mão.

## Estado do `armazem` ao final deste módulo

Ao final do laboratório, o workspace deve compilar com as crates do Módulo 03
mais `armazem-proto` e `armazem-client`. Uma sessão ilustrativa com o cliente
binário:

```bash showLineNumbers
armazem-client --endereco 127.0.0.1:45177 put sku-1 abc
armazem-client --endereco 127.0.0.1:45177 put sku-2 def
armazem-client --endereco 127.0.0.1:45177 get sku-1
armazem-client --endereco 127.0.0.1:45177 scan --limite 1
armazem-client --endereco 127.0.0.1:45177 scan --limite 1 --cursor 1
armazem-client --endereco 127.0.0.1:45177 delete sku-1
```

```text
ok
ok
abc
sku-1=abc
proximo=1
sku-2=def
proximo=0
ok
```

O número da porta é escolhido pelo sistema operacional quando o servidor sobe
com `--endereco 127.0.0.1:0`. A saída exata das demonstrações de referência
está nas aulas e no laboratório.

## Referências oficiais consultadas

- [Rust Book, capítulo 12: Um programa de I/O](https://doc.rust-lang.org/book/ch12-00-an-io-project.html) e [capítulo 17: Async e Await](https://doc.rust-lang.org/book/ch17-00-async-await.html);
- [`std::net::TcpStream`](https://doc.rust-lang.org/stable/std/net/struct.TcpStream.html), [`std::net::TcpListener`](https://doc.rust-lang.org/stable/std/net/struct.TcpListener.html) e [`std::net::Shutdown`](https://doc.rust-lang.org/stable/std/net/enum.Shutdown.html);
- [`std::io::Read`](https://doc.rust-lang.org/stable/std/io/trait.Read.html), [`std::io::Write`](https://doc.rust-lang.org/stable/std/io/trait.Write.html) e [`std::io::ErrorKind`](https://doc.rust-lang.org/stable/std/io/enum.ErrorKind.html);
- [`u32::to_be_bytes`](https://doc.rust-lang.org/stable/std/primitive.u32.html#method.to_be_bytes) e [`u32::from_be_bytes`](https://doc.rust-lang.org/stable/std/primitive.u32.html#method.from_be_bytes);
- [RFC 9293: Transmission Control Protocol](https://www.rfc-editor.org/rfc/rfc9293) e [RFC 768: User Datagram Protocol](https://www.rfc-editor.org/rfc/rfc768);
- documentação do [`tokio_util::codec::LengthDelimitedCodec`](https://docs.rs/tokio-util/latest/tokio_util/codec/struct.LengthDelimitedCodec.html) e de [`Framed`](https://docs.rs/tokio-util/latest/tokio_util/codec/struct.Framed.html), usados só como comparação;
- [Rust Edition Guide](https://doc.rust-lang.org/stable/edition-guide/) para conferir que os exemplos compilam em edition 2024 com Rust 1.100 ou mais recente.

## O que vem depois

O próximo módulo é o
[Módulo 05: Persistência de baixo nível](../rust-module-5/index.md), que troca o
store em memória por WAL com `fsync`, segmentos, snapshot e recuperação. Veja
também a [ementa completa](../conteudo.md) e a
[estrutura da trilha](../estrutura.md). Comece pela
[Aula 1: Do stream ao frame](./1-stream-framing.md).
