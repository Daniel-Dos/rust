---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: cluster replicado no `armazem`

<div className="row">
<div className="col">

**Objetivo:** construir um cluster replicado em memória em quatro etapas
cumulativas: log líder-seguidor com commit por maioria, eleição e termos no
estilo Raft, snapshot com compactação e recuperação, e consistent hashing com
rebalanceamento.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco diante de três nós replicando um log, de um snapshot compacto e de um anel de consistent hashing com pontos virtuais."
    caption="Quatro etapas cumulativas: cada uma compila sozinha, acumula os testes da etapa anterior e roda sem sleep."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Replicação líder-seguidor e log indexado](./1-replicacao-log-lider-seguidor.md);
- [Raft: termos, eleição, commit e segurança](./2-raft-eleicao-termos-commit.md);
- [Snapshot, recuperação e compactação](./3-snapshot-recovery-compactacao.md);
- [Consistent hashing e rebalanceamento](./4-consistent-hashing-rebalanceamento.md);
- [Operação de membros, cluster em localhost e testes](./5-operacao-membros-testes-seguranca.md).

Parta do workspace `armazem` terminado no Módulo 08 e acrescente a crate
`armazem-cluster`:

```bash showLineNumbers
cd static/code/mod27/projeto
cargo new --lib armazem/crates/armazem-cluster
```

Registre o novo membro no `Cargo.toml` da raiz:

```toml showLineNumbers
[workspace]
members = [
    "armazem/crates/armazem-core",
    "armazem/crates/armazem-store",
    "armazem/crates/armazem-import",
    "armazem/crates/armazem-cli",
    "armazem/crates/armazem-runtime",
    "armazem/crates/armazem-wal",
    "armazem/crates/armazem-persist",
    "armazem/crates/armazem-ffi",
    "armazem/crates/armazem-mmap",
    "armazem/crates/armazem-proto",
    "armazem/crates/armazem-server",
    "armazem/crates/armazem-client",
    "armazem/crates/armazem-fast",
    "armazem/crates/armazem-dist",
    "armazem/crates/armazem-cluster",
    "armazem/crates/armazem-service",
]
resolver = "3"
```

O `armazem-cluster` depende de `armazem-dist` e expõe cinco módulos:
`log`, `raft`, `snapshot`, `anel` e `distribuido`. O `armazem-service` usa o
`ClusterRuntime` para conectar os nós por TCP e aplicar comandos no
armazenamento local. O pacote `aulas` passa a se chamar `mod27-aulas` e traz
um binário por exemplo do módulo (`aula-replicacao-log`,
`aula-raft-eleicao`, `aula-snapshot-recovery`, `aula-consistent-hashing`,
`aula-seguranca-consenso` e `aula-cluster-localhost`).

