---
sidebar_position: 4
sidebar_label: 4. Sharding e contenção
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Sharding, atores e contenção

## Objetivo

- particionar o estado por chave e explicar o que o sharding melhora (e o que
  não resolve);
- reconhecer o custo de contenção de lock e de cache no desenho do store;
- manter o contrato da porta enquanto o adapter muda por dentro;
- evoluir o ator de importação com fila limitada, confirmação e dreno;
- aplicar supervisão sem duplicar estado nem esconder falha.

<LessonFigure
    name="owner"
    alt="Ferris administrando vários baldes de chaves separados, cada um com seu próprio cadeado, representando shards independentes no armazém."
    caption="Sharding troca um lock global por vários locks pequenos: o ganho aparece quando as chaves se distribuem e a contenção era real."
    size="small"
    align="right"
/>

No Módulo 01, o `armazem` tinha um `Arc<Mutex<BTreeMap<...>>>`. Um lock,
todas as chaves, todas as operações. É um ótimo começo: simples, correto e
fácil de testar. O problema aparece quando dois clientes diferentes gravam
chaves diferentes e ainda assim disputam o mesmo mutex. Você não precisa de uma
estrutura lock-free para melhorar isso; muitas vezes basta **dividir o lock em
partes independentes**.

## Sharding por hash

Sharding (ou particionamento) escolhe um dos `N` shards a partir de um hash da
chave. A regra de ouro é: **a mesma chave precisa cair sempre no mesmo shard**.
Se `inserir` usa uma função de hash e `obter` usa outra, o valor some entre uma
operação e outra. Um `HashMap` padrão usa `RandomState`, cuja semente muda por
processo e entre instâncias; para o mesmo processo um mapa por shard seria
suficiente, mas um hash estável como FNV-1a deixa o particionamento
compreensível e reproduzível entre execuções.

```rust showLineNumbers
fn indice(&self, chave: &str) -> usize {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in chave.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (hash as usize) % self.shards.len()
}
```

O exemplo mínimo mostra os baldes independentes, a leitura, a remoção e a
contagem por shard:

<InteractiveCodeSnippet
    src="code/mod20/sharding.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada (o FNV-1a é estável, então a distribuição se repete):

```text
contagens=[2, 1, 1, 2]
sku-1=valor-1
removido=true
contagens=[2, 0, 1, 2]
```

Três observações importantes:

1. **O lock é por shard.** `inserir` trava apenas o balde calculado; operações
   em shards diferentes correm em paralelo.
2. **`listar` não é um snapshot global.** Cada shard é percorrido com seu lock
   um de cada vez; uma escrita concorrente pode aparecer em um shard e ainda
   não em outro. Para um snapshot consistente entre todas as chaves seria
   preciso parar o mundo ou versionar o estado. O contrato do `armazem` não
   promete essa atomicidade entre chaves.
3. **Não trave dois shards ao mesmo tempo.** Percorrer um de cada vez evita
   criar um ciclo de espera se outra operação também precisar de dois shards.
   Se um dia precisar de dois, defina uma ordem global de aquisição.

## Contenção de lock e de cache

Sharding reduz a **contenção de lock**: menos threads esperando pelo mesmo
mutex. Mas há outra disputa invisível: a **contenção de cache**. Cada núcleo
tem sua própria cache line e mantém uma cópia; quando um núcleo escreve, a
line é invalidada nos outros. Se dois contadores ou dois locks frequentemente
usados caem na mesma cache line (normalmente 64 bytes), eles “brigam” pela
mesma line mesmo sem compartilhar o mesmo lock. Isso é **false sharing**.

No `ArmazemSharded`, um `Mutex<BTreeMap<...>>` ocupa cerca de 32 bytes na
plataforma de 64 bits: ainda assim dois shards adjacentes podem dividir a mesma
cache line de 64 bytes, então não conte com o tamanho do `Mutex` para evitar
false sharing. Um vetor de contadores `AtomicU64` apertados lado a lado sofre
do mesmo problema de forma ainda mais clara. As ferramentas de
diagnóstico e mitigação são:

- medir antes: perfis de CPU e contadores de contenção;
- alinhar estruturas quentes com `#[repr(align(64))]` ou `crossbeam_utils::CachePadded`;
- separar por shard/thread o que era compartilhado, como no sharding;
- aceitar o custo quando o ganho real é pequeno.

O aprofundamento de layout, cache lines, SoA/AoS e SIMD fica no Módulo 07.
Nesta aula o recado é: **sharding é uma hipótese que se mede**, não um selo de
performance. Se todas as requisições usam a mesma chave, todos caem no mesmo
shard e o ganho é zero.

## No `armazem`: o store sharded

A evolução do adapter mantém a porta `Armazem` intacta. A CLI não sabe que
existe shard; o teste de contrato do Módulo 01 continua valendo.

```mermaid
flowchart LR
    accTitle: Evolução do armazem no Módulo 02
    accDescr: A CLI passa a depender de armazem-store e da nova crate armazem-import; as duas dependem de armazem-core; o importador recebe um Arc do trait Armazem e compartilha o handle de métricas.
    CLI["armazem-cli<br/>composition root"] --> CORE["armazem-core<br/>domínio, erros e Metricas"]
    CLI --> STORE["armazem-store<br/>ArmazemSharded"]
    CLI --> IMPORT["armazem-import<br/>ator Importador"]
    STORE --> CORE
    IMPORT --> CORE
    IMPORT -. "Arc<dyn Armazem>" .-> STORE
```

