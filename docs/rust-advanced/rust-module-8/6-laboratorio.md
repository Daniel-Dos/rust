---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: cluster simulado no `armazem`

<div className="row">
<div className="col">

**Objetivo:** construir um cluster simulado em quatro etapas cumulativas:
transporte e relógio determinísticos, quórum de escrita/leitura, leases com
fencing tokens e injeção de falhas com cenário completo.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco diante de três nós ligados por uma rede simulada com mensagens atrasadas, um relógio manual e um painel com quórum e tokens de fencing."
    caption="Quatro etapas cumulativas: cada uma compila sozinha, acumula os testes da anterior e não usa sleep."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Falhas, timeout, retry e disjuntor](./1-falhas-timeout-retry.md);
- [Relógios, Lamport e HLC](./2-relogios-lamport-hlc.md);
- [Consistência e CAP na prática](./3-consistencia-cap.md);
- [Quórum, leases e fencing](./4-quorum-leases-fencing.md);
- [Injeção de falhas e testes](./5-injecao-falhas-testes.md).

Parta do workspace `armazem` terminado no Módulo 07 e acrescente a crate
`armazem-dist`:

```bash showLineNumbers
cd static/code/mod26/projeto
cargo new --lib armazem/crates/armazem-dist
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
]
resolver = "3"
```

O `armazem-dist` não depende de crate externa: ele expõe `RelogioManual`,
`Lamport`, `Hlc`, `RedeSimulada`, `InjetorFalhas`, `ArmazemQuorum`,
`EmissorLease` e `ArmazemFencing`. O pacote `aulas` passa a se chamar
`mod26-aulas` e traz um binário por exemplo do módulo (`aula-falhas-retry`,
`aula-relogios`, `aula-consistencia`, `aula-quorum-lease`,
`aula-injecao-falhas`).

