---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 07

Você começou com uma API que confiava no corpo da requisição, guardava a URL
do banco em uma struct comum e respondia sem se preocupar com quem estava
chamando. Terminou com validação na fronteira, role sem DDL, segredos em
`SecretBox`, CORS por allowlist, headers de segurança, login com Argon2id e JWT,
autorização por papel, política de dependências no CI e logs que não vazam
senha, token nem PII.

## O que você aprendeu

- Validação de entrada fica na fronteira: DTO para formato, regras para
  domínio, erros agregados em `422`. `Json` do `axum` aceita até 2 MiB por
  padrão e pode ser limitado com `DefaultBodyLimit`.
- Valores vão em binds (`$1`); identificadores e direção de ordenação saem de
  um enum com allowlist, nunca de texto livre concatenado na query.
- Menor privilégio no Postgres: role migrador cuida de DDL, role da aplicação
  só recebe `CONNECT`, `USAGE` e DML nas tabelas necessárias.
- `secrecy::SecretBox` redige `Debug`, zera a memória no drop e só entrega o
  valor via `expose_secret()`, chamado no ponto de uso.
- CORS é política de navegador, não autenticação; use allowlist de origem,
  método e header e configure HSTS no terminador TLS, não em HTTP local.
- Headers de segurança (`nosniff`, `DENY`, `no-referrer`, `no-store`, CSP)
  entram com `SetResponseHeaderLayer`; `SetSensitiveHeadersLayer` marca
  `Authorization` e `Cookie` como sensíveis.
- Senhas usam Argon2id com salt aleatório e string PHC. Login falha com
  `credenciais invalidas` para usuário inexistente e senha errada, verificando
  um hash falso no primeiro caso.
- JWT HS256 exige segredo forte, algoritmo fixo e validação de `exp`, `iss`,
  `aud` e `sub`. O payload é assinado, não cifrado. Token ausente, adulterado
  ou expirado é `401`; autenticado sem permissão é `403`.
- `cargo audit` consulta advisories do RustSec; `cargo deny check` aplica uma
  política única com advisories, bans, licenças e fontes. O check roda no CI
  com `Cargo.lock` versionado.
- Logs usam campos explícitos e `skip`/`skip_all`; auditoria é trilha separada
  com ator, ação, recurso, resultado e timestamp. Teste de redação captura a
  saída com `MakeWriter` e afirma que a senha e o token sentinela não aparecem.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que ordenar por um parâmetro externo exige allowlist em vez de bind?</summary>

Porque binds substituem apenas **valores** em `$1`, `$2`; eles não podem
substituir nome de coluna, tabela ou direção de ordenação. Para `ORDER BY`, o
texto externo precisa ser convertido em um enum fechado, e o código devolve um
fragmento literal fixo. O valor do limite e do offset continua em bind.

</details>

<details>
<summary>2. O que a `role` da aplicação deve poder fazer no Postgres?</summary>

Conectar ao banco, usar o schema e executar somente os comandos de dados que
a aplicação precisa (normalmente `SELECT`, `INSERT`, `UPDATE`, `DELETE` nas
tabelas relevantes). Ela não deve ser dona do schema nem ter `CREATE`, `ALTER`
ou `DROP`. Migrações rodam com outro role, separado do runtime.

</details>

<details>
<summary>3. `SecretBox` esconde o segredo de todo vazamento?</summary>

Não. Ele protege principalmente `Debug` e zera a memória no drop; o valor
continua acessível via `expose_secret()`. Se alguém logar o retorno desse
método, o segredo aparece. A proteção combinada é `SecretBox` mais disciplina
de não logar e ambiente fora do repositório.

</details>

<details>
<summary>4. Por que bloquear uma origem no CORS não protege uma rota?</summary>

Porque CORS é aplicado pelo **navegador** ao decidir se a página pode ler a
resposta ou enviar certos tipos de requisição. O servidor ainda pode receber e
executar a requisição de um cliente fora do navegador (curl, script). A rota
precisa de autenticação e autorização próprias.

