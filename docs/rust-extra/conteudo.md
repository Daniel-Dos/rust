---
sidebar_position: 2
sidebar_label: Conteúdo programático
---

# Conteúdo programático

Pré-requisito de todos os módulos extras: a **trilha intermediária completa**
(Módulos 01 a 10) e, recomendada, a **trilha avançada completa** (Módulos 01 a
10). Os módulos extras são independentes e cada um tem o próprio projeto
condutor, quando houver. O Módulo 01 está em construção, com as aulas 01 e 02
publicadas; os Módulos 02 e 03 estão planejados.

## [Módulo 01: IA em Rust com Rig](./ia/index.md)

O projeto condutor é o **`estante`**, um CLI local para perguntar aos próprios
arquivos Markdown e PDF com fonte citada, construído incrementalmente com Rig,
Ollama local (`gemma4:e2b`) e vector store SQLite local (`rig-sqlite`).

### Publicado (aulas 01 e 02)

- IA generativa, modelos de fundação, tokens, janela de contexto, amostragem e
  alucinação
- Prompt, RAG, ferramentas, agentes, memória, MCP e finetune: o mapa das
  aplicações
- Onde o Rust entra e comparação com Spring AI, LangChain4j, LangChainGo,
  Genkit Go e Eino
- Testes de IA com `rig::test_utils` e `rig-cassette`, e primeiro contato com
  Ollama local (`gemma4:e2b`)
- Primeiro agente com Rig: provider, prompt de sistema e pergunta, com Ollama
  como padrão e DeepSeek, OpenAI e Gemini opcionais por variável de ambiente

### Planejado (aulas 03 a 10)

- Contexto, streaming, tokens e escolha de modelo
- Saída estruturada com tipos Rust: esquema, `serde` e validação
- Embeddings e busca semântica
- RAG para arquivos Markdown com `rig-sqlite` e fonte citada
- PDF e documentos reais: leitura, extração de texto e divisão em trechos
- Ferramentas com `#[rig_tool]`, agentes e memória entre execuções
- Avaliação, custo e operação: qualidade, latência, limites e telemetria
- Segurança, prompt injection, validação de ferramentas e MCP com `rig-rmcp`

### 📌 Laboratório

Evoluir o `estante` com indexação de Markdown e PDF, busca semântica, RAG com
fonte citada, ferramentas, memória entre execuções e uma pequena suíte de
avaliação rodando local. O laboratório é opcional, está em construção e não
bloqueia o certificado do módulo.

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