:::info[Código inicial e solução]
Os arquivos `...-inicial.rs` têm `TODO` e não passam nos testes até você
resolver. As soluções isoladas das etapas 1 a 4 ficam em
`static/code/mod26/lab/`; cada solução usa `#[path]` para reaproveitar a etapa
anterior, então os testes acumulam (4, 9, 14 e 18 testes ao final). O
workspace Cargo pronto está em
[`static/code/mod26/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod26/projeto)
(e espelhado em `lets-rust-codigo/avancado/mod26`).
:::

Nada no laboratório usa `sleep`, `thread::spawn` ou sockets reais. A rede
simulada transporta `Vec<u8>` e a ordem de entrega é sempre
`(entrega_em_ms, seq)`; o relógio só avança quando o teste chama `avancar`.

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-avancado-modulo-8" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Transporte e relógio" default>

  **Objetivo:** criar o ambiente determinístico que será usado por todas as
  etapas: relógio manual e rede com atraso, partição, descarte e duplicação.

  **Tarefas:**

  1. Implemente `RelogioManual` com `agora_ms`, `avancar` e `novo`, sem
     `sleep`.
  2. Em `RedeSimulada`, use uma fila de `Envelope { seq, de, para, payload,
     entrega_em_ms }`; `enviar` calcula `entrega_em_ms = agora + atraso` e
     incrementa `seq`.
  3. Trate partição: se origem ou destino estão em `particionados`, descarte
     a mensagem e incremente `descartadas`.
  4. `descartar_proximas(n)` e `duplicar_proximas(n)` injetam falhas nas
     próximas chamadas de `enviar`; duplicar cria outro envelope com `seq`
     novo e mesmo conteúdo.
  5. `entregar_proximas` retorna os envelopes com `entrega_em_ms <= agora`
     ordenados por `(entrega_em_ms, seq)` e mantém os demais na fila.
  6. Teste atraso, partição nos dois sentidos, descarte/duplicação e ordem
     determinística.

  :::tip[Dica]
  O `seq` precisa ser único mesmo quando duas mensagens são enfileiradas no
  mesmo milissegundo. O desempate por `(entrega_em_ms, seq)` é o que garante
  que a saída do cenário não mude entre execuções. Para descartar, use um
  contador que decrementa a cada envio, não por sorteio; assim o teste continua
  reproduzível.
  :::

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod26/lab/passo-1-transporte-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod26/lab/passo-1-transporte-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod26/lab
  rustc --edition 2024 --test passo-1-transporte-solucao.rs -o /tmp/passo-1
  /tmp/passo-1
  ```

  Saída esperada (resumo):

  ```text
  running 4 tests
  test testes::atraso_so_entrega_depois_do_tempo ... ok
  test testes::descarte_e_duplicacao_sao_deterministicos ... ok
  test testes::ordenacao_por_tempo_e_seq ... ok
  test testes::particao_descarta_nos_dois_sentidos ... ok

  test result: ok. 4 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-2" label="2 · Quórum">

  **Objetivo:** implementar um armazenamento de três nós com escrita por
  quórum (`W=2`), leitura por quórum (`R=2`), versão e idempotência por
  requisição sobre a rede do passo 1.

  **Tarefas:**

  1. Reuse `RedeSimulada` do passo 1 via `#[path]` e defina
     `QUORUM_ESCRITA = 2`, `QUORUM_LEITURA = 2` e `ErroQuorum`.
  2. Cada nó guarda `BTreeMap<String, VersaoValor>` com `versao` e `valor`.
  3. Em `escrever(rede, chave, valor, idem)`, devolva a versão em cache se o
     `idem` já foi confirmado; senão gere `versao = proxima_versao + 1`,
     envie `PUT|idem|versao|chave|valor` aos três nós e conte as respostas
     `OK|versao`.
  4. Confirme só com `acks >= QUORUM_ESCRITA`; nesse caso avance
     `proxima_versao` e registre o `idem`. Se faltar quórum, devolva
     `Indisponivel` sem consumir versão.
  5. Em `ler(rede, chave)`, envie `GET|chave`, exija pelo menos
     `QUORUM_LEITURA` respostas e escolha a maior versão entre os `VALOR|...`;
     `AUSENTE` é uma resposta válida de nó vivo.
  6. Teste quórum normal, um nó fora, dois nós fora, idempotência e leitura
     com réplica atrasada depois de curar a partição.

  :::tip[Dica]
  O cliente é modelado como o nó `CLIENTE` (`NOS = 3`) e os nós respondem
  pela mesma rede simulada. Assim a partição derruba tanto o pedido quanto a
  resposta: se o nó está particionado, nenhum dos dois lados chega. O `idem`
  fica no cliente e a versão da chave no mapa de cada nó; um `PUT` repetido
  com a mesma versão não deve incrementar `aplicacoes`.
  :::

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod26/lab/passo-2-quorum-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod26/lab/passo-2-quorum-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod26/lab
  rustc --edition 2024 --test passo-2-quorum-solucao.rs -o /tmp/passo-2
  /tmp/passo-2
  ```

  Saída esperada: 9 testes passando (os 4 do passo 1 e os 5 do passo 2),
  incluindo `escrita_e_leitura_usam_quorum`,
  `um_no_fora_ainda_permite_quorum`,
  `dois_nos_fora_rejeitam_escrita_e_leitura`,
  `idempotencia_nao_reaplica_a_mesma_escrita` e
  `leitura_pega_a_maior_versao_entre_as_respostas`.

  </TabItem>

  <TabItem value="passo-3" label="3 · Leases e fencing">

  **Objetivo:** adicionar leases com expiração e renovação, e um armazenamento
  que rejeita escritas de líderes antigos usando fencing tokens monotônicos.

  **Tarefas:**

  1. Reuse o quórum do passo 2 via `#[path]`.
  2. `EmissorLease` começa com próximo token `1`; `conceder(dono, agora,
     duracao)` devolve `LeaseAtiva` enquanto o lease atual não expirou, senão
     cria um lease com o próximo token e o incrementa.
  3. `renovar(token, agora, duracao)` exige o token atual, falha com
     `Expirada` depois do prazo e mantém o mesmo token ao estender o prazo.
  4. `ArmazemFencing` guarda o maior token por chave. `escrever` rejeita
     `token < ultimo_token` com `TokenObsoleto`, repassa ao quórum e atualiza
     o token só quando a escrita foi confirmada.
  5. Teste bloqueio de novo líder enquanto o lease está ativo, expiração,
     renovação, fencing rejeitando líder antigo, falha de quórum sem avançar
     token e repetição com o mesmo token do líder atual.

  :::tip[Dica]
  O emissor não precisa saber quantos nós existem: ele só controla tempo e
  tokens. O fencing é responsabilidade do armazenamento: se a checagem ficasse
  no cliente, um líder pausado poderia ignorá-la. No teste do cenário, avance
  o relógio da rede (`rede.avancar(100)`) para expirar o lease antes de pedir
  o próximo; não use `sleep`.
  :::

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod26/lab/passo-3-leases-fencing-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod26/lab/passo-3-leases-fencing-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod26/lab
  rustc --edition 2024 --test passo-3-leases-fencing-solucao.rs -o /tmp/passo-3
  /tmp/passo-3
  ```

  Saída esperada: 14 testes passando (os 9 anteriores e os 5 novos),
  incluindo `lease_ativo_bloqueia_novo_lider_e_expira`,
  `renovacao_mantem_token_e_estende_prazo`,
  `fencing_rejeita_escrita_do_lider_antigo` e
  `fencing_exige_quorum_e_nao_avanca_token_em_falha`.

  </TabItem>

  <TabItem value="passo-4" label="4 · Injeção de falhas">

  **Objetivo:** encapsular falhas em um injetor declarativo e rodar um
  cenário completo com partição, duplicação, expiração de lease, fencing,
  falha de quórum, retry idempotente e determinismo.

  **Tarefas:**

  1. Reuse o passo 3 via `#[path]`.
  2. `InjetorFalhas` guarda listas de nós particionados, descarte, duplicação
     e atraso; `aplicar(rede)` configura a rede antes do passo do cenário.
  3. `executar_cenario` deve:
     - conceder lease ao líder 1 e escrever com o nó 2 particionado;
     - duplicar uma requisição e verificar que a versão não é reaplicada;
     - avançar o relógio para o lease expirar e conceder lease ao líder 2;
     - rejeitar a escrita atrasada do líder 1 com `TokenObsoleto`;
     - particionar dois nós, falhar a escrita com `SemQuorum`, curar e
       repetir com o mesmo `idem`;
     - avançar o relógio até o lease do líder 2 expirar e conceder token 3
       ao líder 3;
     - devolver `ResultadoCenario` com linhas, valor final, aplicações,
       flags de rejeição e tokens.
  4. Teste determinismo (duas execuções iguais), efeito do injetor, retry
     idempotente após falha temporária e quórum com um nó fora.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod26/lab/passo-4-injecao-falhas-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod26/lab/passo-4-injecao-falhas-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod26/lab
  rustc --edition 2024 --test passo-4-injecao-falhas-solucao.rs -o /tmp/passo-4
  /tmp/passo-4
  ```

  Saída esperada: 18 testes passando (os 14 anteriores e os 4 novos),
  incluindo `cenario_completo_e_deterministico`,
  `injetor_configura_particao_descarte_duplicacao_e_atraso`,
  `falha_temporaria_e_retry_idempotente_nao_duplica_versao` e
  `quorum_exige_maioria_e_aceita_um_no_fora`.

  </TabItem>
</Tabs>

## Integração no workspace

As etapas isoladas usam `rustc --test`; no workspace, o mesmo desenho vira os
módulos do `armazem-dist`:

```text
armazem/crates/armazem-dist/src/
├── relogio.rs   # RelogioManual, Lamport, Hlc
├── rede.rs      # RedeSimulada, Envelope, InjetorFalhas
├── quorum.rs    # ArmazemQuorum, versão e idempotência
├── lease.rs     # EmissorLease, ArmazemFencing
└── lib.rs       # reexporta a API pública
```

Os exemplos das aulas ficam em `aulas/exemplos/` e podem ser executados pelo
Cargo:

```bash showLineNumbers
cd static/code/mod26/projeto
cargo test -p armazem-dist
cargo run -q -p mod26-aulas --bin aula-falhas-retry
cargo run -q -p mod26-aulas --bin aula-relogios
cargo run -q -p mod26-aulas --bin aula-consistencia
cargo run -q -p mod26-aulas --bin aula-quorum-lease
cargo run -q -p mod26-aulas --bin aula-injecao-falhas
```

O `armazem-dist` é a base de coordenação que o Módulo 09 consome de fato no
workspace. No `mod27/projeto`, `armazem-cluster` depende de `armazem-dist`:
`RedeSimulada` testa a entrega de mensagens de consenso, `QUORUM_ESCRITA`
define a maioria e o `ClusterRuntime` do `armazem-service` usa `EmissorLease`
e fencing token no líder real. Assim o que você implementou aqui deixa de ser
um exemplo isolado e vira o núcleo de coordenação do `armazem` em cluster.

<LessonComplete
    moduleId="rust-advanced-module-8"
    lessonId="6-laboratorio"
/>
