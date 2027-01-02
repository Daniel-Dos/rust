---
sidebar_position: 3
sidebar_label: 2. Primeiro agente com Rig
pagination_label: 'Módulo extra: IA em Rust com Rig'
---

import LessonFigure from '@site/src/components/LessonFigure';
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
envia ao endpoint local do Ollama e devolve o texto. O agente não conhece o
provedor: você troca o modelo por configuração, e os testes rodam com um dublê
em memória, sem chave e sem rede.

## Objetivo

Ao final desta aula, você será capaz de:

- criar o crate `estante` com Rig 0.48.0 fixado e sem a feature `cli`;
- separar CLI, provider, agente, prompt e erro em módulos pequenos;
- montar um agente com `Ollama`, `AgentBuilder`, `preamble` e `prompt`;
- usar o Ollama local como provider padrão e trocar para DeepSeek ou OpenAI por
  variável de ambiente, sem mudar o agente;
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
    │   └── openai.rs
    ├── agente.rs
    └── agente/
        ├── chamada.rs
        └── prompt.rs
```

Cada arquivo tem um motivo para existir:

- `main.rs` lê a pergunta e imprime a resposta. Não conhece Rig.
- `provedor/configuracao.rs` decide qual provider usar. Ollama é o padrão.
- `provedor/cliente.rs` monta o provider escolhido e devolve um modelo.
- `provedor/ollama.rs`, `provedor/deepseek.rs` e `provedor/openai.rs` sabem
  criar o cliente de cada fornecedor e escolher o modelo padrão.
- `agente/prompt.rs` guarda o prompt de sistema.
- `agente/chamada.rs` monta o agente e faz uma pergunta. É o único caminho de
  conversa com o modelo, igual para os três providers.
- `erro.rs` reúne os erros que podem encerrar o comando.

O ponto que mantém o agente independente do provider é o tipo `Modelo`:

```rust showLineNumbers
// src/provedor.rs
mod cliente;
mod configuracao;
mod deepseek;
mod ollama;
mod openai;

use rig::{DynModel, operation::Completion};

pub use cliente::criar;
pub use configuracao::{Provedor, de_ambiente};

/// Modelo de completação com o provider concreto apagado pelo Rig.
pub type Modelo = DynModel<Completion>;
```

`DynModel<Completion>` é o modelo com o tipo concreto do provider apagado. O
`AgentBuilder::new` aceita esse tipo, então `ollama::modelo()`,
`deepseek::modelo()` e `openai::modelo()` devolvem a mesma coisa. O agente não
sabe qual fornecedor respondeu.

## Configurar o provider

O Ollama é o padrão. A variável `ESTANTE_PROVEDOR` só é necessária para trocar:

```rust showLineNumbers
// src/provedor/configuracao.rs (sem os testes)
use std::str::FromStr;

use crate::erro::Erro;

/// Variável de ambiente que escolhe o provider. Ausente, o padrão é Ollama.
pub const VARIAVEL_AMBIENTE: &str = "ESTANTE_PROVEDOR";

/// Providers que a aula 02 sabe montar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Provedor {
    #[default]
    Ollama,
    DeepSeek,
    OpenAI,
}

impl FromStr for Provedor {
    type Err = Erro;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "ollama" => Ok(Self::Ollama),
            "deepseek" => Ok(Self::DeepSeek),
            "openai" => Ok(Self::OpenAI),
            outro => Err(Erro::ProvedorDesconhecido(outro.to_owned())),
        }
    }
}

/// Lê `ESTANTE_PROVEDOR`. Sem a variável, usa Ollama.
pub fn de_ambiente() -> Result<Provedor, Erro> {
    match std::env::var(VARIAVEL_AMBIENTE) {
        Ok(valor) => interpretar(Some(&valor)),
        Err(std::env::VarError::NotPresent) => Ok(Provedor::default()),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err(Erro::ProvedorDesconhecido("valor não textual".to_owned()))
        }
    }
}

