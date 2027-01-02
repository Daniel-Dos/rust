---
sidebar_position: 2
sidebar_label: Conteúdo programático
---

# Conteúdo programático

Pré-requisito de todos os módulos extras: a **trilha intermediária completa**
(Módulos 01 a 10) e, recomendada, a **trilha avançada completa** (Módulos 01 a
10). Os módulos extras são independentes, com projeto condutor próprio. O
Módulo 01 está em construção, com as aulas 01 e 02 publicadas; os Módulos 02 e
03 estão planejados.

O projeto condutor do Módulo 01 é o **`estante`**, um CLI local para perguntar
aos próprios arquivos Markdown e PDF com fonte citada, construído
incrementalmente com Rig, Ollama local (`gemma4:e2b`) e vector store SQLite
local (`rig-sqlite`).

## [Módulo 01: IA em Rust com Rig](./ia/index.md)

- Modelos de fundação, tokens, janela de contexto, inferência, amostragem,
  temperatura e natureza probabilística
- Alucinação, prompt, RAG, ferramentas, agentes, memória, MCP e finetune
- Mapa de aplicação de IA em Rust e comparação com Spring AI, LangChain4j,
  LangChainGo, Genkit Go e Eino
- Testes com `rig::test_utils` e `rig-cassette`; primeiro contato com Ollama
  local e o `gemma4:e2b`
- Primeiro agente com Rig: crate `estante` com `rig = "=0.48.0"`, separação em
  CLI, provider, agente, prompt e erro, `Ollama` como padrão e DeepSeek e
  OpenAI opcionais por `ESTANTE_PROVEDOR`
- `DynModel<Completion>`, `AgentBuilder`, `preamble`, `prompt`, `output` e
  testes sem Ollama, sem chave e sem rede
- Contexto, streaming, tokens e escolha de modelo sem duplicar o código do
  agente
- Saída estruturada com tipos Rust: esquema, `serde` e validação antes de usar
  a resposta do modelo
- Embeddings e busca semântica: geração de vetores, similaridade e escolha de
  trecho relevante
- RAG para arquivos Markdown: indexação, armazenamento em SQLite com
  `rig-sqlite`, recuperação de contexto e resposta com fonte citada
- PDF e documentos reais: leitura, extração de texto e divisão em trechos
- Ferramentas com `#[rig_tool]`, agentes que decidem chamar funções e memória
  entre execuções
- Avaliação, custo e operação: qualidade das respostas, latência, janela de
  contexto, limites e telemetria
- Segurança, limites e MCP: prompt injection, proteção de segredos, validação
  de ferramentas e integração com servidores MCP via `rig-rmcp`

### 📌 Laboratório

Evoluir o `estante` com indexação de Markdown e PDF, busca semântica, RAG com
fonte citada, ferramentas, memória entre execuções e uma pequena suíte de
avaliação rodando local. O laboratório é opcional e não bloqueia o certificado
do módulo.

---

## Módulo 02: Mock de entrevista (planejado)

- Simulações de entrevista técnica em Rust
- Perguntas organizadas por tema e nível de dificuldade
- Critérios de avaliação e devolutiva para o candidato

### 📌 Laboratório

Laboratório opcional com uma entrevista completa simulada e devolutiva
comentada.

---

## Módulo 03: WebAssembly (planejado)

- Compilar Rust para WebAssembly e integrar com JavaScript
- Módulos, bindings e limites entre Rust e o navegador
- Testes e uso em produção

### 📌 Laboratório

Laboratório opcional com um componente Rust compilado para WebAssembly e
consumido por uma página JavaScript.

---

Os módulos extras são independentes e não substituem as três trilhas
principais. O certificado de incentivo de cada módulo é emitido pelo próprio
estudante no navegador, quando todas as aulas obrigatórias do módulo estiverem
concluídas; o laboratório é opcional.
