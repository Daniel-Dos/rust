---
sidebar_position: 3
sidebar_label: 3. Cache distribuído no catálogo
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Cache distribuído no catálogo

## Objetivo

- posicionar o cache como adaptador fora do domínio, na composition root;
- montar chaves versionadas para produto, listagem e filtros;
- usar JSON com TTL mais jitter e invalidar depois do commit;
- tratar listagens e paginação com invalidação por versão;
- reconhecer o que não deve ser cacheado e como o cache negativo entra.

<LessonFigure
    name="owner"
    alt="Ferris segurando a chave de um armário de produtos numerados, representando chaves versionadas e um dono claro para cada dado."
    caption="Uma chave bem definida é metade da invalidação."
    size="small"
    align="right"
/>

Na aula 1 o cache era um `HashMap` local; na aula 2 vimos os comandos do
Redis. Agora os dois se encontram no `catalogo-api`. A regra arquitetural é a
do Módulo 05: o domínio não conhece Redis. O repositório de produtos ganha um
adaptador de cache ou um `ProdutoRepository` decorado com cache, montado na
composition root. O handler continua pedindo um produto; quem sabe ler o Redis
é o adaptador.

## Chave, formato e versão

Use a convenção da aula 2, com um detalhe importante para o valor:

```text
catalogo:v1:produto:SKU-010
catalogo:v1:lista:pagina=1:tamanho=20:ordenacao=nome
```

O `v1` é a versão do **formato do valor**. Se `ProdutoCache` ganhar um campo
obrigatório ou mudar o nome de um campo JSON, suba para `v2`. As chaves `v1`
antigas ficam inacessíveis e expiram pelo TTL, sem tentar desserializar dados
incompatíveis. Em produção, uma migração de cache é só deixar o TTL agir.

Serializar com `serde_json` é simples e legível, mas tem custo. Para um
produto pequeno, o JSON de algumas centenas de bytes cabe bem no Redis. Se o
objeto for muito grande, prefira guardar só os campos que a leitura usa. Nunca
serialize a entidade inteira com dados que não deveriam sair do banco, como
senha, token ou PII.

## TTL com jitter

O TTL do produto é uma decisão de negócio. Se o catálogo pode ficar alguns
minutos desatualizado, use uma base como 300 segundos. Para evitar que todas as
chaves expiram juntas, some um jitter:

<InteractiveCodeSnippet
    src="code/mod29/cache-distribuido.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
