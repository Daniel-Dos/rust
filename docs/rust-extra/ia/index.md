---
sidebar_position: 0
sidebar_label: IA em Rust com Rig
pagination_label: 'Extras: Módulo 01: IA em Rust com Rig'
---

import LessonFigure from '@site/src/components/LessonFigure';

# IA em Rust com Rig

**IA em Rust com Rig** é um módulo extra, fora das três trilhas do curso. Ele
mostra como construir aplicações de IA generativa em Rust com o framework
[Rig](https://rig.rs/), usando um modelo de fundação como componente do seu
programa. O foco é o que você já sabe fazer bem, que é escrever software, e não
treinar modelos.

> **Códigos das aulas:** [`static/code/ia`](https://github.com/Daniel-Dos/rust/tree/main/static/code/ia). O projeto Cargo completo do `estante` fica em [`static/code/ia/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/ia/projeto) e também no repositório [`lets-rust-codigo/extras/ia/estante`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/extras/ia/estante).

## Projeto condutor: `estante`

O projeto condutor é o **`estante`**, um CLI local que responde perguntas sobre
os seus próprios arquivos Markdown e PDF e cita a fonte de cada resposta. Tudo
roda na sua máquina com Ollama; chave de provedor remoto é opcional.

<LessonFigure
    name="estante"
    alt="Ferris ao lado de uma estante com o logotipo do Rig; arquivos Markdown e PDF entram na estante e um terminal mostra uma pergunta e uma resposta."
    caption="O estante indexa seus arquivos e responde citando a fonte: este é o projeto condutor do módulo."
    size="small"
    align="right"
/>

A evolução é incremental:

1. **Primeiro agente (aula 02):** provider, prompt de sistema, pergunta e
   saída com Rig. Ollama local é o padrão; DeepSeek, OpenAI e Gemini entram
   como providers opcionais por variável de ambiente.
2. **Contexto e modelo (aula 03):** streaming, tokens, janela de contexto e
   escolha de modelo, sem repetir a troca de provider da aula 02.
3. **Saída estruturada (aula 04):** a resposta vira um tipo Rust com conteúdo e
   fontes, validado antes de usar.
4. **Busca semântica e RAG (aulas 05 e 06):** indexação de Markdown com
   embeddings, armazenamento em SQLite com `rig-sqlite` e resposta com trecho
   citado.
5. **Documentos reais e ferramentas (aulas 07 e 08):** leitura de PDF,
   ferramentas com `#[rig_tool]` e memória entre execuções.
6. **Operação e limites (aulas 09 e 10):** avaliação, custo, segurança,
   prompt injection e integração com MCP.

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- diferenciar treinar um modelo de construir uma aplicação com modelo de
  fundação;
- chamar modelos do Ollama e de outros provedores com Rig 0.48.0, com a versão
  fixada;
- montar um agente com prompt de sistema, streaming, saída estruturada em tipos
  Rust e troca de provedor;
- indexar Markdown e PDF, gerar embeddings, guardar em vector store local e
  recuperar contexto para RAG com fonte citada;
- expor ferramentas ao agente com `#[rig_tool]`, manter memória de conversa e
  conectar servidores MCP com `rig-rmcp`;
- avaliar respostas, estimar custo, aplicar limites e proteger o CLI contra
  prompt injection e vazamento de segredos;
- testar o fluxo sem chave de API, com `rig::test_utils` e `rig-cassette`,
  gravando e reproduzindo chamadas.

## Aulas

1. [O que é IA generativa e onde o Rust entra](./1-o-que-e-ia-generativa.md):
   modelos de fundação, tokens, janela de contexto, amostragem, alucinação,
   mapa das aplicações, comparação com Java e Go, testes com IA e primeiro
   contato com Ollama local.
2. [Primeiro agente com Rig e Ollama](./2-primeiro-agente-com-rig.md): crate
   `estante`, separação em módulos, provider padrão com Ollama, DeepSeek,
   OpenAI e Gemini opcionais, e testes sem Ollama e sem chave.
3. Contexto, streaming, tokens e escolha de modelo *(planejada)*.
4. Saída estruturada com tipos Rust *(planejada)*.
5. Embeddings e busca semântica *(planejada)*.
6. RAG para seus arquivos Markdown *(planejada)*.
7. PDF e documentos reais *(planejada)*.
8. Ferramentas, agentes e memória *(planejada)*.
9. Avaliação, custo e operação *(planejada)*.
10. Segurança, limites e MCP *(planejada)*.

## Laboratório

O laboratório fica no fim do módulo, é **opcional** e não bloqueia o
certificado, como em todo o curso. Está em construção: ele fecha o `estante`
com indexação, RAG, PDF, ferramentas, memória e uma pequena suíte de avaliação
rodando local.

## Pré-requisitos

Conclua a [trilha intermediária](../../rust-middle/estrutura.md) completa. A
[trilha avançada](../../rust-advanced/estrutura.md) é recomendada, mas não
obrigatória: o módulo usa `async` com Tokio, integração com serviços e noções de
operação, e a trilha intermediária já cobre essa base.

## Status do módulo

:::info[Status do módulo]
Módulo em construção. As aulas 01 e 02 estão publicadas; as aulas 03 a 10 e o
laboratório estão planejados e entram neste mesmo módulo. A página de
[extras](/extras) resume o que está publicado hoje.
:::

## Provedor e custo

- **Padrão: Ollama local com `gemma4:e2b`.** Sem chave, sem custo por token e
  sem enviar seus arquivos para fora da máquina. É a variante leve da família:
  `gemma4:e4b` ainda cabe em notebooks; `gemma4:12b` e `gemma4:31b` pedem mais
  VRAM. O nome do modelo é configuração, não muda o código da aplicação.
- **Opcional: DeepSeek, OpenAI e Gemini.** A escolha é feita por
  `ESTANTE_PROVEDOR=deepseek`, `ESTANTE_PROVEDOR=openai` ou
  `ESTANTE_PROVEDOR=gemini`. A chave fica em uma variável de ambiente do seu
  shell, como `DEEPSEEK_API_KEY`, `OPENAI_API_KEY` ou `GEMINI_API_KEY`, e nunca
  no repositório. O código lê a variável e falha com mensagem clara quando ela
  não existe.
- **CI sem chave:** na aula de avaliação e operação, as chamadas ao provedor são
  gravadas e reproduzidas com `rig-cassette`, então o pipeline roda sem rede e
  sem segredo.

## Testes

Cada aula de código tem pelo menos um teste que roda sem Ollama e sem chave.
`rig::test_utils` (feature `test-utils`) fornece clientes HTTP falsos,
respostas roteirizadas, embeddings e ferramentas para exercitar o agente;
`rig-cassette` grava e reproduz as trocas HTTP com o provedor para os testes de
integração. A CI do curso roda os testes sem rede e sem segredo.

:::warning[Versão do Rig e do Rust]
Os exemplos usam a versão estável mais recente do Rust, com edition 2024, e não
criam arquivo de toolchain (`rust-toolchain.toml`). Quem é fixado no
`Cargo.toml` é o Rig: ele é pré-1.0 e quebra API entre versões, então as aulas
fixam `rig = "=0.48.0"` para que o exemplo compile hoje e continue reproduzível
amanhã.
:::

## Certificado de incentivo

Quando as 10 aulas estiverem publicadas, você poderá gerar um certificado de
incentivo do módulo, emitido pelo próprio estudante no navegador. Ele não tem
valor oficial, não substitui os certificados das trilhas e serve apenas como
registro pessoal de conclusão do extra. As aulas são obrigatórias; o
laboratório é opcional.

## Para se aprofundar

- **AI Engineering** (Chip Huyen, 2025)
  - capítulo 1, *Introduction to Building AI Applications with Foundation
    Models*: o que é AI engineering, casos de uso e planejamento de aplicação
    com modelos de fundação;
  - capítulo 2, *Understanding Foundation Models*: treino, pós-treino,
    amostragem, saídas estruturadas e natureza probabilística;
  - capítulos 3 e 4: avaliação de modelos e de sistemas de IA;
  - capítulo 5, *Prompt Engineering*: boas práticas e defesa contra prompt
    injection;
  - capítulo 6, *RAG and Agents*: RAG, ferramentas, agentes e memória;
  - capítulo 7, *Finetuning*: quando faz ou não sentido ajustar um modelo;
  - capítulos 9 e 10: otimização de inferência, arquitetura, guardrails e
    observabilidade.
- **Inteligência Artificial** (Stuart Russell e Peter Norvig, 3ª edição, 2013)
  - capítulo 1, seção 1.1: a definição clássica de IA como estudo de agentes
    que percebem o ambiente e agem sobre ele;
  - capítulo 2, seções 2.1 a 2.4: agentes e ambientes, racionalidade, natureza
    dos ambientes e estrutura de agentes.

  O livro é anterior aos LLMs. A parte de agente serve como vocabulário e
  modelo mental, não como descrição de um agente com modelo de fundação.
