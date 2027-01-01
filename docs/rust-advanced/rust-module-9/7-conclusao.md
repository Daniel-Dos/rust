---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 09

Você saiu de um cluster simulado com quórum e leases para um cluster que
replica um histórico ordenado de operações, elege um líder por termo, confirma
entradas por maioria, compacta o log com snapshot e redistribui chaves com
consistent hashing. O `armazem` ganhou `armazem-cluster`, que reúne essas
peças em código testável e determinístico.

## O que você aprendeu

- **Replicação de máquina de estados:** todos os nós aplicam os mesmos
  comandos na mesma ordem. Cada entrada tem índice, termo e comando;
  `commit_index` marca o que a maioria confirmou e `applied_index` marca o que
  o estado local já executou.
- **Líder e seguidores:** o líder anexa, replica e confirma com maioria; um
  seguidor atrasado recebe as entradas pendentes na sincronização. Sem maioria,
  a entrada fica no log sem commit.
- **Termos e eleição no estilo Raft:** um termo é uma geração de liderança e
  há no máximo um líder por termo. O voto exige termo compatível e log pelo
  menos tão atualizado; termo maior faz o líder antigo renunciar.
- **Segurança do commit:** o log matching garante que entradas iguais em
  índice e termo têm o mesmo prefixo, e o líder só confirma entrada do termo
  atual por maioria. Um candidato desatualizado não vence.
- **Snapshot e compactação:** o snapshot guarda estado, último índice, último
  termo e checksum. O log mantém apenas o sufixo posterior; recuperar é
  carregar o snapshot e reaplicar o sufixo até o commit. Seguidor muito
  atrasado recebe snapshot mais sufixo.
- **Consistent hashing:** `hash % N` remapeia quase tudo quando `N` muda; o
  anel de consistent hashing move apenas a fatia vizinha do ponto novo. Nós
  virtuais melhoram o equilíbrio e suavizam a migração.
- **Operação e testes:** mudar membros exige catch-up e configuração
  coordenada; simulação determinística, verificação de invariantes e loopback
  em `localhost` testam camadas diferentes.
- **Integração no serviço:** no workspace, `ClusterRuntime` e
  `ArmazemReplicado` ligam a máquina de consenso por nó ao servidor em modo
  cluster, com RPC TCP entre processos, diário WAL, quórum, lease e fencing de
  `armazem-dist`.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Qual a diferença entre <code>commit_index</code> e <code>applied_index</code>?</summary>

`commit_index` é o maior índice que a maioria do cluster confirmou; a partir
dele uma entrada não pode mais ser perdida. `applied_index` é o maior índice
que já foi executado na máquina de estados local. O `applied_index` nunca
ultrapassa o `commit_index`; a diferença é o trabalho que o nó ainda precisa
aplicar.

</details>

<details>
<summary>2. Por que um líder sem maioria não pode responder OK para uma escrita?</summary>

Porque a entrada pode desaparecer se o líder cair e outro líder for eleito
sem ela. Sem maioria, a entrada fica apenas no log local sem commit; o cliente
deve receber erro (ou esperar) e a operação só é confirmada quando pelo menos
`QUORUM` nós a tiverem no log.

</details>

<details>
<summary>3. Por que o voto de Raft exige log atualizado do candidato?</summary>

Para impedir que um nó que ficou isolado durante escritas confirmadas ganhe
uma eleição e sobrescreva essas entradas. Se o log do candidato está atrasado
em termo ou índice, os nós que têm o log mais novo recusam o voto e o
candidato não atinge a maioria.

</details>

<details>
<summary>4. O que é a propriedade de log matching?</summary>

Se dois logs contêm uma entrada no mesmo índice com o mesmo termo, então todas
as entradas anteriores nesses dois logs são iguais. O líder garante isso
enviando `prev_indice` e `prev_termo`; o seguidor recusa se não reconhece o
prefixo, o líder recua até encontrar o ponto comum e trunca o sufixo
conflitante.

</details>

<details>
<summary>5. Por que um snapshot não pode cobrir um índice maior que o <code>applied_index</code>?</summary>

Porque o estado copiado só reflete as entradas até o `applied_index`. Se o
snapshot disser que cobre um índice maior, ao recuperar o nó pularemos
operações que nunca foram aplicadas ao estado, perdendo dados. O snapshot
precisa ser uma fotografia consistente no índice aplicado.

</details>

<details>
<summary>6. Quando o líder envia snapshot em vez de entradas para um seguidor?</summary>

Quando o próximo índice que ele precisa enviar (`next_index`) está dentro do
log já compactado, ou seja, é menor ou igual ao último índice do snapshot. O
líder envia o snapshot e depois o sufixo de entradas posterior ao snapshot;
se o seguidor está apenas um pouco atrasado, envia só as entradas.

</details>

<details>
<summary>7. Por que 100 nós virtuais equilibram melhor que 1 nó virtual por máquina?</summary>

Com um único ponto, o intervalo de responsabilidade de cada nó depende da
posição aleatória dos hashes e pode ficar muito desigual. Com vários pontos
virtuais, cada nó possui muitos intervalos pequenos espalhados pelo anel; a
soma tende a ficar próxima de uma divisão justa e adicionar um nó move fatias
pequenas de cada vez.

</details>

<details>
<summary>8. Por que não devemos adicionar um nó vazio como votante?</summary>

Porque um nó sem log e sem estado pode votar em eleições antes de conhecer as
entradas confirmadas, facilitando a escolha de um líder desatualizado ou a
formação de uma maioria que não tem o histórico correto. O nó deve primeiro
sincronizar como aprendiz por snapshot e sufixo e só depois ser promovido.

</details>

<ModuleCertificate
    moduleId="rust-advanced-module-9"
    moduleName="Módulo 09: Sistemas distribuídos II (replicação, consenso e rebalanceamento)"
/>

## O que vem depois

O [Módulo 10](../rust-module-10/index.md) fecha a trilha com observabilidade,
operação e caos: traces e spans com contexto W3C, métricas e histogramas,
cardinalidade, RED/USE, SLO, logs correlacionados, feature flags,
readiness/liveness, teste de carga, runbooks e experimentos de caos. Consulte
também a [ementa completa](../conteudo.md) e a
[estrutura da trilha](../estrutura.md).