/// Interpreta o valor da variável sem tocar no ambiente, para testar a regra.
pub(crate) fn interpretar(valor: Option<&str>) -> Result<Provedor, Erro> {
    match valor.map(str::trim).filter(|valor| !valor.is_empty()) {
        Some(valor) => valor.parse(),
        None => Ok(Provedor::default()),
    }
}
```

`de_ambiente` lê o valor e delega a regra para `interpretar`. Essa separação
permite testar o padrão, os nomes aceitos e o erro de nome inválido sem alterar
variáveis de ambiente do processo.

## Montar cada provider

O provider do Ollama não precisa de chave nem de endereço explícito. O cliente
aponta para o daemon local e usa o modelo padrão do curso:

```rust showLineNumbers
// src/provedor/ollama.rs (sem os testes)
use rig::providers::ollama::Ollama;

use crate::provedor::Modelo;

/// Modelo local padrão do curso, servido pelo Ollama.
pub const MODELO: &str = "gemma4:e2b";

/// Monta o cliente Ollama local e devolve o modelo apagado.
pub fn modelo() -> Modelo {
    Ollama::new().completion(MODELO).erase()
}
```

DeepSeek e OpenAI seguem o mesmo formato. A diferença é que os dois leem a
chave do ambiente e podem falhar antes de existir um modelo:

```rust showLineNumbers
// src/provedor/deepseek.rs (sem os testes)
use rig::providers::{deepseek, openai::OpenAI};

use crate::erro::Erro;
use crate::provedor::Modelo;

/// Modelo DeepSeek padrão do exemplo.
pub const MODELO: &str = deepseek::DEEPSEEK_V4_FLASH;

/// Lê `DEEPSEEK_API_KEY` e devolve o modelo apagado.
pub fn modelo() -> Result<Modelo, Erro> {
    let cliente = deepseek::from_env().map_err(|fonte| Erro::IniciarProvedor {
        provedor: "DeepSeek",
        fonte: Box::new(fonte),
    })?;

    Ok(apagar(cliente))
}

fn apagar(cliente: OpenAI) -> Modelo {
    cliente.completion(MODELO).erase()
}
```

```rust showLineNumbers
// src/provedor/openai.rs (sem os testes)
use rig::providers::openai::{self, OpenAI};

use crate::erro::Erro;
use crate::provedor::Modelo;

/// Modelo OpenAI padrão do exemplo.
pub const MODELO: &str = openai::GPT_5_4_MINI;

/// Lê `OPENAI_API_KEY` e devolve o modelo apagado.
pub fn modelo() -> Result<Modelo, Erro> {
    let cliente = OpenAI::from_env().map_err(|fonte| Erro::IniciarProvedor {
        provedor: "OpenAI",
        fonte: Box::new(fonte),
    })?;

    Ok(apagar(cliente))
}

fn apagar(cliente: OpenAI) -> Modelo {
    cliente.completion(MODELO).erase()
}
```

`DEEPSEEK_V4_FLASH` e `GPT_5_4_MINI` são constantes do próprio Rig. Elas
resolvem, nesta versão, para `deepseek-v4-flash` e `gpt-5.4-mini`. Usar as
constantes evita espalhar nomes de modelo pelo código.

O arquivo que escolhe e monta o provider fica pequeno de propósito:

```rust showLineNumbers
// src/provedor/cliente.rs
use crate::erro::Erro;
use crate::provedor::{Modelo, Provedor, deepseek, ollama, openai};

/// Escolhe o provider configurado e devolve um modelo pronto para o agente.
pub fn criar(provedor: Provedor) -> Result<Modelo, Erro> {
    match provedor {
        Provedor::Ollama => Ok(ollama::modelo()),
        Provedor::DeepSeek => deepseek::modelo(),
        Provedor::OpenAI => openai::modelo(),
    }
}
```

Esse é o único `match` de provider do projeto. O agente não participa da
escolha.

## O erro do CLI

O `erro.rs` usa `thiserror` para dar mensagem legível a cada falha:

```rust showLineNumbers
// src/erro.rs
use std::error::Error;

use rig::completion::PromptError;
use thiserror::Error;

/// Erros que podem encerrar uma pergunta do `estante`.
#[derive(Debug, Error)]
pub enum Erro {
    #[error("provedor desconhecido: {0}. Use ollama, deepseek ou openai")]
    ProvedorDesconhecido(String),

