---
sidebar_position: 1
sidebar_label: 1. O que é IA generativa
pagination_label: 'Extras: Módulo 01: IA em Rust com Rig'
---

import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# O que é IA generativa e onde o Rust entra

Você já programa e provavelmente já conversou com um chat baseado em LLM. A
pergunta deste módulo é outra: como um modelo de linguagem vira componente de
um programa que você escreve, testa e distribui? Nesta aula você monta o
vocabulário e faz o primeiro contato com um modelo rodando local.

## Objetivo

Ao final desta aula, você será capaz de:

- diferenciar treinar um modelo de construir uma aplicação com modelo de
  fundação, e dizer qual dos dois é o trabalho de um AI engineer;
- explicar o que é token, janela de contexto, inferência, amostragem e
  temperatura, e por que a mesma pergunta pode gerar respostas diferentes;
- reconhecer prompt, saída estruturada, embeddings, RAG, ferramentas, agentes,
  memória, MCP e finetune, sabendo onde cada um entra no módulo;
- decidir em que situações Rust é a escolha certa para esse tipo de aplicação e
  em quais o ecossistema Python continua sendo o caminho;
- traduzir para o Rig a experiência que você já tem em Java (Spring AI,
  LangChain4j) ou Go (LangChainGo, Genkit Go, Eino);
- reconhecer como testar uma aplicação de IA sem comparar texto exato e sem
  chave real, usando `rig::test_utils` e `rig-cassette`;
- instalar o Ollama, rodar o `gemma4:e2b` localmente e fazer a primeira
  pergunta.

## Construir aplicação não é treinar modelo

Um LLM moderno é um **modelo de fundação**: um modelo grande, treinado antes
em uma quantidade enorme de texto e capaz de atender a muitas tarefas
diferentes sem treinamento específico. Quem constrói a aplicação não treina
nada; escolhe um modelo, aponta para ele e encaixa esse modelo no programa.

<LessonFigure
    name="ia"
    alt="Ferris usando um notebook com o logotipo do Rig, com a llama do Ollama ao lado e o logotipo do Rig na parede."
    caption="Ollama roda o modelo local; Rig conecta esse modelo ao seu programa Rust."
    size="small"
    align="right"
/>

Existem dois trabalhos que costumam ser confundidos:

- **Treinar e ajustar modelo:** coletar dados, rodar GPUs, ajustar pesos,
  avaliar benchmarks. É pesquisa e engenharia de ML, feita majoritariamente em
  Python.
- **Construir aplicação com modelo:** escolher o modelo, escrever prompt, dar
  contexto, chamar ferramentas, guardar estado, medir custo, latência e
  qualidade, e lidar com os erros. Isto é **AI engineering**, e é o que este
  módulo ensina.

A distinção importa porque muda o que você precisa dominar. Para a aplicação,
não é preciso cálculo de gradiente nem arquitetura interna de transformer. É
preciso entender o comportamento do modelo como componente: o que entra, o que
sai, quanto custa, onde falha e como testar. O modelo de fundação é uma
dependência externa, cara e não determinística; o restante do sistema continua
sendo software normal.

## O que é um LLM, na prática

Por baixo, um LLM é uma função que recebe uma sequência de tokens e devolve
probabilidades para o próximo token. Gerar uma resposta é repetir esse passo:
escolher um token, acrescentar ao texto, calcular de novo, até o fim ou até um
limite. Não existe consulta a banco nem cópia de uma resposta pronta; o texto é
construído token a token.

- **Token:** é a unidade que o modelo processa. Não é palavra nem caractere:
  uma palavra comum pode virar um token, uma palavra longa ou rara pode virar
  vários, e a divisão depende do tokenizer do modelo. Como regra grosseira,
  um token fica perto de quatro caracteres em inglês; em português a variação é
  maior.
- **Inferência:** é a execução do modelo para gerar a resposta, em oposição ao
  treino. Tempo, memória e custo crescem com os tokens lidos (entrada) e
  escritos (saída). A geração é sequencial, então a saída costuma dominar a
  latência.
