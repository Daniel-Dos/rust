---
sidebar_position: 2
sidebar_label: 2. Redis na prática
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Redis na prática

## Objetivo

- subir um Redis local e conectar a partir do Rust com o crate `redis`;
- usar `ConnectionManager` para reaproveitar conexão em código assíncrono;
- executar comandos de string, contador, hash e lock com `SET NX PX`;
- agrupar comandos em pipeline e usar Lua para operações atômicas;
- definir convenção de chaves versionadas e limpar apenas o que você criou.

<LessonFigure
    name="cargo"
    alt="Ferris ao lado de um baú organizado em compartimentos, representando as diferentes estruturas de dados do Redis."
    caption="Redis é um servidor de estruturas de dados em memória, não só um cache de strings."
    size="small"
    align="right"
/>

O Redis guarda dados em memória e oferece estruturas prontas: strings, hashes,
listas, conjuntos, sorted sets, streams e chaves com expiração. Para o
`catalogo-api`, a parte que importa agora é strings com TTL, hashes para
objetos pequenos, contadores atômicos e scripts Lua. Ele não substitui o
Postgres: é uma dependência de leitura rápida, que pode ser apagada e
reconstruída a partir do banco.

## Subindo o Redis local

Use a imagem oficial `redis:8-alpine` em um container descartável:

```bash showLineNumbers
docker run --name catalogo-redis -d -p 6379:6379 redis:8-alpine
docker exec catalogo-redis redis-cli ping
```

O comando `ping` devolve `PONG`. Para entrar no CLI e inspecionar chaves
durante o desenvolvimento:

```bash showLineNumbers
docker exec -it catalogo-redis redis-cli
```

Dentro do `redis-cli`, `SCAN 0 MATCH lab9:* COUNT 100` percorre as chaves sem
bloquear o servidor. Evite `KEYS *` em produção: ele varre todas as chaves de
uma vez e bloqueia o Redis enquanto isso. Em produção, o Redis também tem
senha e TLS, configurados pela URL `rediss://usuario:senha@host:6379/`.

## Conectando com o crate `redis`

O crate `redis` 1.8 tem suporte assíncrono via Tokio com as features
`tokio-comp` e `connection-manager`. O `Client` é barato e pode ser reutilizado;
o `ConnectionManager` é clonável, multiplexa comandos em uma conexão e
reconecta com backoff quando a rede oscila:

```toml showLineNumbers
[dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread", "time"] }
redis = { version = "1.8", features = [
    "tokio-comp", "connection-manager",
] }
```

```rust showLineNumbers
use redis::AsyncCommands;

#[tokio::main]
async fn main() -> redis::RedisResult<()> {
    let client = redis::Client::open("redis://127.0.0.1:6379/")?;
    let mut con = client.get_connection_manager().await?;
    let pong: String = redis::cmd("PING").query_async(&mut con).await?;
    println!("{pong}");
    Ok(())
}
```

O trait `AsyncCommands` traz métodos como `get`, `set_ex`, `del`, `incr`,
`hset` e `hgetall`. Para comandos com opções (`SET ... NX PX`) ou para o que
não tem método, use `redis::cmd` diretamente. Erros de Redis chegam como
`redis::RedisError`; em uma API, você decide se aquele erro vira miss, `503`
ou fallback.

O `ConnectionManager` já tem retry e timeout configuráveis. A aula 4 mostra
como encurtar `connection_timeout` e `response_timeout` para que a degradação
seja rápida em vez de segurar a requisição.

## Comandos do dia a dia

O exemplo abaixo exercita os comandos mais importantes do módulo. Execute com
o Redis de pé; a saída é determinística:

<InteractiveCodeSnippet
    src="code/mod29/redis-comandos.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
ping: PONG
produto no redis: {"sku":"SKU-001","nome":"Teclado","preco_centavos":12990}
lock adquirido: primeiro=true segundo=false
contador: 2 (expira em 60s)
hash: atual=42 reservado=5
lock removido: 1
```

Pontos que costumam tropeçar:

- **`SET` com `EX`** grava e define o TTL na mesma ida e volta. Evite `SET`
  seguido de `EXPIRE`: se o processo morrer entre os dois, a chave fica sem
  expiração.
- **`SET NX PX`** só grava se a chave não existir e expira em milissegundos.
  O retorno `true` significa que o lock foi adquirido; `false` significa que
  outra instância já está com ele. Guarde um identificador de dono no valor
  para liberar só o que é seu.
- **`INCR`** é atômico e devolve o valor depois do incremento. Um contador com
  `EXPIRE` serve para rate limit simples, mas `EXPIRE` sozinho não reinicia a
  janela; para janela fixa, chame `EXPIRE` só na primeira incrementação.
- **`HSET`/`HGETALL`** guardam campos de um objeto pequeno. Para um produto
  inteiro que será lido sempre junto, JSON em uma string costuma ser mais
  simples e evita duas representações do mesmo dado.
- **`DEL`** devolve quantas chaves foram removidas. Use o retorno para saber se
  a invalidação realmente encontrou algo.

## Pipeline e Lua

Um pipeline envia vários comandos em uma ida e volta. Sem `.atomic()`, ele não
é uma transação: os comandos podem intercalar com outros clientes. Com
`.atomic()`, o crate envolve o bloco em `MULTI/EXEC`, o que garante atomicidade,
mas não rollback em caso de erro de comando. Para operações que leem e depois
escrevem dependendo do valor lido, o mais limpo é Lua.

### O que é Lua?

Lua é uma linguagem de script pequena e leve, criada no Brasil, usada como
linguagem embutida em jogos, servidores web e no próprio Redis. Ela não tem
relação com Rust: é uma linguagem separada, interpretada em tempo de execução,
sem compilar para um binário próprio.

O Redis embute um interpretador Lua e expõe dois comandos para executá-lo:
`EVAL` (envia o texto do script e os argumentos) e `EVALSHA` (envia o hash
SHA-1 de um script já carregado). Quando você chama um script, o Redis executa
o código inteiro como uma única operação atômica, do começo ao fim, sem
nenhum outro cliente intercalar comandos. O script não fala com a rede nem lê
arquivos: só usa o que o Redis oferece, principalmente `redis.call(...)`, as
chaves recebidas em `KEYS` e os valores recebidos em `ARGV`.

Pense em Lua no Redis como um pequeno procedimento que roda dentro do servidor
para juntar um `GET` e um `SET` (ou `INCR`) sem a janela de corrida entre eles.

```lua showLineNumbers
local atual = tonumber(redis.call('GET', KEYS[1]) or '0')
if atual >= tonumber(ARGV[1]) then
    return 0