O construtor valida o número de shards na fronteira (`1..=64`) e devolve
`ErroArmazem::Configuracao`. O handle `Metricas` é criado pelo store e
compartilhado com o importador via `store.metricas()`. A CLI guarda
`Arc<dyn Armazem>`, entrega um clone ao importador e continua usando o mesmo
trait para os comandos síncronos.

```rust showLineNumbers
let store = ArmazemSharded::novo(config.shards).map_err(|erro| erro.to_string())?;
let metricas = store.metricas();
let armazem: Arc<dyn Armazem> = Arc::new(store);
let importador =
    Importador::novo(Arc::clone(&armazem), config.capacidade, metricas.clone())
        .map_err(|erro| erro.to_string())?;
```

As métricas contam `insercoes`, `leituras`, `remocoes`, `erros` e
`importados`. A inserção vinda do importador passa pelo mesmo `Armazem::inserir`
e conta nos dois lugares: `insercoes` no store e `importados` no ator. O erro de
fila cheia não chama o store; é uma decisão anterior à gravação.

## Ator de importação: fila, confirmação e dreno

A crate `armazem-import` transforma a aula de canais em código de produção
pequeno. O ator é dono do `Receiver`; a CLI e os testes conversam com ele por
métodos que enviam mensagens.

<InteractiveCodeSnippet
    src="code/mod20/ator-importacao.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
importado sku-1: 3 bytes
importado sku-2: 4 bytes
importado sku-3: 3 bytes
total=3 importados=3
```

O snippet mantém o essencial do laboratório: `sync_channel(capacidade)`,
confirmação por `SyncSender<usize>`, contador de importados e um `encerrar` que
fecha a fila e espera o worker. No laboratório, a mensagem é mais rica
(`Chave`, `Valor` e `Resultado<()>`), e `tentar_importar` expõe o caminho não
bloqueante com `ErroArmazem::Sobrecarga`.

Por que não usar `ArrayQueue` aqui? Porque a fila de um ator com um consumidor
não ganha nada em ser lock-free: o worker já serializa o processamento. O canal
da std ainda oferece o comportamento de fechamento e dreno que queremos quando
todos os `Sender` somem. Uma `ArrayQueue` seria razoável se vários produtores
precisassem enfileirar sem bloquear e a política fosse recusar.

## Supervisão: o que sobrevive ao panic

O Módulo 01 apresentou supervisão como ideia. No Módulo 02 ela conversa com os
shards e as métricas: o estado confirmado mora **fora** do worker. Se o worker
entra em panic, um supervisor detecta pelo `JoinHandle`, recria o worker com um
canal novo e continua do estado já persistido.

<InteractiveCodeSnippet
    src="code/mod20/supervisor.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada (a mensagem de panic do worker aparece no stderr e é esperada):

```text
panic detectado=true
total apos reinicio=9
```

A regra de projeto: quem reinicia é o supervisor, não o próprio worker; o
estado durável ou compartilhado (store, métricas) fica fora da thread que pode
falhar. No laboratório, o `Importador::encerrar` trata um `join` com panic como
`FalhaInterna`; o desafio extra é adicionar um supervisor que recria o worker em
vez de encerrar o serviço.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| calcular o shard com funções diferentes em `inserir` e `obter` | chave “some” ou aparece no lugar errado | centralize `indice` em um único método |
| `shards == 0` | divisão por zero/panic | validar no construtor e na configuração |
| travar todos os shards para `listar` segurando-os juntos | contenção e risco de deadlock | um shard de cada vez e documente que não é snapshot global |
| esperar ganho de sharding com uma única chave quente | todo tráfego no mesmo lock | medir a distribuição; sharding não resolve hot key |
| ator com fila ilimitada | memória cresce sob carga | capacidade validada e `send`/`try_send` explícitos |
| reiniciar worker perdendo o estado confirmado | dados somem no panic | store/métricas fora do worker; só a fila é reconstruída |
| panic no worker engolido sem log | falha silenciosa | `join` verifica `Err`, registra e conta erro |

## Resumo

- Sharding distribui locks por hash de chave e preserva a porta; não garante
  snapshot global em `listar`.
- Contenção de lock se reduz com mais shards; contenção de cache (false sharing)
  se reduz com layout e alinhamento, e tudo deve ser medido.
- O `armazem` ganha `ArmazemSharded`, `Metricas` compartilhadas e uma crate
  `armazem-import` que depende só do core.
- O ator de importação combina fila limitada, confirmação por item e dreno no
  encerramento; backpressure é bloqueio (`importar`) ou recusa (`Sobrecarga`).
- Supervisão recria o worker; o estado confirmado precisa viver fora dele.

<LessonComplete
    moduleId="rust-advanced-module-2"
    lessonId="4-sharding-atores-contencao"
/>

Falta provar que o desenho se comporta sob entrelaçamentos ruins: [Testes de
concorrência com `loom` e estresse](./5-testes-concorrencia-loom-estresse.md).