- **Janela de contexto:** é o total de tokens que o modelo consegue ver de uma
  vez. Entram nela o prompt de sistema, o histórico da conversa, os documentos
  recuperados, os resultados de ferramentas e a resposta que está sendo
  escrita. Se você passar do limite, algo precisa ser cortado, resumido ou
  substituído por recuperação sob demanda.
- **Amostragem e temperatura:** o modelo não devolve um texto, devolve uma
  distribuição de probabilidade sobre o próximo token. A amostragem escolhe um
  token dessa distribuição. Temperatura baixa concentra a escolha nos tokens
  mais prováveis; temperatura alta achata a distribuição e aumenta a
  variedade. `top_p` e `top_k` limitam o conjunto de candidatos.
- **Natureza probabilística e alucinação:** o modelo produz uma continuação
  plausível, não um fato verificado. Por isso ele pode inventar um nome de API,
  uma data ou uma citação com bastante confiança. Isso é uma característica da
  abordagem, não um bug que um prompt melhor resolve de vez.

Temperatura zero deixa a resposta mais repetível, mas não é garantia matemática
de determinismo: hardware, lote, ordem de operações de ponto flutuante, versão
do provedor e o próprio tokenizer podem mudar o resultado. Trate a saída do
modelo como entrada não confiável e valide antes de usar.

## Vocabulário mínimo

Estas são as peças que aparecem no restante do módulo:

| Peça | O que é | Onde entra |
| --- | --- | --- |
| Prompt | Texto de entrada, normalmente dividido em prompt de sistema (instruções) e mensagem do usuário | Aulas 02 e 03 |
| Janela de contexto | Limite de tokens que o modelo vê por vez | Aula 03 |
| Saída estruturada | Pedir a resposta em um esquema, como JSON, que vira um tipo Rust validado | Aula 04 |
| Embedding | Vetor que representa o significado de um trecho de texto | Aula 05 |
| Busca semântica | Encontrar trechos parecidos comparando embeddings, não palavras exatas | Aula 05 |
| RAG | Recuperar trechos relevantes, colocá-los no contexto e pedir resposta com fonte | Aula 06 |
| Ferramenta (tool) | Função do seu programa que o modelo pode pedir para executar | Aula 08 |
| Agente | Loop em que o modelo decide, chama ferramenta, observa o resultado e continua | Aula 08 |
| Memória | Mensagens e fatos que sobrevivem entre execuções | Aula 08 |
| MCP | Protocolo para expor ferramentas e recursos a clientes de IA | Aula 10 |
| Finetune | Ajustar os pesos do modelo com dados próprios | Fora do escopo; conhecer para decidir |

O fio condutor do projeto `estante` é o **RAG** (*Retrieval-Augmented
Generation*). Em vez de esperar que o modelo saiba o que está nos seus arquivos,
o programa recupera os trechos mais relevantes para a pergunta, coloca esses
trechos no contexto e instrui o modelo a responder usando só eles e citar a
fonte. O conhecimento passa a vir de documentos que você atualiza, sem
retreinar nada.

## Onde o Rust entra e onde ele fica de fora

<LessonFigure
    name="embarcado"
    alt="Ferris conectando uma placa eletrônica a um monitor com o logotipo do Rig, ao lado do texto IA no mundo real."
    caption="Rust leva IA para CLIs, serviços e dispositivos no mundo real; neste módulo o foco é a casca de produção."
    size="small"
    align="right"
/>

Rust ganha quando o modelo é um componente dentro de um software que precisa ser
distribuído, integrado e operado:

- **CLI e binário único:** o `estante` pode ser distribuído como um executável
  só, sem runtime Python, sem `venv` e sem `pip install`.
- **Serviço e integração:** `axum` e Tokio já estão no seu repertório depois da
  trilha intermediária; o agente pode virar rota HTTP ou worker dentro de um
  backend que já é Rust.