end
redis.call('INCR', KEYS[1])
return 1
```

Esse é o script do exemplo abaixo: ele lê o contador da chave `KEYS[1]`, compara
com o limite `ARGV[1]` e só incrementa se ainda houver espaço, devolvendo `1`
ou `0`. Do lado do Rust você não reescreve o interpretador nem compila Lua:
apenas envia o texto e os argumentos. O `redis::Script` cuida de carregar o
script e chamar `EVALSHA` nas execuções seguintes.

Use Lua para operações curtas de read-modify-write que precisam ser atômicas,
como liberar um lock só se o dono bater, contar tentativas com limite ou
incrementar um contador condicionado a um estado. Lógica de negócio grande
continua em Rust: um script longo bloqueia o event loop do Redis enquanto roda,
assim como um `KEYS *`.

<InteractiveCodeSnippet
    src="code/mod29/redis-pipeline-lua.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
pipeline: a={"sku":"SKU-001","nome":"Teclado","preco_centavos":12990} b=nil c=nil
lua: permitidas=2 contador=2
limite respeitado: true
```

Sempre passe as chaves em `KEYS` e os valores em `ARGV`, como o exemplo faz:
assim o tráfego fica explícito e o script funciona também em cluster, onde o
Redis precisa saber de antemão quais chaves serão tocadas. Mantenha os scripts
curtos e sem loops longos, porque eles bloqueiam o event loop do Redis
enquanto rodam.

## Convenção de chaves

Chave padronizada evita colisão e facilita limpar o que é seu:

```text
catalogo:v1:produto:SKU-010
catalogo:v1:estoque:SKU-010
teste:12345:produto:SKU-900
```

- **namespace** no começo (`catalogo`, `teste`) separa ambiente e aplicação;
- **versão** (`v1`) permite mudar o formato sem ler o JSON antigo: suba para
  `v2` em vez de tentar adivinhar;
- **tipo e identificador** deixam claro o que existe ali;
- **TTL** em todas as chaves de cache, exceto quando há motivo documentado.

Na dúvida, não use `FLUSHDB` nem `FLUSHALL` para limpar testes. Apague apenas
as chaves do prefixo que o teste criou, como a aula 5 demonstra.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `GET` devolve `nil` mesmo após `SET` | chave diferente, TTL expirado ou outro banco | confira o nome exato e o índice do banco |
| lock sempre negado | chave antiga sem TTL ficou presa | use `PX` e um valor de dono; libere com script compare-and-delete |
| `SET` seguido de `EXPIRE` deixa chave eterna | processo morreu entre os comandos | use `SET ... EX` ou `SET ... PX` |
| pipeline não é atômico | faltou `.atomic()` e havia outro cliente | use `.atomic()` para `MULTI/EXEC` ou Lua para read-modify-write |
| script Lua falha em cluster | usou chave montada dentro do script | passe todas as chaves em `KEYS` |
| Redis lento de repente | `KEYS *` ou script gigante | use `SCAN` e mantenha scripts curtos |
| `ConnectionManager` não reconecta | URL errada ou feature ausente | confira `tokio-comp` e `connection-manager` |

## Resumo

- Redis é um servidor de estruturas em memória; o banco continua sendo a
  verdade.
- `ConnectionManager` multiplexa e reconecta; `AsyncCommands` cobre os
  comandos simples e `redis::cmd` cobre opções.
- `SET ... EX` define valor e TTL juntos; `SET NX PX` implementa lock com
  expiração; `DEL` informa se a chave existia.
- Pipeline reduz idas e voltas; Lua garante read-modify-write atômico com
  chaves em `KEYS` e valores em `ARGV`.
- Chaves têm namespace, versão, tipo, identificador e TTL.

Com os comandos na mão, falta decidir o que o `catalogo-api` guarda e como a
escrita invalida:
[Cache distribuído no catálogo](./3-cache-distribuido.md).

<LessonComplete
    moduleId="rust-middle-module-9"
    lessonId="2-redis-comandos"
/>
