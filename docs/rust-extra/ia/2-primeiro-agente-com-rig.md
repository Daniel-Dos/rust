---
sidebar_position: 2
sidebar_label: 2. Primeiro agente com Rig
pagination_label: 'Extras: Módulo 01: IA em Rust com Rig'
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Primeiro agente com Rig e Ollama

Na aula anterior você conversou com o `gemma4:e2b` pelo terminal do Ollama. Agora
quem monta a pergunta é o seu programa Rust. O `estante` recebe uma pergunta,
chama o modelo pelo Rig e imprime a resposta.

<LessonFigure
    name="estante"
    alt="Ferris ao lado de uma estante com o logotipo do Rig; arquivos Markdown e PDF entram na estante e um terminal mostra uma pergunta e uma resposta."
    caption="O estante começa pequeno: nesta aula ele recebe uma pergunta, chama o modelo e imprime uma resposta."
    size="small"
    align="right"
/>

O projeto começa pequeno e vai crescer aula a aula. Nesta primeira versão não
existe RAG, ferramenta, memória nem streaming. Existe um agente, um prompt de
sistema e uma pergunta.

Por baixo, o Rig monta a requisição com o prompt de sistema e a sua pergunta,
envia ao provedor configurado (por padrão, o endpoint local do Ollama) e
devolve o texto. O agente não conhece o provedor: você troca o modelo por
configuração, e os testes rodam com um dublê em memória, sem chave e sem rede.

## Objetivo

Ao final desta aula, você será capaz de:

- criar o crate `estante` com Rig 0.48.0 fixado e sem a feature `cli`;
- separar CLI, provider, agente, prompt e erro em módulos pequenos;
- montar um agente com `Ollama`, `AgentBuilder`, `preamble` e `prompt`;
- usar o Ollama local como provider padrão e trocar para DeepSeek, OpenAI ou
  Gemini por variável de ambiente, sem mudar o agente;
- testar o agente com `rig::test_utils`, sem Ollama, sem chave e sem rede.

## O que vamos construir

O comando principal continua sendo um só:

```bash showLineNumbers
cargo run -- "O que é ownership?"
```

O texto impresso vem do modelo e pode variar entre execuções. O que não varia é
o contrato do programa: uma pergunta entra, uma resposta sai. Sem argumento, o
CLI mostra o uso:

```text
Uso: cargo run -- "sua pergunta"
```

## Criar o projeto e fixar as dependências

Crie o crate e substitua o `Cargo.toml` pelo abaixo:

```bash showLineNumbers
cargo new estante --vcs none
cd estante
```

```toml showLineNumbers
[package]
name = "estante"
version = "0.1.0"
edition = "2024"
rust-version = "1.100"
publish = false

[dependencies]
rig = { version = "=0.48.0", default-features = false, features = ["agent", "reqwest", "rustls"] }
thiserror = "2"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }

[dev-dependencies]
rig = { version = "=0.48.0", default-features = false, features = ["agent", "reqwest", "rustls", "test-utils"] }
```

Três detalhes importam:

- `rig = "=0.48.0"` fixa a versão. O Rig é pré-1.0 e quebra API entre
  versões; o `=` impede que um `cargo update` mude o exemplo.
- `default-features = false` evita a feature `cli`, que traz o binário de
  coding agent do Rig. Ficam só `agent`, `reqwest` e `rustls`, o necessário
  para o agente HTTP.
- `test-utils` entra como dependência de desenvolvimento. Os testes usam o
  dublê do Rig e não precisam de provedor real.

