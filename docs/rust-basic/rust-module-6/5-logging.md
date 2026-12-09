---
sidebar_position: 5
sidebar_label: Logging com log e tracing
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Logging com `log` e `tracing`

`println!` serve para depurar, mas não para produção: não tem nível, não tem
estrutura e não pode ser desligado sem recompilar. O ecossistema Rust separa a
**fachada** (`log` ou `tracing`) da **implementação** (`env_logger`,
`tracing-subscriber`).

## Objetivo

Ao final desta aula, você será capaz de:

- diferenciar fachada de implementação de log;
- usar níveis (`error`, `warn`, `info`, `debug`, `trace`);
- registrar campos estruturados com `tracing`;
- criar spans e usar `#[instrument]`;
- configurar o subscriber e o filtro por ambiente.

## Fachada e implementação

A fachada é a API que o seu código chama. A implementação decide para onde os
eventos vão: terminal, arquivo, JSON, OpenTelemetry. Trocar a implementação não
exige mudar as chamadas.

Para a pilha simples, use `log` com `env_logger`:

```toml showLineNumbers
[dependencies]
log = "0.4"
env_logger = "0.11"
```

```rust showLineNumbers
fn main() {
    env_logger::init();
    log::info!("aplicação iniciada");
}
```

Para spans e campos, use `tracing` com `tracing-subscriber`:

```toml showLineNumbers
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

`log` é a fachada histórica, com macros como `info!` e `error!`. `tracing`
estende a ideia com **spans** e **campos estruturados**. Muitas bibliotecas
emitem eventos `log`, e o `tracing` consegue capturá-los com a feature
`tracing-log`.

## Níveis

| Nível | Uso típico |
| --- | --- |
| `error` | falha que interrompe a operação |
| `warn` | situação suspeita, mas recuperável |
| `info` | evento de negócio relevante |
| `debug` | detalhe útil em desenvolvimento |
| `trace` | rastreamento fino, quase sempre desligado |

O filtro padrão costuma ser `info`. Em produção, `debug` e `trace` ficam
desligados; em investigação, você os liga por configuração, sem recompilar.

## `tracing` com campos

<InteractiveCodeSnippet
    src="code/mod6/tracing-exemplo.rs"
    allowExecute={true}
    allowEdit={true} />

`info!(usuario, "login aceito")` registra o campo `usuario` separado da
mensagem. A saída estruturada permite filtrar e agregar por campo em vez de
parsear texto.

`#[instrument(skip(senha))]` cria um span com os argumentos da função, exceto os
que você esconder. Nunca registre senha, token ou dado pessoal. O `skip` não é
opcional em código sério: é requisito de segurança.

`tracing_subscriber::fmt()` imprime no terminal. Para JSON, use
`tracing_subscriber::fmt().json()` com o recurso `json` habilitado. Para
produção, a configuração costuma vir de `RUST_LOG` com `EnvFilter` (recurso
`env-filter`).

## Estrutura em vez de string

Evite concatenar tudo em uma mensagem:

```rust showLineNumbers
// Pior: o campo se perde no texto.
tracing::info!("produto {} criado por {}", id, usuario);

// Melhor: campos separados, filtráveis.
tracing::info!(produto_id = id, usuario, "produto criado");
```

A segunda forma permite consultas como "todos os eventos do usuário X" sem
expressão regular. O campo também aparece em exporters de tracing distribuído.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

A regra é logar **eventos**, não linhas de código. "Produto criado" com
`produto_id` e `usuario` é um evento; "entrei na função criar" é ruído.

Se a operação tem início e fim, use um span. O span agrupa os eventos daquela
operação e permite medir duração. É o alicerce da observabilidade do Módulo 10.

</div>
<div className="col col--5">

<LessonFigure
    name="seguranca"
    alt="Ferris com um escudo ao lado de registros organizados, representando logging seguro e estruturado."
    caption="Registre o evento, esconda o segredo."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Nenhum log aparece | nenhum erro, saída vazia | inicialize o subscriber |
| Logar senha ou token | nenhum erro, vazamento de segredo | use `skip` e não registre o valor |
| Concatenar campos na mensagem | nenhum erro, perde estrutura | use campos nomeados |
| Filtrar por `RUST_LOG` sem `EnvFilter` | nenhum erro, filtro ignorado | habilite o recurso `env-filter` |
| Logar e retornar o mesmo erro | log duplicado | logue na borda |

## Resumo

- `log` e `tracing` são fachadas; o subscriber é a implementação.
- Níveis permitem ligar e desligar detalhe sem recompilar.
- `tracing` adiciona spans e campos estruturados.
- `#[instrument(skip(...))]` cria spans e evita vazar segredos.
- Registre eventos de negócio com campos, não texto concatenado.

<LessonComplete
    moduleId="rust-basic-module-6"
    lessonId="5-logging"
/>

Falta fechar a arquitetura: onde cada erro vive e como ele chega ao chamador.
Veja [erros em APIs e arquitetura](./6-erros-api.md).
