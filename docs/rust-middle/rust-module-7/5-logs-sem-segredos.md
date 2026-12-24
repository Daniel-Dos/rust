---
sidebar_position: 5
sidebar_label: 5. Logs sem segredos nem PII
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Logs sem segredos nem PII

## Objetivo

- registrar eventos úteis com `tracing` sem capturar argumentos sensíveis;
- usar `#[instrument(skip(...))]` e campos explícitos;
- evitar senha, token, cookie, corpo cru e PII em logs;
- separar log operacional de trilha de auditoria;
- testar a redação capturando os logs em memória.

<LessonFigure
    name="erros"
    alt="Ferris revisando uma pilha de logs com trechos sensíveis cobertos por tarjas de redação."
    caption="Log é dado persistido: trate senha, token e PII como se fossem gravados em disco público."
    size="small"
    align="right"
/>

O Módulo 10 do básico ensinou `tracing`, spans e correlação por request id. O
risco novo é de conteúdo: `#[tracing::instrument]` sem filtro grava os
argumentos da função em `Debug`, e um helper de erro pode despejar o corpo da
requisição inteiro. Log vaza segredo com a mesma facilidade com que ajuda a
depurar.

## O que nunca entra no log

- header `Authorization`, cookie de sessão, `Set-Cookie`, API keys e tokens;
- senha em texto puro, hash de senha ou pergunta de recuperação;
- corpo completo de `POST /login` ou de cadastro;
- dados pessoais como e-mail, CPF, telefone, endereço, cartão e geolocalização
  precisa, a menos que exista base legal e finalidade específicas;
- `Debug` de structs de configuração ou de credenciais sem redação.

Em vez de capturar o objeto todo, logue campos escolhidos: `usuario` (ou um id
interno), `sku`, `acao`, `resultado`, `motivo` (uma categoria fechada como
`credencial invalida`), `request_id`. Se precisar correlacionar sem expor PII,
use um identificador interno ou um hash com chave; pseudonimização não é
desculpa para logar dado pessoal sem necessidade.

## `#[instrument]` com `skip`

`#[tracing::instrument]` cria um span com os argumentos da função. `skip(...)`
remove campos do span; `skip_all` remove todos e deixa você declarar
`fields(...)` manualmente. Em funções assíncronas o atributo continua valendo,
mas nunca inclua o pool, o cliente HTTP ou o segredo inteiro no span.

```rust showLineNumbers
use sqlx::PgPool;

#[tracing::instrument(skip(pool, senha, token), fields(usuario = %usuario, sku = %sku))]
async fn criar_produto(
    pool: &PgPool,
    usuario: &str,
    senha: &str,
    token: &str,
    sku: &str,
) -> Result<(), anyhow::Error> {
    // campos seguros: usuario e sku; senha, token e pool ficam fora do span
    tracing::info!(acao = "produto.criado", "produto gravado");
    Ok(())
}
```

`SecretBox` redige `Debug`, mas chamar `expose_secret()` dentro de um
`tracing::debug!` imprime o valor. A proteção é de tipo, não de intenção: o
ponto de exposição continua sendo responsabilidade de quem chama.

<InteractiveCodeSnippet
    src="code/mod17/logs-redacao.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
debug redigido: true
WARN autenticar{usuario="maria"}: login recusado motivo="credencial invalida"
 INFO autenticar{usuario="maria"}: login autorizado
 INFO auditoria ator="maria" acao="produto.criado" recurso="SKU-100" resultado="sucesso"
log contem senha: false
log contem token: false
```

O exemplo captura o destino do `tracing_subscriber` em um `MakeWriter` que
grava em memória. Esse padrão vira teste de regressão: rode o fluxo com uma
senha e um token sentinela (`senha-da-maria`, `tok-abc-123`), capture a saída e
afirme que nenhum dos dois aparece. O `MakeWriter` também é útil para testar
formatação JSON sem depender de arquivo.

## Log operacional versus auditoria

| Aspecto | Log operacional | Trilha de auditoria |
| --- | --- | --- |
| Pergunta | o que o processo fez e onde falhou? | quem fez o quê, quando e com qual resultado? |
| Destino | stdout, coletor de logs | tabela dedicada ou sistema de auditoria |
| Retenção | curta a média, por custo e volume | definida por política e obrigação legal |
| Acesso | equipe de operação | restrito, com leitura monitorada |
| Conteúdo | request id, rota, status, duração, erro categorizado | ator, ação, recurso, resultado, timestamp |

As duas coisas se complementam, mas não são a mesma. A auditoria precisa
sobreviver a rotação de log e não pode ser editável pela aplicação comum; no
laboratório, `lab_seg.auditoria` recebe `ator`, `acao`, `recurso`, `resultado`
e `criado_em` em uma tabela separada. O log registra o evento com nível e
contexto, e a auditoria registra o fato de negócio. Nenhum dos dois guarda
senha ou token.

Em erro interno, registre o detalhe no log do servidor com o `request_id` e
devolva ao cliente uma mensagem genérica (`erro interno`) e o mesmo id para
suporte. Stack trace, SQL e mensagem do banco ficam fora da resposta HTTP.

```mermaid
flowchart LR
    R["Requisicao HTTP"] --> M["Middleware: request_id"]
    M --> H["Handler"]
    H -->|"campos seguros"| L["Log estruturado"]
    H -->|"ator, acao, recurso, resultado"| A[("Auditoria no Postgres")]
    H -->|"senha e token"| X["Nunca exportados"]
    L --> O["Coletor com retencao e acesso restrito"]
    A --> Q["Consulta de auditoria"]
```

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| senha aparece no span | `#[instrument]` sem `skip` | `skip(senha, token)` ou `skip_all` com `fields(...)` |
| token JWT inteiro no log | log de headers ou de request cru | logue só método, rota, status e request id |
| PII em log de erro do banco | mensagem do driver inclui valor do bind | categorize o erro e logue só código/constraint |
| senha redigida em `Debug`, mas vazou em log | alguém chamou `expose_secret()` no `tracing::debug!` | trate `expose_secret` como ponto de uso e teste com sentinela |
| auditoria some após rotação de log | auditoria gravada só em stdout | persista em tabela/sistema separado com retenção definida |
| não é possível provar a redação | teste não verifica o conteúdo do log | capture com `MakeWriter` e assert de ausência de sentinela |

## Resumo

- Logue campos escolhidos, não objetos inteiros; `skip`/`skip_all` tira
  argumentos sensíveis do span.
- `SecretBox` redige `Debug`, mas `expose_secret()` expõe de propósito: nunca o
  chame em log.
- Log operacional e auditoria têm destinos, retenção e conteúdo diferentes;
  ambos precisam ficar livres de senha, token e PII.
- Erro interno é detalhado no servidor e genérico no cliente; teste a redação
  com captura em memória e valores sentinela.

<LessonComplete
    moduleId="rust-middle-module-7"
    lessonId="5-logs-sem-segredos"
/>

Agora reúna tudo em um Postgres real: [Laboratório](./6-laboratorio.md).