O projeto de referência desta aula fica em
[`static/code/ia/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/ia/projeto)
e também em
[`lets-rust-codigo/extras/ia/estante`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/extras/ia/estante).
Copie o seu para onde preferir; a estrutura é a mesma.

## Separar responsabilidades

Nenhum `mod.rs`. Cada módulo com submódulos usa um arquivo de entrada ao lado da
pasta, que é o padrão moderno do Rust:

```text showLineNumbers
estante/
├── Cargo.toml
├── Cargo.lock
└── src/
    ├── main.rs
    ├── lib.rs
    ├── erro.rs
    ├── provedor.rs
    ├── provedor/
    │   ├── configuracao.rs
    │   ├── cliente.rs
    │   ├── ollama.rs
    │   ├── deepseek.rs
    │   ├── openai.rs
    │   └── gemini.rs
    ├── agente.rs
    └── agente/
        ├── chamada.rs
        └── prompt.rs
```

Cada arquivo tem um motivo para existir:

- `main.rs` lê a pergunta e imprime a resposta. Não conhece Rig.
- `provedor/configuracao.rs` decide qual provider usar. Ollama é o padrão.
- `provedor/cliente.rs` monta o provider escolhido e devolve um modelo.
- `provedor/ollama.rs`, `provedor/deepseek.rs`, `provedor/openai.rs` e
  `provedor/gemini.rs` sabem criar o cliente de cada fornecedor e escolher o
  modelo padrão.
- `agente/prompt.rs` guarda o prompt de sistema.
- `agente/chamada.rs` monta o agente e faz uma pergunta. É o único caminho de
  conversa com o modelo, igual para os quatro providers.
- `erro.rs` reúne os erros que podem encerrar o comando.

O ponto que mantém o agente independente do provider é o tipo `Modelo`:

:::info[Exemplos no editor]
Os arquivos Rust desta aula aparecem no editor interativo para leitura, edição,
cópia e download. O Rig não está no Rust Playground, então o botão de execução
fica desativado; rode os testes e o CLI no projeto Cargo local.
:::

<InteractiveCodeSnippet
    src="code/ia/provedor.rs"
    allowExecute={false}
    allowEdit={true} />

`DynModel<Completion>` é o modelo com o tipo concreto do provider apagado. O
`AgentBuilder::new` aceita esse tipo, então `ollama::modelo()`,
`deepseek::modelo()`, `openai::modelo()` e `gemini::modelo()` devolvem a mesma
coisa. O agente não sabe qual fornecedor respondeu.

## Configurar o provider

O Ollama é o padrão. A variável `ESTANTE_PROVEDOR` só é necessária para trocar:

<InteractiveCodeSnippet
    src="code/ia/provedor-configuracao.rs"
    allowExecute={false}
    allowEdit={true} />

`de_ambiente` lê o valor e delega a regra para `interpretar`. Essa separação
permite testar o padrão, os nomes aceitos e o erro de nome inválido sem alterar
variáveis de ambiente do processo.

## Montar cada provider

O provider do Ollama não precisa de chave nem de endereço explícito. O cliente
aponta para o daemon local e usa o modelo padrão do curso:

<InteractiveCodeSnippet
    src="code/ia/provedor-ollama.rs"
    allowExecute={false}
    allowEdit={true} />

DeepSeek, OpenAI e Gemini seguem o mesmo formato. A diferença é que os três
leem a chave do ambiente e podem falhar antes de existir um modelo:

<InteractiveCodeSnippet
    src="code/ia/provedor-deepseek.rs"
    allowExecute={false}
    allowEdit={true} />

<InteractiveCodeSnippet
    src="code/ia/provedor-openai.rs"
    allowExecute={false}
    allowEdit={true} />

<InteractiveCodeSnippet
    src="code/ia/provedor-gemini.rs"
    allowExecute={false}
    allowEdit={true} />

`DEEPSEEK_V4_FLASH`, `GPT_5_4_MINI` e `GEMINI_3_8_FLASH` são constantes do
próprio Rig. Elas resolvem, nesta versão, para `deepseek-v4-flash`,
`gpt-5.4-mini` e `gemini-3.8-flash`. Usar as constantes evita espalhar nomes de
modelo pelo código.

O arquivo que escolhe e monta o provider fica pequeno de propósito:

<InteractiveCodeSnippet
    src="code/ia/provedor-cliente.rs"
    allowExecute={false}
    allowEdit={true} />

Esse é o único `match` de provider do projeto. O agente não participa da
escolha.

## O erro do CLI

O `erro.rs` usa `thiserror` para dar mensagem legível a cada falha:

<InteractiveCodeSnippet
    src="code/ia/erro.rs"
    allowExecute={false}
    allowEdit={true} />

O `PromptError` do Rig é grande. Guardar `Box<PromptError>` mantém o enum
pequeno e evita carregar esse tamanho em todo `Result` do projeto.

## Montar o agente e perguntar

O prompt de sistema é uma constante separada. Ele será reescrito quando o
`estante` ganhar contexto de arquivos, na aula de RAG:

<InteractiveCodeSnippet
    src="code/ia/agente-prompt.rs"
    allowExecute={false}
    allowEdit={true} />

O agente é montado em um caminho único. `preamble` define o prompt de sistema;
`prompt` envia a pergunta do usuário; `output` devolve o texto aceito:

<InteractiveCodeSnippet
    src="code/ia/agente-chamada.rs"
    allowExecute={false}
    allowEdit={true} />

`responder_com` recebe o modelo já montado. É isso que permite testar o agente
com o dublê do Rig sem passar por variável de ambiente, chave ou rede.

Faltam as portas de entrada dos módulos e o CLI:

<InteractiveCodeSnippet
    src="code/ia/lib.rs"
    allowExecute={false}
    allowEdit={true} />

<InteractiveCodeSnippet
    src="code/ia/agente.rs"
    allowExecute={false}
    allowEdit={true} />

<InteractiveCodeSnippet
    src="code/ia/main.rs"
    allowExecute={false}
    allowEdit={true} />

O `main.rs` faz só o que é papel do CLI: lê argumentos, trata pergunta vazia,
imprime resposta ou erro e devolve um código de saída. Nenhuma regra de provider
ou de agente mora ali.

## Rodar com o Ollama

Com o daemon do Ollama ativo e o `gemma4:e2b` baixado, rode:

```bash showLineNumbers
cargo run -- "O que é ownership?"
```

O programa usa o provider padrão, sem variável de ambiente. O pedido é montado
com o prompt de sistema e a sua pergunta, enviado ao Ollama e impresso no
terminal. A resposta depende do modelo e da amostragem; não compare o texto com
uma saída fixa.

## Trocar de provider sem mudar o agente

Os três providers remotos são opcionais. Use apenas se não quiser o Ollama
local, com a chave na variável de ambiente do seu shell:

```bash showLineNumbers
ESTANTE_PROVEDOR=deepseek DEEPSEEK_API_KEY=... cargo run -- "O que é ownership?"

ESTANTE_PROVEDOR=openai OPENAI_API_KEY=... cargo run -- "O que é ownership?"

ESTANTE_PROVEDOR=gemini GEMINI_API_KEY=... cargo run -- "O que é ownership?"
```

| Provider | `ESTANTE_PROVEDOR` | Chave | Modelo padrão |
| --- | --- | --- | --- |
| Ollama | ausente ou `ollama` | não precisa | `gemma4:e2b` |
| DeepSeek | `deepseek` | `DEEPSEEK_API_KEY` | `deepseek-v4-flash` |
| OpenAI | `openai` | `OPENAI_API_KEY` | `gpt-5.4-mini` |
| Gemini | `gemini` | `GEMINI_API_KEY` | `gemini-3.8-flash` |

:::info[Provedores opcionais]
A base do curso é o Ollama local. DeepSeek, OpenAI e Gemini existem para o
aluno que não puder ou não quiser rodar o modelo na própria máquina. Só o
provider escolhido é inicializado; sem `ESTANTE_PROVEDOR`, nenhuma chave é
lida.
:::

Nenhuma chave fica no repositório. Se a variável da chave faltar, o erro cita o
que está ausente. Um nome desconhecido em `ESTANTE_PROVEDOR` também falha com a
lista de valores aceitos, em vez de cair silenciosamente no Ollama.

## Testar o agente com dublê, sem Ollama e sem chave

Todo o módulo segue a mesma regra: cada aula traz pelo menos um teste que roda
com `cargo test` sem Ollama, sem chave e sem rede. Nesta aula, o teste central
troca só o modelo por um **dublê** roteirizado do `rig::test_utils` e executa o
mesmo `responder_com` da produção.

A ideia é não simular o próprio agente. O limite externo é o modelo; o resto é
o seu código. Como `responder_com` recebe um `Modelo`, o teste injeta um
`DynModel<Completion>` em memória e confere o que o agente montou e devolveu.

O teste fica no fim de `agente/chamada.rs` e também aparece no editor acima.
Separado para leitura:

```rust showLineNumbers
#[cfg(test)]
mod testes {
    use rig::Model;
    use rig::test_utils::MockTurn;

    use super::*;

    const PERGUNTA: &str = "O que é ownership?";
    const RESPOSTA: &str = "Ownership é a regra que dá a cada valor um único dono por vez.";

    #[tokio::test]
    async fn agente_envia_prompt_de_sistema_e_devolve_a_resposta_do_modelo() {
        let dublê = Model::from_turns([MockTurn::text(RESPOSTA)]);
        let modelo = dublê.clone().erase();

        let resposta = responder_com(modelo, PERGUNTA)
            .await
            .expect("resposta do dublê");

        assert_eq!(resposta, RESPOSTA);

        let requisicoes = dublê.requests();
        assert_eq!(requisicoes.len(), 1);
        assert_eq!(requisicoes[0].system_instructions(), Some(prompt::SISTEMA));
        let ultima_mensagem = requisicoes[0]
            .chat_history
            .last()
            .expect("mensagem da pergunta");
        assert_eq!(ultima_mensagem.rag_text().as_deref(), Some(PERGUNTA));
    }
}
```

O papel de cada peça:

- `#[cfg(test)] mod testes`: o bloco só compila em build de teste e, por estar
  no mesmo arquivo, enxerga o `responder_com` privado. É teste de unidade do
  módulo, não um teste de integração.
- `Model::from_turns([MockTurn::text(RESPOSTA)])`: cria um modelo falso com
  respostas roteirizadas. `MockTurn::text` devolve exatamente `RESPOSTA` no
  primeiro turno, sem HTTP.
- `dublê.clone().erase()`: `clone` mantém o original para inspecionar depois;
  `erase` apaga o tipo concreto para `DynModel<Completion>`, o mesmo tipo que
  `ollama::modelo()`, `deepseek::modelo()` e os outros devolvem.
- `responder_com(modelo, PERGUNTA)`: chama a função real do agente, com
  `AgentBuilder`, `preamble` e `prompt`. Nada do caminho de produção é trocado.
- `dublê.requests()`: lê as requisições que o agente montou. O teste confere o
  contrato do nosso código: o prompt de sistema foi enviado, a pergunta foi a
  última mensagem e a resposta do modelo voltou.

O teste não valida a qualidade do texto nem chama o Ollama. O texto do dublê é
fixo de propósito; a qualidade e a variação do modelo real são outro assunto,
tratado na aula de avaliação.

Os demais testes desta aula seguem a mesma lógica de fronteira:

- `configuracao.rs` testa o padrão Ollama, os nomes aceitos e o erro de nome
  inválido, chamando `interpretar` sem tocar em variáveis de ambiente;
- cada provider monta o modelo com uma chave fictícia, quando precisa de chave,
  e confere o identificador do modelo. Nenhum cliente envia requisição nessa
  construção.

Para rodar tudo, ou só o teste do agente:

```bash showLineNumbers
cargo test --locked
cargo test --locked agente_envia
```

Nenhum teste sobe servidor, usa chave real ou acessa a rede.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `Uso: cargo run -- "sua pergunta"` | Nenhum texto foi passado como argumento | Passe a pergunta entre aspas |
| Erro de conexão com o Ollama | Daemon desligado ou endereço diferente | Inicie o Ollama e confira com `ollama list` |
| Modelo não encontrado no Ollama | `gemma4:e2b` ainda não foi baixado | Rode `ollama pull gemma4:e2b` |
| Erro citando `DEEPSEEK_API_KEY` | Provider DeepSeek foi escolhido sem a chave | Exporte a variável antes de rodar |
| Erro citando `OPENAI_API_KEY` | Provider OpenAI foi escolhido sem a chave | Exporte a variável antes de rodar |
| Erro citando `GEMINI_API_KEY` | Provider Gemini foi escolhido sem a chave | Exporte a variável antes de rodar |
| Erro de provedor desconhecido | Valor de `ESTANTE_PROVEDOR` fora da lista | Use `ollama`, `deepseek`, `openai` ou `gemini` |
| O agente não compila após atualizar o Rig | API pré-1.0 mudou | Volte para `=0.48.0` até a aula ser revisada |

## Resumo

- O `estante` agora é um CLI que monta a pergunta, chama o modelo e imprime a
  resposta.
- O projeto separa CLI, erro, configuração de provider, construção do cliente,
  prompt e chamada do agente.
- `DynModel<Completion>` apaga o provider concreto; o agente é o mesmo para
  Ollama, DeepSeek, OpenAI e Gemini.
- Ollama com `gemma4:e2b` é o padrão e não precisa de configuração. Os outros
  providers são opcionais e entram por `ESTANTE_PROVEDOR`.
- O teste com `rig::test_utils` valida a montagem do agente sem provedor real,
  sem chave e sem rede.

## Próximo passo

Na aula 03, planejada, o `estante` ganha controle de contexto e streaming:
janela de contexto, tokens, resposta em partes e escolha de modelo sem duplicar
o código do agente. Consulte a [estrutura do módulo](./index.md) para ver a
evolução completa.

## Para se aprofundar

- **Rig 0.48.0:** [documentação da crate](https://docs.rs/rig/0.48.0/rig/);
- **`AgentBuilder`:** construtor do agente, com `preamble`, `prompt` e
  `build` na [documentação do `AgentBuilder`](https://docs.rs/rig/0.48.0/rig/struct.AgentBuilder.html);
- **`DynModel`:** modelo com wire e transporte apagados, usado para atender os
  quatro providers com o mesmo tipo em
  [documentação do `DynModel`](https://docs.rs/rig/0.48.0/rig/struct.DynModel.html);
- **Gemini:** provider do Rig em
  [documentação de `gemini`](https://docs.rs/rig/0.48.0/rig/providers/gemini/index.html);
- **Ollama:** [API local](https://github.com/ollama/ollama/blob/main/docs/api.md).

<LessonComplete
    moduleId="rust-extra-ia"
    lessonId="2-primeiro-agente-com-rig"
/>