1a busca: hit=false preco=12990 db=1
2a busca: hit=true preco=12990 db=1
apos update: removidas=1 hit=false preco=14990 db=2
ttl entre 300 e 360: true
```

O exemplo usa a variação de tempo do sistema para calcular o jitter, apenas
para não depender de outra crate. Em produção, um gerador aleatório simples ou
o horário da criação já espalham as expirações. O importante é que a chave
sempre tenha TTL e que o valor não fique eterno se a invalidação falhar.

## Invalidação na escrita

A escrita no `catalogo-api` deve seguir esta ordem:

1. valide a entrada na fronteira, como no Módulo 07;
2. grave no Postgres dentro da transação e faça commit;
3. depois do commit, apague a chave do Redis;
4. se o `DEL` falhar, registre o erro com a chave e o motivo, sem desfazer o
   commit;
5. o TTL segue como limite máximo de desatualização.

O `DEL` não deve ser feito antes do commit. Se o commit falhar depois de apagar
o cache, tudo bem: a próxima leitura repopula com o valor antigo do banco, que
é correto. Se o commit der certo e o `DEL` falhar, o cache fica velho até o
TTL. Por isso os dois mecanismos existem: invalidação para o caso normal e TTL
para o caso de falha.

Em um cenário com muitas escritas no mesmo produto, o `DEL` repetido é barato
e idempotente. Se você optar por atualizar a chave no lugar (write-through),
precisa serializar o valor novo e garantir que a atualização só aconteça
depois do commit; apagar continua sendo mais simples.

## Listagens, paginação e versão do catálogo

Listagens são mais difíceis de invalidar: a chave depende de página, tamanho,
ordenação e filtros, e uma escrita em um produto pode aparecer em várias
páginas. Duas abordagens práticas:

- **TTL curto para listas**, por exemplo 30 a 60 segundos. É simples e aceita
  atraso pequeno;
- **chave de versão do catálogo**: mantenha um contador
  `catalogo:v1:versao` incrementado a cada escrita relevante. A chave da lista
  inclui a versão atual:
  `catalogo:v1:lista:v{versao}:pagina=1:...`. Quando a versão sobe, as chaves
  antigas ficam inacessíveis e expiram pelo TTL.

A versão do catálogo resolve invalidação em massa sem `DEL` por padrão. O custo
é que uma escrita invalida todas as listagens, o que pode ser aceitável em um
catálogo de leitura intensa e escrita rara. Meça antes de escolher: a aula 8
mostra como medir o hit ratio real.

Nunca monte a chave a partir de string crua do usuário sem normalizar. Filtros
devem ser serializados em ordem fixa e com valores canônicos. `pagina=1` e
`pagina=01` não podem virar chaves diferentes; `ordenacao=preco` vindo de uma
allowlist, como no Módulo 07, evita chaves infinitas criadas por entrada
arbitrária.

## Cache negativo

Para leituras de um SKU inexistente, cachear o miss evita que um atacante ou
um cliente com bug consulte o Postgres em loop. Modele o valor do cache para
distinguir os três estados:

```rust showLineNumbers
#[derive(serde::Serialize, serde::Deserialize)]
enum ValorCache {
    Encontrado(Produto),
    Ausente,
}
```

Use TTL curto para `Ausente`, por exemplo 30 segundos. Se o repositório falhar
com erro de conexão, não grave `Ausente`: o erro é transitório e o fallback
deve consultar o banco de novo. Também lembre que um `DEL` na escrita de um
produto recém-criado não encontra a chave negativa antiga se ela tiver outro
nome; use a mesma chave para os dois estados.

## O que não cachear

- respostas que dependem do usuário autenticado sem incluir o usuário ou papel
  na chave;
- segredos, tokens, senhas e dados pessoais;
- resultado de health check e métricas;
- dados que precisam refletir a escrita no mesmo instante, a menos que a
  invalidação seja parte da transação de negócio;
- erros transitórios do banco como se fossem ausência de dado.

O cache do catálogo deve ser público e reconstruível. Se amanhã o Redis for
apagado por completo, a API continua respondendo, só com mais carga no
Postgres.

## Aplicando no `catalogo-api`

No workspace do Módulo 05, o cache entra como um adapter e não como dependência
do domínio:

```text
catalogo/
└── crates/
    ├── catalogo-core/
    │   └── src/produto.rs          # domínio e porta ProdutoRepository
    └── catalogo-api/
        └── src/
            ├── cache_produto.rs    # adapter Redis com JSON e TTL
            ├── repositorio_pg.rs   # fonte de verdade
            └── main.rs             # composition root monta cache + repo
```

Checklist de integração:

- [ ] o domínio não importa `redis`;
- [ ] a chave inclui namespace, versão, tipo e identificador normalizado;
- [ ] todo valor cacheado tem TTL com jitter;
- [ ] a escrita faz commit e depois invalida a chave;
- [ ] falha do cache vira miss ou fallback, nunca `unwrap`;
- [ ] listagens usam TTL curto ou versão do catálogo;
- [ ] cache negativo tem TTL curto e não grava erro transitório;
- [ ] nenhum segredo ou PII entra no cache.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `serde_json` falha ao ler valor antigo | formato mudou sem subir a versão | suba a chave para `v2` e deixe o TTL limpar `v1` |
| cache contém valor antigo após `PUT` | invalidação antes do commit ou erro silencioso no `DEL` | invalide depois do commit e registre a falha |
| listagens nunca atualizam | versão do catálogo não sobe | incremente a versão em toda escrita que altera listagem |
| chaves infinitas por filtros | entrada livre virou parte da chave | valide filtros e ordenação em allowlist e normalize |
| SKU inexistente derruba o banco | sem cache negativo | cacheie `Ausente` com TTL curto |
| erro de rede fica cacheado | falha transitória gravada como ausência | só cacheie ausência confirmada |
| produto completo serializado vaza PII | entidade de domínio usada como DTO de cache | crie um DTO de cache só com campos públicos |
| memória do Redis sem limite | sem `maxmemory-policy` | configure política e TTL conforme a aula 5 |

## Resumo

- O cache é um adapter fora do domínio; a fonte de verdade continua no
  Postgres.
- Chaves carregam namespace, versão, tipo e identificador normalizado.
- Valor em JSON com TTL mais jitter; escrita faz commit e depois `DEL`.
- Listagens usam TTL curto ou uma chave de versão do catálogo.
- Cache negativo é um valor explícito com TTL curto e nunca grava erro
  transitório.
- Nem todo dado deve ser cacheado: segredos, PII e respostas por usuário ficam
  fora.

O cache já funciona no caminho feliz. Falta sobreviver quando o Redis cai:
[Resiliência e degradação](./4-resiliencia-falhas.md).

<LessonComplete
    moduleId="rust-middle-module-9"
    lessonId="3-cache-distribuido"
/>
