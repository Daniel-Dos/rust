---
sidebar_position: 2
sidebar_label: 2. Segredos, headers e CORS
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Segredos, headers e CORS

## Objetivo

- manter segredos fora do repositório e redigidos em `Debug`;
- expor o valor real só no ponto de uso com `secrecy`;
- configurar CORS por allowlist de origem, método e header;
- responder com headers de segurança usando as camadas do `tower-http`;
- marcar `Authorization` e `Cookie` como sensíveis para reduzir vazamento em
  logs e caches.

<LessonFigure
    name="seguranca"
    alt="Ferris ajustando um cofre de segredos e placas de permissão ao redor de uma resposta HTTP."
    caption="CORS controla o navegador; headers e segredos protegem a resposta e a configuração."
    size="small"
    align="right"
/>

O Módulo 05 já mostrou configuração tipada com segredo mascarado em `Debug`.
Aqui o mesmo cuidado vira biblioteca: `secrecy` 0.10 encapsula o valor em
`SecretBox`, redige `Debug` e zera a memória no `Drop`. Depois entram as
camadas de resposta: headers de segurança, CORS restrito e marcação de headers
sensíveis.

## Segredos com `SecretBox`

Configuração não deve conter senha real; o valor chega por variável de
ambiente ou por um gerenciador de segredos do orquestrador. No código, o campo
é `SecretBox<String>`:

- `format!("{config:?}")` mostra o invólucro sem o conteúdo;
- `expose_secret()` devolve `&str` (ou `&String`) e deve ser chamado só na
  hora de abrir a conexão, assinar o token ou montar o cabeçalho;
- `SecretBox` implementa `ZeroizeOnDrop`, limpando o buffer ao ser descartado;
- não faça `to_string()` do segredo nem o coloque em span de `tracing`.

Para o segredo JWT HS256, use pelo menos 32 bytes aleatórios gerados fora do
repositório (`openssl rand -base64 48` ou o gerenciador de segredos). Em
produção, troque o segredo com um plano de rotação: tokens antigos deixam de
valer quando a chave muda.

## CORS é política do navegador

**CORS** (Cross-Origin Resource Sharing) autoriza um navegador a enviar ou ler
requisições para outra origem. Ele **não é autenticação**: uma requisição
simples ainda pode chegar ao servidor mesmo que o navegador bloqueie a leitura
da resposta. Por isso toda rota sensível precisa de autenticação e autorização
próprias.

- `allow_origin` aceita uma lista explícita. Evite `Any`; se precisar de
  credenciais, origem curinga com credenciais é inválida por especificação;
- `allow_methods` e `allow_headers` listam só o que a aplicação usa;
- `max_age` reduz preflights, mas não substitui a allowlist;
- o navegador manda um `OPTIONS` de **preflight** antes da requisição real
  quando método, header ou conteúdo exigem. O `CorsLayer` responde ao preflight
  com `Access-Control-Allow-Origin`, `Access-Control-Allow-Methods` e
  `Access-Control-Allow-Headers`.

## Headers de segurança

Para uma API JSON, cabe um conjunto enxuto, aplicado a todas as respostas:

| Header | Valor sugerido | Efeito |
| --- | --- | --- |
| `X-Content-Type-Options` | `nosniff` | impede o navegador de adivinhar o tipo do conteúdo |
| `X-Frame-Options` | `DENY` | bloqueia a API em iframe |
| `Referrer-Policy` | `no-referrer` | evita vazar URL em requisições futuras |
| `Cache-Control` | `no-store` | impede cache de respostas com dados |
| `Content-Security-Policy` | `default-src 'none'; frame-ancestors 'none'` | restringe carregamento de recursos na API |

Em produção, HSTS (`Strict-Transport-Security`) é configurado no terminador
TLS ou proxy, porque só faz sentido sobre HTTPS e nunca deve ser testado em
`localhost` com HTTP. O `tower-http` oferece `SetResponseHeaderLayer` para
sobrescrever headers e `SetSensitiveHeadersLayer` para marcar `Authorization` e
`Cookie` como sensíveis em requisição e resposta. Se você usar `TraceLayer`,
aplique `SetSensitiveRequestHeadersLayer` antes dele e
`SetSensitiveResponseHeadersLayer` depois, para que o valor marcado não apareça
em `Debug` no meio do caminho.

<InteractiveCodeSnippet
    src="code/mod17/segredos-cors.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
debug oculta segredo: true
segredos expostos sob demanda: db=true jwt=true
origem permitida: 200 | allow-origin=https://app.exemplo.com
headers: nosniff | DENY | no-referrer | no-store
origem bloqueada: true
preflight: 200 | metodos=GET,POST
corpo: {"status":"ok"}
```

O exemplo usa `tower::ServiceExt::oneshot` para chamar o router sem abrir
porta, o que permite testar CORS e headers de forma determinística. A origem
maliciosa não recebe `Access-Control-Allow-Origin`; o preflight da origem
permitida devolve os métodos aceitos. A saída imprime quatro dos cinco headers
de segurança; o `Content-Security-Policy` também está configurado no router.

```mermaid
sequenceDiagram
    participant B as Navegador
    participant A as axum + CorsLayer
    B->>A: OPTIONS /produtos (Origin permitida)
    A-->>B: 200 Allow-Origin, Allow-Methods, Allow-Headers
    B->>A: POST /produtos (Origin permitida)
    A-->>B: 200 Allow-Origin + headers de seguranca
    B->>A: GET /produtos (Origin desconhecida)
    A-->>B: sem Allow-Origin (navegador bloqueia a leitura)
```

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| senha aparece no log de inicialização | `Debug` derivado em struct com `String` | use `SecretBox` ou newtype com `Debug` redigido |
| `SecretBox` não compila em função que espera `&str` | falta expor o valor | chame `expose_secret()` só no ponto de uso |
| CORS libera qualquer origem | `allow_origin(Any)` ou reflexão da origem | allowlist explícita de origens |
| preflight falha com `403` | método/header fora de `allow_methods`/`allow_headers` | inclua `content-type` e `authorization` se usados |
| origem bloqueada ainda grava no banco | CORS não é autenticação | proteja a rota com token e valide permissão |
| header de segurança some em erro | camada interna ao `CorsLayer` ou ausente no branch de erro | aplique camadas no router que cobre todos os handlers |
| `Authorization` aparece em log de debug | valor não marcado como sensível | use `SetSensitiveHeadersLayer` com a ordem correta e não logue headers |

## Resumo

- Segredo real vem do ambiente ou do gerenciador de segredos; `SecretBox`
  redige `Debug`, zera no drop e só expõe sob demanda.
- CORS é allowlist para o navegador, não controle de acesso ao servidor.
- Headers de segurança entram com `SetResponseHeaderLayer`; HSTS fica no
  terminador TLS.
- `SetSensitiveHeadersLayer` marca `Authorization` e `Cookie` como sensíveis;
  com `TraceLayer`, respeite a ordem das camadas.

<LessonComplete
    moduleId="rust-middle-module-7"
    lessonId="2-segredos-headers-cors"
/>

A origem certa ainda pode ser um usuário sem permissão. Agora entram
autenticação e autorização: [Autenticação e
autorização](./3-autenticacao-autorizacao.md).