    #[error("não foi possível iniciar o provedor {provedor}: {fonte}")]
    IniciarProvedor {
        provedor: &'static str,
        #[source]
        fonte: Box<dyn Error + Send + Sync>,
    },

    #[error("falha ao perguntar ao modelo: {0}")]
    Agente(#[source] Box<PromptError>),
}

impl From<PromptError> for Erro {
    fn from(erro: PromptError) -> Self {
        Self::Agente(Box::new(erro))
    }
}
```

O `PromptError` do Rig é grande. Guardar `Box<PromptError>` mantém o enum
pequeno e evita carregar esse tamanho em todo `Result` do projeto.

## Montar o agente e perguntar

O prompt de sistema é uma constante separada. Ele será reescrito quando o
`estante` ganhar contexto de arquivos, na aula de RAG:

```rust showLineNumbers
// src/agente/prompt.rs
/// Instrução que acompanha toda pergunta enviada ao modelo.
pub const SISTEMA: &str = "Você é o estante, um assistente local que responde em português do Brasil. \
Seja direto, explique o essencial e diga quando não souber. \
Nesta versão você não consulta arquivos, banco nem ferramentas.";
```

O agente é montado em um caminho único. `preamble` define o prompt de sistema;
`prompt` envia a pergunta do usuário; `output` devolve o texto aceito:

```rust showLineNumbers
// src/agente/chamada.rs (sem os testes)
use rig::AgentBuilder;

use crate::agente::prompt;
use crate::erro::Erro;
use crate::provedor::{self, Modelo};

/// Lê o provider configurado, monta o agente e faz uma pergunta.
pub async fn perguntar(pergunta: &str) -> Result<String, Erro> {
    let selecionado = provedor::de_ambiente()?;
    let modelo = provedor::criar(selecionado)?;

    responder_com(modelo, pergunta).await
}

/// Caminho único do agente, igual para Ollama, DeepSeek e OpenAI.
async fn responder_com(modelo: Modelo, pergunta: &str) -> Result<String, Erro> {
    let agente = AgentBuilder::new(modelo).preamble(prompt::SISTEMA).build();

    let resposta = agente.prompt(pergunta).await?;

    Ok(resposta.output())
}
```

`responder_com` recebe o modelo já montado. É isso que permite testar o agente
com o dublê do Rig sem passar por variável de ambiente, chave ou rede.

Faltam as portas de entrada dos módulos e o CLI:

```rust showLineNumbers
// src/lib.rs
mod erro;

pub mod agente;
pub mod provedor;

pub use agente::perguntar;
pub use erro::Erro;
```

```rust showLineNumbers
// src/agente.rs
mod chamada;
mod prompt;

pub use chamada::perguntar;
```

```rust showLineNumbers
// src/main.rs
use std::process::ExitCode;

use estante::perguntar;

#[tokio::main]
async fn main() -> ExitCode {
    let pergunta = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let pergunta = pergunta.trim();

    if pergunta.is_empty() {
        eprintln!("Uso: cargo run -- \"sua pergunta\"");
        return ExitCode::from(2);
    }

    match perguntar(pergunta).await {
        Ok(resposta) => {
            println!("{resposta}");
            ExitCode::SUCCESS
        }
        Err(erro) => {
            eprintln!("Erro: {erro}");
            ExitCode::FAILURE
        }
    }
}
```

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

Os dois providers remotos são opcionais. Use apenas se não quiser o Ollama
local, com a chave na variável de ambiente do seu shell:

```bash showLineNumbers
ESTANTE_PROVEDOR=deepseek DEEPSEEK_API_KEY=... cargo run -- "O que é ownership?"

ESTANTE_PROVEDOR=openai OPENAI_API_KEY=... cargo run -- "O que é ownership?"
```

| Provider | `ESTANTE_PROVEDOR` | Chave | Modelo padrão |
| --- | --- | --- | --- |
| Ollama | ausente ou `ollama` | não precisa | `gemma4:e2b` |
| DeepSeek | `deepseek` | `DEEPSEEK_API_KEY` | `deepseek-v4-flash` |
| OpenAI | `openai` | `OPENAI_API_KEY` | `gpt-5.4-mini` |

:::info[Provedores opcionais]
A base do curso é o Ollama local. DeepSeek e OpenAI existem para o aluno que
não puder ou não quiser rodar o modelo na própria máquina. Só o provider
escolhido é inicializado; sem `ESTANTE_PROVEDOR`, nenhuma chave é lida.
:::

Nenhuma chave fica no repositório. Se a variável da chave faltar, o erro cita o
que está ausente. Um nome desconhecido em `ESTANTE_PROVEDOR` também falha com a
lista de valores aceitos, em vez de cair silenciosamente no Ollama.

## Testar sem Ollama e sem chave

O teste principal fica no fim de `agente/chamada.rs`. Ele usa
`rig::test_utils::MockTurn` para roteirizar uma resposta e `Model::from_turns`
para montar um modelo falso. O modelo é apagado para `DynModel<Completion>`,
igual aos providers reais, e entregue ao mesmo `responder_com` da produção:

```rust showLineNumbers
// src/agente/chamada.rs (módulo de testes)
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

O teste verifica o que é contrato do nosso código: o prompt de sistema chegou à
requisição, a pergunta do usuário chegou como última mensagem e a resposta do
modelo voltou. Ele não testa a qualidade do texto gerado nem chama o Ollama.

Os outros testes são igualmente locais:

- `configuracao.rs` testa o padrão Ollama, os nomes aceitos e o erro de nome
  inválido;
- cada provider monta o modelo com uma chave fictícia, quando precisa de chave,
  e confere o identificador do modelo. Nenhum cliente envia requisição nessa
  construção.

Rode:

```bash showLineNumbers
cargo test --locked
```

Nenhum teste sobe servidor, usa chave real ou acessa a rede.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `Uso: cargo run -- "sua pergunta"` | Nenhum texto foi passado como argumento | Passe a pergunta entre aspas |
| Erro de conexão com o Ollama | Daemon desligado ou endereço diferente | Inicie o Ollama e confira com `ollama list` |
| Modelo não encontrado no Ollama | `gemma4:e2b` ainda não foi baixado | Rode `ollama pull gemma4:e2b` |
| Erro citando `DEEPSEEK_API_KEY` | Provider DeepSeek foi escolhido sem a chave | Exporte a variável antes de rodar |
| Erro de provedor desconhecido | Valor de `ESTANTE_PROVEDOR` fora da lista | Use `ollama`, `deepseek` ou `openai` |
| O agente não compila após atualizar o Rig | API pré-1.0 mudou | Volte para `=0.48.0` até a aula ser revisada |

## Resumo

- O `estante` agora é um CLI que monta a pergunta, chama o modelo e imprime a
  resposta.
- O projeto separa CLI, erro, configuração de provider, construção do cliente,
  prompt e chamada do agente.
- `DynModel<Completion>` apaga o provider concreto; o agente é o mesmo para
  Ollama, DeepSeek e OpenAI.
- Ollama com `gemma4:e2b` é o padrão e não precisa de configuração. Os outros
  providers são opcionais e entram por `ESTANTE_PROVEDOR`.
- O teste com `rig::test_utils` valida a montagem do agente sem provedor real,
  sem chave e sem rede.

## Próximo passo

Na aula 03, planejada, o `estante` ganha controle de contexto e streaming:
janela de contexto, tokens, resposta em partes e escolha de modelo sem duplicar
o código do agente. Consulte a [estrutura do módulo](./estrutura.md) para ver a
evolução completa.

## Para se aprofundar

- **Rig 0.48.0:** [documentação da crate](https://docs.rs/rig/0.48.0/rig/);
- **`AgentBuilder`:** construtor do agente, com `preamble`, `prompt` e
  `build` na [documentação do `AgentBuilder`](https://docs.rs/rig/0.48.0/rig/struct.AgentBuilder.html);
- **`DynModel`:** modelo com wire e transporte apagados, usado para atender os
  três providers com o mesmo tipo em
  [documentação do `DynModel`](https://docs.rs/rig/0.48.0/rig/struct.DynModel.html);
- **Ollama:** [API local](https://github.com/ollama/ollama/blob/main/docs/api.md).

<LessonComplete
    moduleId="rust-extra-ia"
    lessonId="2-primeiro-agente-com-rig"
/>
