---
sidebar_position: 5
sidebar_label: 5. Operação e testes de segurança
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Operação de membros, cluster em localhost e testes de segurança

## Objetivo

- explicar como adicionar e remover membros sem criar duas maiorias
  concorrentes;
- diferenciar simulação determinística, teste de loopback em `localhost` e
  verificação de invariantes;
- registrar eventos de consenso e detectar violações de segurança;
- montar um roteiro de testes de falha, recuperação e rebalanceamento.

## Operação de membros

<LessonFigure
    name="lab"
    alt="Ferris de jaleco acompanhando três nós em portas locais, um nó novo recebendo snapshot e um painel de invariantes de consenso marcadas como verdadeiras."
    caption="Mudar membros é uma operação de protocolo: o nó novo precisa aprender o estado antes de votar e servir."
    size="small"
    align="right"
/>

Adicionar um nó ao cluster não é só abrir uma porta e incluir o endereço na
lista. O nó novo começa com log e estado vazios; se ele puder votar antes de
estar em dia, pode ajudar a formar uma maioria que não tem as entradas
confirmadas. O fluxo seguro é:

1. **adicionar como aprendiz** (ou nó sem voto): ele recebe snapshot mais
   sufixo e acompanha o líder sem participar de eleições;
2. **confirmar que o aprendiz está atualizado**: `applied_index` próximo do
   líder e estado igual;
3. **promover a membro votante** com uma mudança de configuração coordenada;
4. **remover o membro antigo** só depois que a nova configuração estiver
   confirmada pela maioria.

Em Raft, a mudança de configuração mais segura é a **configuração conjunta**:
primeiro o cluster entra em `C_old,new`, em que uma decisão precisa de
maioria tanto na configuração antiga quanto na nova; quando essa entrada é
confirmada, entra em `C_new` sozinha. Esse passo intermediário evita que dois
grupos diferentes se considerem maioria durante a transição. Uma alternativa
mais simples para sistemas pequenos é mudar um membro por vez, mas ainda é
responsabilidade do operador garantir que o novo nó está em dia e que não há
duas mudanças concorrentes.

| Operação | Risco se for feita sem cuidado | Proteção |
| --- | --- | --- |
| adicionar nó vazio como votante | ele pode votar com log atrasado | adicionar como aprendiz e sincronizar por snapshot + sufixo |
| remover dois nós de uma vez | configuração antiga e nova podem ter maiorias diferentes | mudar um por vez ou usar configuração conjunta |
| transferir liderança durante migração | cliente vê erros e escrita pode ficar sem quórum | transferir para nó atualizado e aguardar confirmação |
| rebalancear chaves sem catch-up | dono novo não tem dados antigos | copiar snapshot/sufixo, confirmar e só então trocar dono |
| reiniciar nó sem persistir snapshot e log | nó volta vazio ou atrasado | persistir log, snapshot e commit antes de responder OK |

## Cluster em localhost e níveis de teste

O crate `armazem-cluster` concentra a lógica de consenso e pode ser testado
sem socket. Para um teste de integração em `localhost`, você usa o mesmo
transporte TCP do Módulo 04: cada nó escuta em um endereço local, como
`127.0.0.1:7000`, `127.0.0.1:7001` e `127.0.0.1:7002`, e as mensagens de Raft
(`RequestVote`, `AppendEntries`, respostas) são quadros versionados no
protocolo. O importante é separar os níveis:

| Nível de teste | O que exercita | Velocidade | O que costuma pegar |
| --- | --- | --- | --- |
| unidade | funções de log, snapshot, hash e validação | microssegundos | erros de índice, checksum, contagem |
| simulação determinística | eleição, partição, snapshot e rebalanceamento em memória | milissegundos | bugs de protocolo e interleavings reproduzíveis |
| verificação de invariantes | histórico de líderes, commits, logs e snapshots | microssegundos | violações de segurança em cenários montados |
| loopback TCP | bind, framing, reconexão, timeout e serialização | segundos | problemas de transporte e porta que a simulação não vê |

