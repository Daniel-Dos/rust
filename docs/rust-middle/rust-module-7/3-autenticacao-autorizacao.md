---
sidebar_position: 3
sidebar_label: 3. Autenticação e autorização
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Autenticação e autorização

## Objetivo

- diferenciar autenticação (`401`) de autorização (`403`);
- entender o que o Argon2id faz com a senha e como guardá-la com segurança;
- entender como um JWT é montado, assinado, enviado e validado;
- extrair a identidade em um `FromRequestParts` do `axum`;
- autorizar por papel no handler ou em um extractor especializado.

<LessonFigure
    name="seguranca"
    alt="Ferris conferindo uma credencial e uma lista de permissões antes de liberar a porta de um serviço."
    caption="Primeiro prove quem é (autenticação); depois verifique o que pode fazer (autorização)."
    size="small"
    align="right"
/>

Autenticação responde "quem é você"; autorização responde "o que você pode
fazer". Os códigos HTTP seguem essa divisão: credencial ausente, token inválido
ou expirado é `401 Unauthorized`; identidade válida sem permissão para a ação é
`403 Forbidden`. Não use `403` para token expirado nem `401` para usuário
autenticado sem papel de admin, porque clientes e métricas tratam os dois casos
de forma diferente.

O módulo usa duas ferramentas com papéis bem diferentes:

| | Argon2id | JWT |
| --- | --- | --- |
| Para que serve | guardar a senha no banco sem conseguir recuperá-la | provar em cada requisição quem é o usuário |
| É reversível? | não, é uma função de mão única | o payload é legível; a assinatura impede alteração |
| Precisa de segredo? | não; o salt não é segredo | sim, a chave HMAC que assina o token |
| Onde fica | coluna `senha_hash` no banco | cliente envia em `Authorization: Bearer` |
| Duração | até a senha ser trocada | curta, definida em `exp` |

## Senhas com Argon2id: o que ele faz

Senha nunca é guardada em texto puro nem com hash rápido (MD5, SHA-256
sozinho). No cadastro, o servidor passa a senha por uma **função de derivação
de chave** (password hash) e guarda apenas o resultado. A senha original não
vai para o banco e não pode ser recuperada a partir do hash: não existe
"descriptografar". No login, o servidor pega a senha digitada, refaz o mesmo
cálculo e compara os resultados.

O **Argon2id** é uma função de derivação feita para ser lenta e **memory-hard**,
ou seja, gastar bastante memória e CPU de propósito. Isso encarece cada
tentativa de adivinhar a senha e atrapalha ataques em paralelo usando GPU ou
hardware dedicado. O custo precisa caber no orçamento do servidor (algumas
dezenas de milissegundos por login), então os parâmetros são ajustados ao
hardware.

O cálculo usa três ingredientes:

1. a **senha** digitada;
2. um **salt** aleatório, diferente a cada senha cadastrada;
3. os **parâmetros de custo**: memória (`m`), iterações (`t`) e paralelismo
   (`p`).

O salt não é secreto: ele fica guardado junto com o hash. Sua função é fazer
com que duas pessoas com a mesma senha produzam hashes diferentes, o que
inutiliza tabelas prontas (rainbow tables) e obriga o atacante a atacar cada
senha separadamente.

A crate `argon2` 0.6 faz tudo isso em `hash_password` e devolve uma única
string chamada **PHC**:

```text
$argon2id$v=19$m=19456,t=2,p=1$<salt>$<hash>
```

| Parte | Nesta versão | O que significa |
| --- | --- | --- |
| `argon2id` | algoritmo | variante híbrida do Argon2, recomendada para senhas |
| `v=19` | versão | versão do algoritmo usada no hash |
| `m=19456,t=2,p=1` | parâmetros | 19456 KiB (cerca de 19 MiB), 2 iterações, 1 thread |
| `<salt>` | aleatório | salt delimitado em base64, gerado a cada `hash_password` |
| `<hash>` | derivado | resultado do Argon2id, também delimitado em base64 |