- **Tipagem e segurança de memória:** resposta do modelo é string não confiável.
  `serde`, enums e validação transformam essa string em um tipo com invariantes
  verificadas, e o compilador ajuda a não vazar chave nem estado entre
  requisições.
- **Desempenho e concorrência:** streaming, paralelismo na geração de
  embeddings e controle de alocações ficam previsíveis com as ferramentas que o
  curso já cobriu.
- **Operação:** binário pequeno, container leve, tempo de partida curto e
  distribuição simples.

Rust perde nas partes em que o ecossistema manda:

- **Treino, ajuste e pesquisa de ML:** PyTorch, JAX, CUDA, datasets e
  ferramentas de fine-tuning são Python-first.
- **Prototipagem de experimentos:** notebooks, bibliotecas de análise e
  exemplos prontos vivem em Python.
- **Cobertura de SDKs:** o Rig fala com mais de vinte provedores, mas recursos
  novos costumam aparecer primeiro nos SDKs Python. Às vezes o caminho é chamar
  a API HTTP do provedor diretamente.
- **Maturidade do framework:** o Rig é pré-1.0 e quebra API entre versões. Fixe
  a versão e leia o changelog antes de atualizar.

Resumo da escolha: Rust é excelente para a **casca de produção** ao redor do
modelo; Python continua sendo o lugar do **modelo, dos dados e da pesquisa**.

## Quem vem de Java ou Go

Se você já usou Spring AI, LangChain4j, LangChainGo, Genkit Go ou Eino, as
peças são praticamente as mesmas. O que muda é a forma de expressar: em Rust os
tipos carregam o contrato, os erros voltam por `Result` e a concorrência passa
por Tokio.

### Java: Spring AI, LangChain4j e Rig

| Papel | Spring AI / LangChain4j | Rig 0.48.0 |
| --- | --- | --- |
| Cliente de chat | `ChatClient`, `AiServices` | `AgentBuilder` e `Agent`, com `prompt` e `stream` |
| Prompt de sistema | system prompt padrão, anotação de sistema | `preamble` no `AgentBuilder` |
| Ferramenta | `@Tool` | `#[rig_tool]` em uma função que retorna `Result` |
| Memória | `ChatMemory` e advisors de memória | módulo `rig::memory` (feature `memory`), com histórico, compactação e sessões |
| RAG e vector store | `VectorStore`, `EmbeddingStore` e retriever | trait `VectorStoreIndex` com `rig-sqlite` ou `rig-postgres`; embeddings locais com `rig-fastembed` |
| MCP | suporte a MCP dos frameworks | `rig-rmcp` (feature `rmcp`) |
| Observabilidade | Micrometer e actuator | módulo `rig::telemetry`, seguindo as convenções OpenTelemetry GenAI |

### Go: LangChainGo, Genkit Go, Eino e Rig

Em Go o ecossistema é mais fragmentado: é comum combinar LangChainGo para
chains, ferramentas e memória, Genkit Go ou Eino para fluxos e agentes, um SDK
de provedor como o do Ollama e o SDK oficial de MCP. O Rig concentra essas
peças em uma API só, mas a divisão de responsabilidades é parecida:

| Papel | Go (LangChainGo, Genkit Go, Eino) | Rig 0.48.0 |
| --- | --- | --- |
| Cliente de chat | `llms.Model` e `chains` do LangChainGo, `Generate` do Genkit, `ChatModel` do Eino | `AgentBuilder` e `Agent`, com `prompt` e `stream` |
| Ferramenta | `tools.Tool` do LangChainGo, tools do Genkit, `Tool` do Eino | `#[rig_tool]` em uma função que retorna `Result` |
| Memória | pacote `memory` do LangChainGo e sessões do Genkit ou Eino | `rig::memory` (feature `memory`) |
| RAG e vector store | `vectorstores` e retrievers do LangChainGo, retriever do Genkit, retriever do Eino | `VectorStoreIndex` com `rig-sqlite` ou `rig-postgres` |
| MCP | `modelcontextprotocol/go-sdk` | `rig-rmcp` (feature `rmcp`) |
| Observabilidade | OpenTelemetry Go | `rig::telemetry`, convenções OpenTelemetry GenAI |

