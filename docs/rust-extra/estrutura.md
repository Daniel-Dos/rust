---
sidebar_position: 1
sidebar_label: Estrutura dos extras
---

# Módulos extras

Os módulos extras aprofundam temas que não cabem nas três trilhas principais:
básica, intermediária e avançada. Eles são independentes, não substituem
nenhuma das trilhas e podem ser feitos depois da trilha intermediária. São
**três módulos**; o Módulo 01 está em construção, com as aulas 01 e 02
publicadas, e os Módulos 02 e 03 estão planejados.

:::warning[Pré-requisito]
Conclua a [trilha intermediária](../rust-middle/estrutura.md) completa. A
[trilha avançada](../rust-advanced/estrutura.md) é recomendada, mas não
obrigatória: o módulo extra usa `async` com Tokio, integração com serviços e
noções de operação, e a trilha intermediária já cobre essa base.
:::

## Projeto condutor: `estante`

O projeto condutor do Módulo 01 é o **`estante`**, um CLI local que responde
perguntas sobre os seus próprios arquivos Markdown e PDF e cita a fonte de cada
resposta. O modelo padrão é o `gemma4:e2b` servido pelo Ollama local; DeepSeek
e OpenAI são provedores opcionais, escolhidos por `ESTANTE_PROVEDOR`, com a
chave em variável de ambiente.

O `estante` é construído incrementalmente aula a aula, sem servidor, sem
autenticação e sem banco externo: primeiro agente com Rig; contexto e
streaming; saída estruturada em tipos Rust; embeddings, busca semântica e RAG
com `rig-sqlite`; leitura de PDF, ferramentas com `#[rig_tool]` e memória entre
execuções; avaliação, custo, segurança, prompt injection e MCP com `rig-rmcp`.

Os exemplos do repositório
[`lets-rust-codigo`](https://github.com/Daniel-Dos/lets-rust-codigo) espelham os
snippets de `static/code/`; o crate completo do `estante` fica em
[`static/code/ia/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/ia/projeto)
e em
[`lets-rust-codigo/extras/ia/estante`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/extras/ia/estante).
Os exemplos de rede e IA não rodam no Rust Playground: o editor do curso permite
ler, copiar e baixar o arquivo, e a execução local usa Cargo. Cada aula de
código tem pelo menos um teste que roda sem Ollama, sem chave e sem rede,
usando `rig::test_utils` e, na integração, `rig-cassette`.

## Ordem dos módulos

1. **Módulo 01: IA em Rust com Rig**, em construção (veja o
   [índice do módulo](./ia/index.md)): primeiro agente com Rig e Ollama local,
   contexto e streaming, saída estruturada, embeddings, RAG para Markdown e
   PDF, ferramentas, memória, avaliação, segurança e MCP, com o projeto
   condutor `estante`.
2. **Módulo 02: Mock de entrevista**, planejado: simulações de entrevista
   técnica em Rust com perguntas, critérios de avaliação e devolutiva para o
   candidato.
3. **Módulo 03: WebAssembly**, planejado: compilar Rust para o navegador e
   integrar com JavaScript, do primeiro módulo ao uso em produção.

A [ementa completa](./conteudo.md) detalha o conteúdo e o laboratório de cada
módulo extra. Os módulos são independentes; siga a ordem das aulas dentro do
módulo escolhido.

## Como acompanhar

1. Leia o [conteúdo programático](./conteudo.md).
2. Faça as aulas 01 e 02 do Módulo 01, monte o `estante` com Ollama local e
   compare com
   [`static/code/ia/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/ia/projeto).
3. Rode `cargo test --locked` no projeto do `estante` para conferir o agente com
   o dublê do Rig, sem Ollama e sem chave.
4. Acompanhe as aulas 03 a 10 conforme forem publicadas, evoluindo o mesmo
   crate e comparando com os exemplos de `static/code/ia/`.
5. Faça o laboratório opcional ao final do módulo e gere o certificado de
   incentivo quando todas as aulas obrigatórias estiverem concluídas.

O Módulo 01 está em construção. A [apresentação do módulo](./ia/index.md)
lista o estado de cada aula, e a página de [extras](/extras) resume o que está
publicado hoje.
