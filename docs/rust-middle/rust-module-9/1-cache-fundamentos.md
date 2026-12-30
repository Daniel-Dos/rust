---
sidebar_position: 1
sidebar_label: 1. Fundamentos de cache
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Fundamentos de cache

## Objetivo

- entender o que o cache acelera e qual preço de consistência ele cobra;
- escolher entre cache-aside, read-through, write-through e write-behind;
- definir TTL, expiração com jitter e política de eviction sem criar um cache
  eterno e errado;
- invalidar o cache na escrita e reconhecer as corridas entre atualização e
  preenchimento;
- evitar cache stampede com single-flight e reconhecer o cache negativo.

<LessonFigure
    name="rapido"
    alt="Ferris ao lado de um banco de dados e de um cache, mostrando que a leitura rápida vem de uma cópia e não da fonte de verdade."
    caption="O cache é uma cópia descartável: o banco continua sendo a verdade."
    size="small"
    align="right"
/>

Cache é uma cópia de um dado em um lugar mais rápido de ler. Em uma API de
catálogo, a leitura de um produto é muito mais frequente do que a escrita.
Guardar o JSON do produto por alguns minutos evita repetir a mesma query no
Postgres milhares de vezes. O ganho é latência menor e menos carga no banco. O
custo é que existem agora duas cópias do dado, e uma delas pode ficar velha.

O erro mais comum é tratar o cache como se fosse a fonte de verdade. Ele não
é. O banco continua mandando: se o cache sumir por completo, a API precisa
funcionar, apenas mais devagar. Essa regra orienta todas as decisões deste
módulo, inclusive a resiliência da aula 4.

## O que cache resolve e o que ele cobra

Antes de adicionar cache, pergunte se o dado tem as três características:

- **leitura muito mais frequente que escrita:** catálogo, configuração pública,
  resultado de consulta cara;
- **tolerância a atraso na atualização:** o preço pode ficar alguns segundos
  ou minutos desatualizado? Se não pode, o cache precisa de invalidação
  explícita e um TTL curto, ou talvez não valha a pena;
- **chave bem definida:** SKU, página e filtro de uma listagem, versão de um
  documento.

Dados que mudam a cada segundo, respostas personalizadas por usuário e
informação sensível raramente ganham com um cache compartilhado. A métrica
que resume o aproveitamento é o **hit ratio**:

```text
hit ratio = hits / (hits + misses)
```

Um cache com 10% de hit ratio adiciona uma ida de rede para quase toda leitura
e quase não alivia o banco. Antes de otimizar, meça como no Módulo 08.

## Estratégias de leitura e escrita

As estratégias mais usadas se combinam. O nome muda conforme quem coordena a
leitura e a escrita:

| Estratégia | Como funciona | Quando usar |
| --- | --- | --- |
| Cache-aside | A aplicação lê o cache; no miss, busca na fonte e grava no cache | Padrão mais comum, simples de raciocinar e tolerante a falha do cache |
| Read-through | A biblioteca de cache busca na fonte no miss | O cache conhece a fonte; menos controle na aplicação |
| Write-through | Toda escrita atualiza a fonte e o cache juntos | Leitura logo após a escrita precisa estar sempre atual |
| Write-behind | A escrita vai para o cache e é sincronizada depois | Alto volume de escrita, com risco de perda e ordem |

O `catalogo-api` usa **cache-aside com invalidação na escrita**. A leitura
tenta o cache e, no miss, busca no Postgres e grava o JSON. A escrita grava no
Postgres e apaga a chave do cache. Apagar é mais simples do que atualizar:
o próximo leitor preenche o valor novo a partir do banco, sem duplicar regra
de serialização. O trade-off é que a primeira leitura depois da escrita paga
um miss.

## TTL, expiração e eviction

TTL (**time to live**) é o tempo que uma entrada vive no cache. Ele resolve
dois problemas:

- **dado esquecido:** se a invalidação falhar, a entrada expira sozinha;
- **memória limitada:** entradas antigas saem mesmo sem serem acessadas.

Escolha o TTL pelo quanto o dado pode ficar desatualizado, não pelo quanto você
quer que ele dure. Produto tem TTL de minutos; uma taxa de câmbio pode merecer
segundos; um catálogo estático pode ficar horas.

Evite dar o mesmo TTL para todas as chaves criadas no mesmo instante. Se um
deploy ou uma importação preenche 10 mil chaves com TTL de 300 segundos, todas
expiram juntas e a rajada seguinte vai toda para o banco. Adicione um **jitter**
pequeno, por exemplo 300 segundos mais um valor pseudoaleatório entre 0 e 60.

Além do TTL, o servidor de cache precisa de uma política de eviction para
quando a memória encher. No Redis, `maxmemory-policy allkeys-lru` remove as
chaves menos usadas recentemente; `volatile-lru` só remove chaves com TTL.
Escolha uma política explícita e monitore `evicted_keys`. Na aula 5 voltamos a
esse ponto.