:::info[Código inicial e solução]
Os arquivos `...-inicial.rs` têm `TODO` e não passam nos testes até você
resolver. As soluções isoladas das etapas 1 a 4 ficam em
`static/code/mod27/lab/`; cada solução usa `#[path]` para reaproveitar a etapa
anterior, então os testes acumulam (4, 12, 20 e 26 testes ao final). O
workspace Cargo pronto está em
[`static/code/mod27/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod27/projeto)
(e espelhado em `lets-rust-codigo/avancado/mod27`).
:::

Nada no laboratório usa `sleep` nem portas fixas. A simulação determinística
continua sendo a base dos testes de protocolo; no projeto, o mesmo desenho
alimenta o `ClusterRuntime`, que troca `MensagemRaft` por RPC TCP em
`localhost` e persiste o diário em WAL.

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-avancado-modulo-9" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Log replicado" default>

  **Objetivo:** implementar um cluster de três nós com líder fixo, log
  indexado, `commit_index`, `applied_index` e sincronização de seguidor após
  partição.

  **Tarefas:**

  1. Defina `NOS = 3`, `QUORUM = 2`, `Comando`, `Entrada` e `Log` com
     `ultimo_indice`, `ultimo_termo`, `anexar`, `entrada`, `truncar_desde`
     e `aplicar_ate`.
  2. Mantenha `commit_index` e `applied_index` separados; `aplicar_ate`
     executa as entradas em ordem e incrementa `applied_index` só depois de
     executar.
  3. Em `ClusterLog`, o líder anexa a entrada com o termo atual, replica para
     os seguidores não particionados, conta acks (líder mais seguidores com
     `match_index >= indice`) e só confirma com `QUORUM`.
  4. Quando não houver quórum, devolva `SemQuorum` mantendo a entrada no log
     sem confirmar. `sincronizar` reenvia pendências e confirma a última
     entrada se a maioria voltou.
  5. Teste replicação normal, um nó fora com sincronização posterior, falta de
     quórum com dois nós fora e monotonicidade de `applied_index`.

  :::tip[Dica]
  Separe o que é **replicado** (entrada no log, `match_index`) do que é
  **aplicado** (estado da máquina de estados). O seguidor só aplica até o
  `commit_index` que o líder propagou; uma entrada presente no log local mas
  ainda sem commit não pode aparecer no estado.
  :::

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod27/lab/passo-1-log-replicado-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod27/lab/passo-1-log-replicado-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod27/lab
  rustc --edition 2024 --test passo-1-log-replicado-solucao.rs -o /tmp/passo-1
  /tmp/passo-1
  ```

  Saída esperada (resumo):

  ```text
  running 4 tests
  test testes::applied_index_nunca_ultrapassa_commit_index ... ok
  test testes::lider_replica_e_aplica_em_todos ... ok
  test testes::particao_de_um_no_permite_quorum_e_sincroniza_depois ... ok
  test testes::particao_de_dois_nos_nao_confirma_e_entrada_pendente_commita_ao_curar ... ok

  test result: ok. 4 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-2" label="2 · Eleição e termos">

  **Objetivo:** adicionar termos, eleição no estilo Raft, votos condicionados
  ao log atualizado, replicação com truncamento de conflito e renúncia de
  líder antigo.

  **Tarefas:**

  1. Reuse `Log`, `Comando`, `NOS` e `QUORUM` do passo 1 via `#[path]`.
  2. Defina `Estado` (`Seguidor`, `Candidato`, `Lider`), `ErroRaft`,
     `NoRaft` e `ClusterRaft` com nós, partição e histórico de líderes.
  3. `iniciar_eleicao` incrementa o termo, vota em si e pede votos aos nós
     alcançáveis. O eleitor só vota se o termo do candidato não for menor,
     se ainda não votou em outro nó no termo e se o log do candidato estiver
     pelo menos tão atualizado quanto o seu.
  4. O candidato só vira líder com `QUORUM` votos. Se algum nó responder com
     termo maior, o candidato renuncia e volta a seguidor.
  5. `replicar` anexa no líder, copia entradas para os seguidores truncando
     sufixo conflitante, confirma com `QUORUM` e propaga o commit. Um líder
     que perde a liderança devolve `LiderancaPerdida`.
  6. `sincronizar` reenvia pendências e confirma a última entrada se houver
     quórum. Teste eleição, réplica, partição do líder, candidato
     desatualizado, renúncia por termo maior, falta de quórum, nó que não é
     líder e unicidade de líder por termo.

  :::tip[Dica]
  O termo é a chave para não ter dois líderes agindo ao mesmo tempo. Sempre
  atualize o termo local antes de responder a uma RPC e faça o nó com termo
  menor voltar a seguidor. A checagem de log atualizado é o que impede que um
  nó isolado, com log curto, ganhe uma eleição depois que o cluster confirmou
  entradas novas.
  :::

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod27/lab/passo-2-eleicao-termos-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod27/lab/passo-2-eleicao-termos-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod27/lab
  rustc --edition 2024 --test passo-2-eleicao-termos-solucao.rs -o /tmp/passo-2
  /tmp/passo-2
  ```

  Saída esperada: 12 testes passando (os 4 do passo 1 e os 8 do passo 2),
  incluindo `eleicao_com_maioria_escolhe_lider_no_termo_1`,
  `particao_do_lider_permite_novo_lider_em_termo_maior`,
  `candidato_com_log_desatualizado_nao_vence`,
  `termo_maior_faz_lider_antigo_renunciar_e_sincroniza` e
  `termos_de_lideranca_sao_unicos_e_crescentes`.

  </TabItem>

  <TabItem value="passo-3" label="3 · Snapshot e recuperação">

  **Objetivo:** criar snapshot com checksum, compactar o log, recuperar um nó
  a partir de snapshot mais sufixo e instalar snapshot em seguidor atrasado.

  **Tarefas:**

  1. Reuse `NoRaft` e `Log` do passo 2 via `#[path]`.
  2. Defina `Snapshot` com `ultimo_indice`, `ultimo_termo`, `estado` e
     `checksum` FNV-1a sobre índice, termo e pares chave=valor ordenados.
  3. `criar_snapshot` só aceita `indice == applied_index`, copia o estado,
     compacta `log.entradas` para manter só índices maiores e avança
     `primeiro_indice` para `indice + 1`.
  4. `recuperar` valida checksum, parte do estado do snapshot (se houver),
     reaplica o sufixo até `commit` e devolve um `NoRaft` pronto.
  5. `instalar_snapshot` valida checksum, exige `commit >= snapshot` e
     sufixo contíguo (`primeira entrada == snapshot + 1`), substitui estado e
     log e aplica até o commit.
  6. `planejar_transferencia` escolhe snapshot quando `next_index <=
     ultimo_snapshot` e entradas caso contrário. Teste compactação, snapshot
     fora do aplicado, recuperação, checksum inválido, seguidor atrasado,
     sufixo descontíguo e escolha da transferência.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod27/lab/passo-3-snapshot-recuperacao-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod27/lab/passo-3-snapshot-recuperacao-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod27/lab
  rustc --edition 2024 --test passo-3-snapshot-recuperacao-solucao.rs -o /tmp/passo-3
  /tmp/passo-3
  ```

  Saída esperada: 20 testes passando (os 12 anteriores e os 8 novos),
  incluindo `snapshot_compacta_log_e_preserva_estado`,
  `recuperacao_reconstroi_estado_a_partir_de_snapshot_e_log`,
  `seguidor_atrasado_instala_snapshot_e_sufixo` e
  `lider_escolhe_snapshot_para_seguidor_muito_atrasado`.

  </TabItem>

  <TabItem value="passo-4" label="4 · Consistent hashing">

  **Objetivo:** implementar um anel de consistent hashing com nós virtuais,
  distribuir chaves, adicionar e remover membros e gerar plano de migração
  mínimo.

  **Tarefas:**

  1. Reuse o passo 3 via `#[path]` para manter os testes anteriores.
  2. Implemente FNV-1a com mistura (splitmix) e `Anel` com `replicas`,
     `pontos: BTreeMap<u64, String>` e `nos: BTreeSet<String>`.
  3. `adicionar` insere `replicas` pontos virtuais `"{no}#{i}"` e não duplica
     nó já existente; `remover` apaga todos os pontos do nó.
  4. `responsavel` busca o primeiro ponto com posição maior ou igual ao hash
     da chave e dá a volta no anel se necessário.
  5. `planejar_rebalanceamento` devolve as chaves cujo responsável mudou, com
     `chave`, `de` e `para`, ordenadas por chave.
  6. Teste estabilidade da chave, equilíbrio com 1 versus 100 vnodes,
     adição e remoção de nó, plano ordenado e determinístico, anel vazio e
     nó repetido.

  :::tip[Dica]
  Use `BTreeMap` porque o anel precisa estar ordenado por posição de hash;
  `range(alvo..).next()` encontra o sucessor em tempo logarítmico e o
  `or_else` cuida da volta ao início do anel. Compare a distribuição com 1
  vnode e com 100 vnodes usando o mesmo conjunto de chaves para enxergar o
  ganho de equilíbrio, e nunca use `hash % N` quando `N` pode mudar.
  :::

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod27/lab/passo-4-rebalanceamento-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod27/lab/passo-4-rebalanceamento-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod27/lab
  rustc --edition 2024 --test passo-4-rebalanceamento-solucao.rs -o /tmp/passo-4
  /tmp/passo-4
  ```

  Saída esperada: 26 testes passando (os 20 anteriores e os 6 novos),
  incluindo `mesma_chave_cai_sempre_no_mesmo_no`,
  `nos_virtuais_melhoram_o_equilibrio`,
  `adicionar_no_move_apenas_chaves_para_o_no_novo` e
  `remover_no_migra_suas_chaves_para_os_restantes`.

  </TabItem>
</Tabs>

## Integração no workspace

As etapas isoladas usam `rustc --test`; no workspace, o mesmo desenho vira os
módulos do `armazem-cluster` e o runtime de cluster do `armazem-service`:

```text
armazem/crates/armazem-cluster/src/
├── log.rs          # Comando, Entrada, Log, commit_index e applied_index
├── raft.rs         # NoRaft, ClusterRaft, eleição, replicação e commit
├── snapshot.rs     # Snapshot, checksum, compactação e recuperação
├── anel.rs         # consistent hashing, vnodes e plano de migração
├── distribuido.rs  # NoDistribuido, MensagemRaft, codificação binária
└── lib.rs          # reexporta a API pública

armazem/crates/armazem-service/src/
├── cluster.rs      # ClusterRuntime, JournalRaft, ArmazemReplicado
└── lib.rs          # Servico local/cluster e composição
```

Os exemplos das aulas ficam em `aulas/exemplos/` e podem ser executados pelo
Cargo:

```bash showLineNumbers
cd static/code/mod27/projeto
cargo test -p armazem-cluster
cargo test -p armazem-service
cargo check --workspace --all-targets
cargo run -q -p mod27-aulas --bin aula-replicacao-log
cargo run -q -p mod27-aulas --bin aula-raft-eleicao
cargo run -q -p mod27-aulas --bin aula-snapshot-recovery
cargo run -q -p mod27-aulas --bin aula-consistent-hashing
cargo run -q -p mod27-aulas --bin aula-seguranca-consenso
cargo run -q -p mod27-aulas --bin aula-cluster-localhost
```

O servidor do módulo já sobe em modo cluster com `--cluster-id`,
`--cluster-peer`, `--cluster-membros` e `--data-dir`. O `ClusterRuntime`
usa `armazem-dist` para quórum, lease e fencing, persiste o diário do Raft em
WAL e aplica comandos confirmados no `Persistente` local. O próximo módulo,
o Módulo 10, acrescenta observabilidade, protocolo administrativo v2, perfil
rápido do WAL e caos sobre essa mesma camada `armazem-service`.

<LessonComplete
    moduleId="rust-advanced-module-9"
    lessonId="6-laboratorio"
/>