</details>

<details>
<summary>5. Qual a diferença entre devolver 401 e 403?</summary>

`401 Unauthorized` significa credencial ausente, inválida ou expirada: o
cliente não está autenticado. `403 Forbidden` significa que a identidade foi
verificada, mas não tem permissão para aquela ação. Misturar os dois confunde
clientes e esconde a diferença entre token inválido e falta de papel.

</details>

<details>
<summary>6. Por que o JWT não deve conter dados pessoais?</summary>

Porque o JWT é assinado, não criptografado. Qualquer parte com o token
consegue decodificar o payload em base64url e ler as claims. O token deve
carregar apenas identificador e metadados necessários (como `sub`, `papel`,
`iss`, `aud`, `exp`), com expiração curta.

</details>

<details>
<summary>7. O que `cargo deny` verifica além de vulnerabilidades?</summary>

Os quatro checks são `advisories` (vulnerabilidades e crates sem manutenção ou
inseguros), `bans` (crates proibidos, versões curingas e múltiplas versões),
`licenses` (licenças dentro da allowlist) e `sources` (somente registros e
origens Git permitidos). `cargo audit` é focado em advisories do RustSec.

</details>

<details>
<summary>8. Como garantir que um log não vaze a senha em uma regressão futura?</summary>

Não confie só em revisão. Capture a saída do `tracing_subscriber` com um
`MakeWriter` em memória, execute o fluxo com valores sentinela (uma senha e um
token fictícios) e faça o teste falhar se o texto capturado contiver esses
valores. A captura também permite validar campos esperados e formato JSON.

</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e rodei os snippets;
- [ ] valido DTO na fronteira e acumulo erros antes de tocar no repositório;
- [ ] uso binds em valores e allowlist para qualquer identificador ou ordenação;
- [ ] limito o tamanho do corpo e uso role de banco sem DDL;
- [ ] mantenho segredos fora do repositório e redigidos em `Debug`;
- [ ] configuro CORS restritivo e headers de segurança;
- [ ] armazeno senhas com Argon2id e valido JWT com `exp`, `iss`, `aud` e
      algoritmo fixo;
- [ ] devolvo `401` e `403` de forma consistente;
- [ ] configuro `deny.toml` e rodo `cargo deny check` no CI;
- [ ] não log para senha, token, cookie ou PII e separo auditoria de log;
- [ ] completo o laboratório (opcional) com as saídas esperadas.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `formato argon2id: false` | confirme que está usando `Argon2::default()` e guardando a string PHC completa |
| `Could not automatically determine the process-level CryptoProvider` | habilite `rust_crypto` ou `aws_lc_rs` no `jsonwebtoken` 12 |
| `401` no preflight `OPTIONS` | `CorsLayer` ficou dentro de uma camada de autenticação ou método/header fora da allowlist |
| origem bloqueada recebe `200` | CORS não bloqueia no servidor; verifique a ausência do header `Access-Control-Allow-Origin` e proteja a rota |
| `422` ao criar produto | JSON não bate com o DTO (`precoCentavos`, campos obrigatórios) |
| `42501` em operação de DML | role da aplicação sem `GRANT` na tabela; DDL bloqueado é o comportamento esperado |
| `licenses FAILED` no `cargo deny` | licença nova fora da allowlist ou pacote raiz sem campo `license` |
| senha aparece no log | `#[instrument]` sem `skip` ou `expose_secret()` dentro de um evento |

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-middle-module-7"
    moduleName="Módulo 07: Segurança"
/>

## O que vem depois

O [projeto final opcional](../projeto-final.md) da trilha intermediária está
disponível e integra segurança, mensageria, persistência e performance em um
serviço de biblioteca em Postgres. Ele não bloqueia o certificado. Consulte
também a [ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).

Até a próxima!