Você não precisa montar nem guardar essas partes separadamente. Guarde a
string PHC inteira no banco. Na verificação, `PasswordHash::new` lê algoritmo,
parâmetros, salt e hash; `verify_password` refaz a derivação com exatamente
aquele salt e aqueles parâmetros e compara com o hash guardado.

<InteractiveCodeSnippet
    src="code/mod17/auth-senha.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
formato argon2id: true
salt aleatorio por hash: true
senha correta aceita: true
senha errada rejeitada: true
hash corrompido rejeitado: true
```

Ligando o código aos passos:

- `hash(senha)` é o **cadastro**: `Argon2::default()` escolhe Argon2id,
  `hash_password` gera um salt aleatório e devolve a string PHC completa.
- `hash(senha)` chamado duas vezes gera strings diferentes, porque o salt é
  novo a cada chamada; as duas continuam válidas para a mesma senha.
- `verificar(senha, &hash_armazenado)` é o **login**: faz o parse da string
  PHC, recalcula a derivação e devolve `true` ou `false`. Senha errada e hash
  corrompido resultam em `false`.
- Nunca monte o salt manualmente nem guarde a senha original em lugar nenhum.

No login, quando o usuário não existe, verifique a senha contra um hash falso
gerado na subida. Isso reduz a diferença de tempo entre "usuário inexistente" e
"senha errada" e evita enumeração de contas. A mensagem de erro deve ser a
mesma nos dois casos: `credenciais invalidas`.

## JWT bearer: como o token é gerado e validado

Antes de entrar no código, separe três coisas que costumam aparecer juntas:

| Termo | O que é |
| --- | --- |
| `access_token` | o papel da credencial: token que o cliente apresenta para acessar uma API protegida |
| JWT | um formato de token: `header.payload.assinatura` |
| `Bearer` | o esquema usado no header `Authorization: Bearer <token>` |

Neste módulo, o `access_token` emitido no login **é um JWT** assinado com
HS256. O nome do campo no JSON de resposta é convenção: o laboratório devolve
`{"token":"...","tipo":"Bearer","expira_em_segundos":3600}`; muitas APIs
usam `{"access_token":"...","token_type":"Bearer","expires_in":3600}`. É o
mesmo desenho. Vale notar que um access token não precisa ser JWT: ele pode
ser uma string opaca consultada em um servidor de sessão. Escolhemos JWT porque
a validação é feita localmente pela API, com a assinatura e as claims, sem
consulta de sessão a cada requisição.

Depois que a senha foi verificada, o servidor precisa de um jeito de saber, nas
próximas requisições, quem está chamando a API. O **JWT** (JSON Web Token) é
uma credencial assinada que o cliente guarda e envia em cada chamada no header
`Authorization: Bearer <token>`. O servidor não precisa guardar sessão em
memória nem consultar uma tabela a cada requisição: ele confere a assinatura e
as claims do próprio token.

Um JWT tem três partes separadas por ponto:

```text
<header em base64url>.<payload em base64url>.<assinatura em base64url>
```

O **header** diz qual algoritmo assinou o token:

```json showLineNumbers
{
  "alg": "HS256",
  "typ": "JWT"
}
```

O **payload** é o JSON com as claims, ou seja, os dados que identificam o
usuário e a validade do token:

```json showLineNumbers
{
  "sub": "maria",
  "papel": "admin",
  "iss": "catalogo-api",
  "aud": "catalogo-web",
  "exp": 1893456000
}
```

- `sub` (subject) é o identificador do usuário;
- `papel` é a claim de autorização usada pelos handlers;
- `iss` (issuer) e `aud` (audience) dizem quem emitiu e para qual sistema o
  token vale;
- `exp` é o timestamp Unix (em segundos) em que o token expira. O valor acima é
  só um exemplo de data futura; no código real use
  `get_current_timestamp() as usize + 3600`.

A **assinatura** é o resultado de aplicar HMAC-SHA256 na string
`<header>.<payload>` usando uma chave secreta. É ela que impede alguém de
trocar `papel` para `admin` ou mudar `exp`: sem a chave, a nova assinatura não
bate, e o servidor rejeita o token. Importante: base64url é só codificação, não
criptografia. Qualquer pessoa consegue **ler** header e payload de um JWT; por
isso ele nunca deve conter senha, CPF, e-mail ou outro dado pessoal.

### Como o token é gerado no código

A crate `jsonwebtoken` 12 faz a montagem e a assinatura em uma chamada só.
O fluxo é:

1. `Claims` (com `Serialize` e `Deserialize`) vira o payload JSON.
2. `Header::new(Algorithm::HS256)` fixa o header e o algoritmo.
3. `EncodingKey::from_secret(segredo)` prepara a chave simétrica de assinatura.
4. `encode(&header, &claims, &chave)` serializa as claims, codifica header e
   payload em base64url, assina `header.payload` com HMAC-SHA256 e devolve a
   string `header.payload.assinatura`.
5. A API devolve esse token no corpo do login, por exemplo
   `{"token":"...","tipo":"Bearer"}`.

O segredo HS256 é **simétrico**: a mesma chave assina e valida. O servidor
guarda o segredo; o cliente nunca o recebe, só o token assinado. Em produção,
o segredo vem do ambiente ou de um gerenciador de segredos, fica em
`SecretBox` (aula 2) e tem pelo menos 32 bytes aleatórios. Em um sistema com
muitos serviços, dá para usar algoritmo assimétrico (RS256 ou ES256), em que
uma chave privada assina e uma pública valida; a ideia de header, payload e
assinatura continua a mesma.

No snippet a seguir, `emitir_token` é chamado direto nos testes para isolar o
mecanismo. No [laboratório](./6-laboratorio.md), a rota `POST /login` faz
exatamente o mesmo depois de verificar a senha com Argon2id: busca
`senha_hash` e `papel` no banco, chama `verify_password`, monta `Claims` e
chama `encode`.

### Como o servidor valida o token

O extractor `Autenticado` roda antes do handler em toda rota protegida:

1. Lê o header `Authorization`. Se não existir ou não começar com `Bearer `,
   rejeita com `401 token ausente`.
2. Monta `Validation::new(Algorithm::HS256)` e configura emissor, audiência e
   claims obrigatórias. O algoritmo vem da configuração do servidor, nunca do
   header enviado pelo cliente.
3. Chama `decode::<Claims>(token, &DecodingKey::from_secret(segredo), &validacao)`.
   A biblioteca separa as três partes, decodifica header e payload, recalcula
   HMAC-SHA256 com o segredo e compara com a assinatura recebida. Depois
   desserializa `Claims` e confere `exp`, `iss`, `aud` e as claims exigidas.
4. Qualquer falha (assinatura, expiração, emissor, audiência, formato) vira o
   mesmo `401 token invalido`, sem detalhar o motivo para o cliente.
5. Se deu certo, o extractor entrega `Autenticado { usuario: sub, papel }`.
   O handler decide a autorização: `criar_produto` exige `Papel::Admin` e
   devolve `403 permissao insuficiente` para usuário comum.

Fixar o algoritmo e exigir `exp`, `iss`, `aud` e `sub` fecha ataques comuns,
como `alg: none` (tentar convencer o servidor a não verificar assinatura) e
token de outro sistema. Tokens devem ter vida curta (por exemplo, 15 a 60
minutos). Revogação em JWT stateless não é imediata: use expiração curta,
rotação de segredo ou uma denylist por `jti` se precisar cortar acesso antes
do `exp`.

```toml showLineNumbers
[dependencies]
argon2 = "0.6"
jsonwebtoken = { version = "12", features = ["rust_crypto"] }
secrecy = "0.10"
axum = "0.8"
serde = { version = "1", features = ["derive"] }
```

<InteractiveCodeSnippet
    src="code/mod17/auth-extractor.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
sem token: 401 | token ausente
usuario comum em rota admin: 403 | permissao insuficiente
admin criou produto: 201 | {"criado_por":"maria","sku":"SKU-300"}
token adulterado: 401 | token invalido
token expirado: 401 | token invalido
admin listou: 200 | usuario=maria papel=admin
```