O loopback não substitui a simulação: ele é lento, depende de portas e pode
ser intermitente. Use a simulação para a lógica e um pequeno smoke test TCP
para confirmar que o adaptador de transporte não quebra o protocolo. Em
`localhost`, porte efêmero (`127.0.0.1:0`) evita conflito entre testes; no
teste, leia a porta escolhida pelo sistema e conecte os clientes a ela.

Um exemplo completo de transporte em `localhost` está abaixo. Ele sobe um
servidor em `127.0.0.1:0`, conecta um cliente na mesma máquina e troca quadros
com prefixo de tamanho em big-endian (`VoteReply` e `AppendReply` são as
respostas). O framing segue o estilo do Módulo 04; no cluster real, o payload
seria decodificado como `RequestVote`/`AppendEntries` e entregue ao
`ClusterRaft`. Rode localmente com `rustc --edition 2024 cluster_localhost.rs`
porque o Playground pode bloquear sockets:

<InteractiveCodeSnippet
    src="code/mod27/cluster_localhost.rs"
    allowExecute={false}
    allowEdit={true} />

Saída:

```text
servidor recebeu: RequestVote|termo=2;candidato=1;ultimo=1
servidor recebeu: AppendEntries|termo=2;lider=1;prev=1;commit=1
cliente recebeu: VoteReply|termo=2;concedido=true
cliente recebeu: AppendReply|termo=2;ok=true
loopback_ok=true quadros_cliente=2 quadros_servidor=2 timeout_ms=2000
```

O que observar:

- **Framing:** cada mensagem tem 4 bytes de tamanho em big-endian seguidos do
  payload UTF-8; o leitor valida o limite de 1024 bytes antes de alocar.
- **Timeout:** cliente e servidor configuram `read_timeout` e `write_timeout`
  de 2 segundos; uma conexão muda não prende a thread para sempre.
- **Porta efêmera:** `127.0.0.1:0` deixa o sistema escolher a porta, evitando
  conflito entre execuções; o cliente descobre o endereço por `local_addr`.
- **Limite didático:** o exemplo valida transporte e enquadramento, não a
  máquina de estados do Raft; a eleição e o commit já foram testados no
  `armazem-cluster` nas aulas anteriores.

### Do enquadramento ao cluster do serviço

No workspace do módulo, esse enquadramento aparece na prática em duas peças:

- `armazem-cluster::distribuido` define a máquina de consenso por nó e as
  mensagens `MensagemRaft` (`RequestVote`, `AppendEntries`,
  `InstallSnapshot` e respostas), com codificação binária própria;
- `armazem-service::ClusterRuntime` abre um listener TCP de peers, troca essas
  mensagens entre processos, persiste log e snapshot em WAL e aplica os
  comandos confirmados no armazenamento local.

O servidor ganha o modo cluster com quatro flags:

```bash showLineNumbers
cargo run -q -p armazem-server -- \
  --endereco 127.0.0.1:8000 --cluster-id 0 \
  --cluster-peer 127.0.0.1:7000 \
  --cluster-membros 127.0.0.1:7000,127.0.0.1:7001,127.0.0.1:7002 \
  --data-dir /tmp/armazem-no-0
# repita para os ids 1 e 2 com portas e diretórios próprios
```

O líder atende escrita e confirma com maioria; um seguidor responde
`INDISPONIVEL` para escrita e o serviço expõe `formatar_saude()` com
`cluster_id`, `lider` e `termo` (no Módulo 10 isso vira o opcode `HEALTH` do
protocolo v2). O teste `armazem-service/tests/cluster_tcp.rs` sobe três nós em
portas efêmeras e valida eleição, replicação e leitura nos seguidores.

## Verificar invariantes de segurança

Um teste de consenso não deve olhar só para o estado final. Ele deve registrar
os eventos importantes e verificar propriedades que valem em **todo**
histórico possível:

- **um líder por termo:** dois nós nunca podem ser líderes no mesmo termo;
- **commit é imutável:** uma entrada confirmada em um índice não pode ser
  substituída por outra;
- **líder contém o commit:** todo líder de um termo posterior precisa conter
  todas as entradas já confirmadas nos logs;
- **log matching:** se dois logs têm a mesma entrada em um índice com o mesmo
  termo, os prefixos são iguais;