Um caso especial é o **cache negativo**: gravar que um SKU não existe evita
repetir a consulta a cada requisição de um recurso inexistente. Use TTL curto
(por exemplo 30 segundos) e nunca cacheie erro transitório do banco como se
fosse ausência. O valor negativo precisa ser distinguível de um produto real,
normalmente um envelope `Option` ou um tipo próprio.

## Invalidação e consistência

Com cache-aside, a sequência de escrita é:

1. grave no Postgres e faça commit;
2. apague a chave no cache;
3. se a remoção falhar, registre o erro; o TTL limite a janela de dado velho.

Não apague o cache antes do commit: outra requisição pode preencher o cache
com o valor antigo entre as duas operações. Também não coloque a remoção
dentro da transação do banco, porque o cache não participa do rollback.

Existe ainda uma corrida clássica entre leitor e escritor:

1. o leitor não encontra a chave e busca `preco = 100` no banco;
2. o escritor grava `preco = 120` e apaga a chave;
3. o leitor, atrasado, grava `preco = 100` no cache.

O cache fica com o valor antigo até o TTL expirar. As defesas práticas são TTL
curto, versionar o valor ou usar um lock por chave na escrita. Em muitos
sistemas o TTL curto é suficiente; quando não for, trate a invalidação como
parte do fluxo de escrita e teste a corrida.

## Cache stampede e single-flight

Quando uma chave quente expira, dezenas de requisições simultâneas veem o mesmo
miss e consultam o banco ao mesmo tempo. Esse efeito é o **cache stampede** (ou
thundering herd). Três defesas se combinam:

- **jitter no TTL**, para as chaves não expirarem juntas;
- **single-flight por chave**: só uma requisição busca na fonte e grava o
  resultado; as outras esperam ou recebem o valor recém-gravado;
- **lock distribuído com `SET NX PX`** quando o single-flight precisa valer
  entre réplicas da API. O comando só cria a chave se ela não existir.

Em um único processo, single-flight pode ser um `Mutex` por chave ou uma
célula de sincronização. Entre processos, o lock no Redis precisa de TTL e de
um identificador para ser liberado apenas por quem o adquiriu. A aula 2 mostra
o `SET NX PX`; a aula 3 aplica a ideia ao `catalogo-api`.

## Exemplo: cache-aside com TTL

O exemplo abaixo roda sem dependências externas. Ele simula um repositório,
um cache local com TTL e os contadores de hit e miss:

<InteractiveCodeSnippet
    src="code/mod29/cache-aside.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
1a busca: Teclado mecanico | consultas=1
2a busca: Teclado mecanico | consultas=1
SKU-999 existe: false | consultas=2
apos invalidar: Teclado mecanico | consultas=3
hits=1 misses=3
```

A segunda busca não incrementa `consultas`: veio do cache. A busca por
`SKU-999` também é um miss e vai ao repositório, mas não grava nada porque o
produto não existe. Depois de `invalidar`, a próxima busca volta ao repositório
e repopula a entrada.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| cache fica desatualizado para sempre | chave sem TTL e sem invalidação | defina TTL e invalide na escrita |
| API inteira cai quando o cache cai | leitura trata o cache como obrigatório | trate falha do cache como miss e use fallback |
| pico de carga no banco a cada expiração | todas as chaves com o mesmo TTL | adicione jitter ao TTL |
| produto antigo volta após update | invalidação antes do commit ou corrida leitor/escritor | invalide depois do commit e limite com TTL |
| recurso inexistente castiga o banco | nenhum cache negativo | cacheie ausência com TTL curto e tipo próprio |
| erro de banco fica cacheado como ausência | cache negativo gravou uma falha transitória | só cacheie ausência confirmada |
| muitos misses em chave quente | stampede na expiração | single-flight ou lock `SET NX PX` |
| cache guarda senha ou dado pessoal | chave sem escopo e dado sensível | nunca cacheie segredo ou PII sem necessidade |

## Resumo

- Cache é cópia descartável; a fonte de verdade continua sendo o banco.
- Cache-aside com invalidação na escrita é o padrão simples para o catálogo:
  leia do cache, no miss busque no banco e grave; na escrita, apague a chave.
- TTL limita o dado velho e libera memória; jitter evita expiração em massa.
- Invalide depois do commit, não dentro da transação, e aceite que o TTL é a
  rede de segurança quando a remoção falha.
- Cache negativo precisa de TTL curto e nunca deve gravar erro transitório.
- Stampede se combate com jitter, single-flight e, entre réplicas, `SET NX`.

Agora que a ideia está clara, falta o Redis de verdade:
[Redis na prática](./2-redis-comandos.md).

<LessonComplete
    moduleId="rust-middle-module-9"
    lessonId="1-cache-fundamentos"
/>