O que cada linha da saída comprova:

- **sem token:** o header ausente é barrado antes de qualquer lógica de
  negócio;
- **usuário comum em rota admin:** o token de `joao` é válido, então a
  identidade foi comprovada, mas o papel não basta: `403`;
- **admin criou produto:** token de `maria` com `papel = admin` passa pela
  autorização: `201`;
- **token adulterado:** mudar um caractere da assinatura quebra a conferência
  HMAC: `401`;
- **token expirado:** assinatura válida, mas `exp` no passado: `401`;
- **admin listou:** o extractor devolveu `usuario` e `papel` extraídos das
  claims validadas.

Em um serviço maior, extraia a checagem de papel para um extractor
`Admin(Autenticado)` ou para uma camada de política, para que novos handlers
não esqueçam a verificação. O importante é que a ausência de token e a falta
de permissão sejam caminhos distintos e testados.

```mermaid
sequenceDiagram
    participant C as Cliente
    participant A as axum
    participant DB as Postgres
    C->>A: POST /login (usuario, senha)
    A->>DB: SELECT senha_hash, papel
    A->>A: verify_password com Argon2id
    alt credenciais invalidas
        A-->>C: 401 credenciais invalidas
    else validas
        A->>A: monta Claims e Header HS256
        A->>A: assina header.payload com o segredo
        A-->>C: 200 token header.payload.assinatura
    end
    C->>A: POST /produtos (Authorization: Bearer token)
    A->>A: decode valida assinatura, iss, aud e exp
    alt token ausente, adulterado ou expirado
        A-->>C: 401 token invalido
    else autenticado sem papel admin
        A-->>C: 403 permissao insuficiente
    else admin
        A->>DB: INSERT produto + auditoria
        A-->>C: 201 Created
    end
```

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| panic `Could not automatically determine the process-level CryptoProvider` | `jsonwebtoken` 12 sem feature de criptografia | habilite `features = ["rust_crypto"]` ou `aws_lc_rs` |
| tentativa de "descriptografar" o hash da senha | Argon2id é função de mão única, não cifra reversível | para trocar senha, gere novo hash; para recuperar acesso, use fluxo de redefinição |
| senha em texto puro no banco | hash não aplicado ou feito com algoritmo rápido | use Argon2id com salt por senha |
| dois usuários com o mesmo hash | salt fixo ou reutilizado | deixe `hash_password` gerar o salt e guarde a string PHC |
| login diz "usuario nao existe" | mensagem diferente revela contas | responda sempre `credenciais invalidas` e verifique hash falso |
| token aceito após adulteração | validação desligada ou segredo errado | `decode` com chave correta e algoritmo fixo |
| token de outro sistema aceito | `iss`/`aud` não validados | `set_issuer`, `set_audience` e `set_required_spec_claims` |
| `403` em token expirado | status misturado | token inválido é `401`; autenticado sem permissão é `403` |
| claims com PII | payload JWT é legível por qualquer um | guarde apenas `sub` e metadados não sensíveis |

## Resumo

- Autenticação falha com `401`; autorização falha com `403`.
- Argon2id transforma a senha em hash com salt aleatório, parâmetros de custo
  e string PHC; o banco guarda só o hash, nunca a senha. O login refaz a
  derivação e compara, sem reverter nada.
- JWT é `header.payload.assinatura`. Header e payload são JSON em base64url
  (legíveis por qualquer um); a assinatura HMAC-SHA256 com segredo impede
  alteração.
- `encode` gera o token a partir de `Claims`, `Header` e `EncodingKey`;
  `decode` valida assinatura, `exp`, `iss`, `aud` e claims obrigatórias com
  `DecodingKey` e `Validation`.
- O extractor `FromRequestParts` centraliza a autenticação; o papel é conferido
  no handler ou em um extractor `Admin`.

<LessonComplete
    moduleId="rust-middle-module-7"
    lessonId="3-autenticacao-autorizacao"
/>

Falta revisar o que entra no build e transformar o hardening em rotina:
[Auditoria de dependências e hardening](./4-auditoria-hardening.md).