- **snapshot só cobre o aplicado:** um snapshot não pode ir além do
  `applied_index` do nó;
- **rebalanceamento conserva chaves:** toda chave tem exatamente um dono no
  anel, e remover ou adicionar nó move só a fatia esperada.

O exemplo abaixo implementa um validador pequeno de histórico e mostra um
cenário válido seguido de três violações detectadas:

<InteractiveCodeSnippet
    src="code/mod27/seguranca_consenso.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
cenario valido: lideres=[1, 2, 3] commits=3 snapshots_ok=(true, true)
lider duplicado detectado: Err("dois lideres no termo 2: no 2 e no 0")
log sem entrada comprometida detectado: Err("lider do termo 4 nao contem a entrada comprometida de indice 2")
snapshot acima do aplicado detectado: Err("snapshot indice 2 maior que o aplicado 1 no no 1")
```

O que observar:

- **Cenário válido:** três termos diferentes elegem três líderes (`1`, `2` e
  `3`), três entradas são confirmadas em ordem e os snapshots são criados até
  índices já aplicados. O validador não encontra violação.
- **Líder duplicado:** o mesmo termo 2 recebe o nó 2 e depois o nó 0. Como
  viola a segurança, o validador devolve erro em vez de aceitar o histórico.
- **Log de líder incompleto:** um líder do termo 4 tenta registrar um log que
  não contém a entrada confirmada de índice 2. Ele seria recusado pelo voto
  dos nós que têm o log atualizado e é apontado pelo validador.
- **Snapshot adiantado:** um nó com `applied_index = 1` tenta criar snapshot
  no índice 2. O snapshot incluiria estado que ainda não foi aplicado e é
  rejeitado.
- **Por que registrar eventos:** em um teste com dezenas de operações, fica
  difícil enxergar o bug só pelo estado final. O validador transforma cada
  violação em uma mensagem clara e localizada, sem depender de tempo real.

Para o rebalanceamento, os testes em `armazem-cluster` comparam o anel antes e
depois de adicionar ou remover um nó, verificam que o plano é ordenado e que
as chaves migradas são exatamente as do nó afetado. No laboratório, você vai
rodar essas quatro frentes em etapas cumulativas e conferir os números.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| testar só o caminho feliz do consenso | bug aparece só em partição ou eleição disputada | injetar partição, candidato atrasado e outro termo |
| adicionar nó vazio direto como votante | eleição pode escolher líder sem entradas confirmadas | sincronizar como aprendiz e só depois promover |
| mudar dois membros ao mesmo tempo | dois quóruns podem existir durante a transição | mudar um por vez ou usar configuração conjunta |
| usar `sleep` para esperar eleição em teste | teste lento e intermitente | disparar eventos e controlar tempo na simulação |
| testar loopback sem separar framing | bug de TCP se mistura com bug de Raft | testar protocolo em memória e usar loopback só como smoke test |
| considerar um validador de estado final suficiente | perde violações intermediárias | registrar eventos de líder, commit, log e snapshot |
| ignorar checksum de snapshot | estado corrompido pode ser instalado | validar checksum e contiguidade antes de aplicar |
| confundir plano de migração com dados já migrados | chave some se o dono mudar antes da cópia | executar cópia, confirmar e depois atualizar o anel |

## Resumo

- Operação de membros exige catch-up por snapshot, promoção gradual e
  configuração coordenada para não criar maiorias concorrentes.
- Simulação determinística cobre lógica de consenso e partições; loopback
  cobre transporte e portas; os dois têm papéis diferentes.
- Invariantes de segurança devem ser verificadas em históricos de eventos, não
  apenas no estado final: líder único por termo, commit imutável, log matching
  e snapshot limitado ao aplicado.
- No laboratório, `armazem-cluster` e os quatro passos cumulativos reúnem log,
  Raft, snapshot e consistent hashing em testes determinísticos.

No [laboratório](./6-laboratorio.md), você implementa o cluster replicado em
quatro etapas e valida cada invariante com testes determinísticos.

<LessonComplete
    moduleId="rust-advanced-module-9"
    lessonId="5-operacao-membros-testes-seguranca"
/>