A diferença de linguagem aparece no dia a dia: em Go o erro é um valor
devolvido e checado com `if err != nil`; em Rust ele volta em `Result` e o `?`
propaga. Em Go a concorrência usa goroutines e canais; em Rust o agente usa
`async` com Tokio e canais. A ideia de agente com ferramentas, memória e RAG é
a mesma dos dois lados.

Os nomes da coluna do Rig são da versão 0.48.0. Como o framework é pré-1.0 e a
API muda entre versões, leia as tabelas como referência conceitual: as peças
que existem dos dois lados são as mesmas (cliente de chat, ferramenta, memória,
vector store, MCP, telemetria), mas os nomes exatos você confere na versão
fixada no `Cargo.toml`.

## O que este módulo não faz

- Não ensina a treinar modelo do zero nem a fazer fine-tuning com GPU.
- Não aprofunda a matemática interna de transformers nem aprendizado de máquina
  teórico.
- Não cobre servir modelo em escala nem infraestrutura de GPU.
- Não substitui a documentação oficial do Rig; o módulo mostra o caminho e a
  versão que funciona.
- Não é um guia de Python. Todos os exemplos são em Rust.

## Mão na massa: primeiro contato com o Ollama

O [Ollama](https://ollama.com) roda modelos localmente e expõe uma API HTTP em
`http://localhost:11434`. É essa API que o Rig vai chamar na aula 02. Por
enquanto, vamos usar o próprio Ollama para conversar com o modelo.

No Linux, o instalador oficial é um script. No macOS e no Windows, baixe o app
em [ollama.com/download](https://ollama.com/download) e abra uma vez para
iniciar o servidor.

```bash showLineNumbers
# Linux: instala o Ollama
curl -fsSL https://ollama.com/install.sh | sh

# macOS e Windows: baixe o app em https://ollama.com/download
# e abra uma vez para iniciar o servidor.

# Confere a instalação
ollama --version

# Baixa o modelo na primeira execução e abre o chat
ollama run gemma4:e2b
```

A primeira execução baixa vários gigabytes. O padrão do curso é `gemma4:e2b`,
uma variante leve que cabe em notebooks; a família `gemma4` também tem
`gemma4:e4b`, `gemma4:12b` e `gemma4:31b`, que pedem mais memória e VRAM. O
nome do modelo é só configuração e você troca quando quiser.

No chat, pergunte algo que você sabe responder e observe o comportamento:

```text
>>> Explique em duas frases o que é ownership em Rust.
Ownership é o conjunto de regras que define quem é dono de cada valor em Rust
e quando esse valor deixa de existir. Cada valor tem um dono por vez, e o
compilador verifica em tempo de compilação se esse contrato foi respeitado.

>>> /bye
```

A saída real varia a cada execução, de modelo para modelo e de máquina para
máquina; o bloco acima é apenas um exemplo encurtado. Digite `/bye` para sair.
Se o servidor não estiver rodando no Linux, inicie com `ollama serve` em outro
terminal. `ollama list` mostra os modelos baixados e `ollama pull gemma4:e2b`
baixa uma variante sem abrir o chat.

## Testes com IA não são teste de texto exato

A resposta de um modelo varia, então um teste que compara a frase inteira
quebra sem que o código esteja errado. Teste o que é determinístico: o parsing
da resposta, a escolha da ferramenta, o trecho recuperado, o erro tratado e o
limite de passos. O Rig traz duas peças para isso:

- **`rig::test_utils`** (feature `test-utils`): clientes HTTP falsos, respostas
  roteirizadas, embeddings e ferramentas de teste para exercitar o agente sem
  provedor real;
- **`rig-cassette`**: grava e reproduz as trocas HTTP com o provedor, para que
  o teste de integração rode em CI sem chave e sem rede.

No `Cargo.toml` de teste, as duas entram como dependências de desenvolvimento e
a versão fica fixada junto com a do Rig:

```toml showLineNumbers
[dependencies]
rig = "=0.48.0"

[dev-dependencies]
rig = { version = "=0.48.0", features = ["test-utils"] }
rig-cassette = "=0.48.0"
```

A partir da aula 02, cada exemplo de código vem com pelo menos um teste que roda
sem Ollama e sem chave. Um teste com o modelo real é opcional e fica marcado
para rodar localmente.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| A mesma pergunta gera respostas diferentes | A geração passa por amostragem, não é uma consulta | Teste estrutura e propriedades, não texto exato; temperatura baixa reduz variação, mas não garante igualdade |
| A resposta piora quando você cola tudo | Contexto demais dilui o sinal, ocupa a janela e encarece | Mande só os trechos relevantes; é o que o RAG da aula 06 faz |
| Aparece API ou citação que não existe | Alucinação: texto plausível não é fato verificado | Exija fonte, valide o formato e confira o trecho citado; trate a saída como entrada não confiável |
| O exemplo não conecta no Ollama | Servidor desligado ou modelo com nome diferente | Cheque `ollama list` e `ollama serve`; registre a tag exata do modelo na configuração |

## Resumo

- Modelo de fundação é uma dependência pronta; construir aplicação com ele é AI
  engineering, e treinar modelo é outro trabalho.
- LLM gera texto token a token por amostragem, com janela de contexto limitada
  e resposta probabilística; alucinação é parte do terreno.
- Prompt, saída estruturada, embeddings, RAG, ferramentas, agentes, memória,
  MCP e finetune são as peças que você vai usar ou reconhecer ao longo do
  módulo.
- Rust brilha na casca de produção (CLI, serviço, tipagem, operação) e perde
  em treino, pesquisa e ecossistema Python de ML.
- Spring AI e LangChain4j, no lado Java, e LangChainGo, Genkit Go e Eino, no
  lado Go, têm equivalentes conceituais diretos no Rig 0.48.0.
- Teste de IA valida estrutura, ferramenta, recuperação e erro, não texto
  exato; `rig::test_utils` e `rig-cassette` rodam sem chave e sem rede.
- O Ollama roda o `gemma4:e2b` localmente e expõe a API que o Rig vai consumir
  na próxima aula.

## Próximo passo

Na [aula 02](./2-primeiro-agente-com-rig.md), você cria o primeiro agente com
Rig 0.48.0: monta o provider com Ollama local e `gemma4:e2b`, define o prompt de
sistema com `preamble`, envia uma pergunta com `prompt` e imprime a resposta. O
mesmo agente também funciona com DeepSeek, OpenAI ou Gemini, escolhidos por
variável de ambiente e sem chave no repositório. A aula inclui teste com `rig::test_utils`
que roda sem Ollama e sem rede.

## Para se aprofundar

- **AI Engineering** (Chip Huyen, 2025)
  - capítulo 1, *Introduction to Building AI Applications with Foundation
    Models*: seções *The Rise of AI Engineering* e *The AI Engineering Stack*
    para a diferença entre AI engineering, ML engineering e desenvolvimento de
    aplicação;
  - capítulo 2, *Understanding Foundation Models*: seção *Sampling*
    (*Sampling Fundamentals*, *Sampling Strategies* e *The Probabilistic Nature
    of AI*) para tokens, amostragem, temperatura e alucinação.
- **Inteligência Artificial** (Stuart Russell e Peter Norvig, 3ª edição, 2013)
  - capítulo 1, seção 1.1, *O que é IA?*;
  - capítulo 2, seções 2.1 a 2.3, *Agentes e ambientes*, *Bom comportamento: o
    conceito de racionalidade* e *A natureza dos ambientes*.

  O livro é anterior aos LLMs: use a noção de agente e ambiente como vocabulário
  clássico, não como descrição de um agente baseado em modelo de fundação.

<LessonComplete
    moduleId="rust-extra-ia"
    lessonId="1-o-que-e-ia-generativa"
/>
