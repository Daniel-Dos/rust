---
sidebar_position: 2
sidebar_label: '2. Raft: eleição e commit'
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Raft: termos, eleição, commit e segurança

## Objetivo

- explicar os papéis de seguidor, candidato e líder e o que é um termo;
- conduzir uma eleição com `RequestVote` e só vencer com maioria e log
  atualizado;
- entender a regra de commit por maioria e por que ela preserva entradas já
  confirmadas;
- reconhecer um candidato desatualizado e um líder antigo que precisa
  renunciar.

## Papéis, termos e eleição

<LessonFigure
    name="seguranca"
    alt="Ferris coordenando três nós com cédulas de voto e um relógio de eleição, mostrando um candidato pedindo votos e se tornando líder de um termo."
    caption="Um termo é uma geração de liderança; em cada termo existe no máximo um líder."
    size="small"
    align="right"
/>

Raft organiza o tempo em **termos**, números inteiros crescentes. Cada termo
começa com uma eleição e, se um líder for escolhido, continua com a
replicação normal. Se a eleição não tiver maioria, o termo termina sem líder e
outro termo começa. Termos são a defesa contra líderes antigos: toda mensagem
carrega o termo do remetente e um nó com termo maior faz o outro renunciar.

Os três papéis são:

| Papel | O que é | O que faz no termo atual |
| --- | --- | --- |
| seguidor | nó passivo | responde a líder e a candidatos; vota no máximo uma vez por termo |
| candidato | nó que iniciou uma eleição | incrementa o termo, vota em si e pede votos aos outros |
| líder | candidato que obteve maioria | aceita comandos, replica o log e confirma entradas |

Na prática, um seguidor espera um tempo aleatório de eleição (por exemplo,
entre 150 e 300 ms). Se não receber batimento cardíaco do líder nesse
intervalo, ele inicia uma eleição. O jitter no timeout é importante: se todos
os seguidores dessem timeout no mesmo instante, eles poderiam dividir votos e
repetir eleições indefinidamente. No laboratório, o tempo é controlado e a
eleição é disparada explicitamente para o teste ser determinístico.

### O pedido de voto

O candidato incrementa `termo_atual`, vota em si mesmo e envia `RequestVote`
para os outros nós. O pedido contém o termo do candidato e o último índice e
termo do log dele. O destinatário só concede o voto se:

1. o termo do candidato não for menor que o seu;
2. ainda não tiver votado em outro candidato neste termo (ou já tiver votado
   nele);
3. o log do candidato estiver **pelo menos tão atualizado** quanto o seu: o
   último termo do candidato é maior, ou é igual e o último índice é maior ou
   igual.

A regra 3 é uma das propriedades de segurança. Se um candidato ficou isolado
enquanto o cluster confirmou entradas novas, o log dele está atrasado; os
nós que têm o log mais atualizado recusam o voto. Assim um nó que não possui
as entradas confirmadas não consegue se tornar líder e sobrescrevê-las.

```rust showLineNumbers
let atualizado = ultimo_termo_candidato > meu_ultimo_termo
    || (ultimo_termo_candidato == meu_ultimo_termo
        && ultimo_indice_candidato >= meu_ultimo_indice);
let pode_votar = votou_para.is_none() || votou_para == Some(candidato);
if pode_votar && atualizado {
    votou_para = Some(candidato);
    true
} else {
    false
}
```

## Log matching e commit

A segunda regra central é o **log matching**: se dois nós têm uma entrada em
um mesmo índice com o mesmo termo, então todos os índices anteriores são
iguais nos dois logs. O líder garante isso enviando, em cada `AppendEntries`,
as entradas a partir de um `prev_indice` e `prev_termo`. Se o seguidor não
tem a entrada anterior no termo esperado, ele recusa o pedido e o líder
diminui o próximo índice até achar o ponto de sincronização. Quando encontra,
o seguidor trunca qualquer sufixo conflitante e copia as entradas novas.

O líder confirma uma entrada quando ela está presente na maioria dos nós e
foi criada no termo atual. Confirmar uma entrada do termo atual também torna
confirmadas as entradas anteriores do mesmo log, mesmo que elas tenham sido
criadas em termos antigos. A regra "só confirma entrada do termo atual" evita
que um líder recém-eleito confirme uma entrada antiga que talvez não esteja
em todos os lugares, enquanto ainda está aprendendo quais entradas já existem.

```mermaid
sequenceDiagram
    accTitle: Eleicao e replicacao em um termo
    accDescr: Um seguidor inicia eleicao e vira candidato do termo 2. De dois votos ele se torna lider, envia AppendEntries para os seguidores e recebe confirmacoes. Com a maioria respondendo, o lider avanca o commit e propaga o commit_index.
    participant S1 as Seguidor 1
    participant S2 as Seguidor 2
    participant S3 as Seguidor 3
    S1->>S1: timeout de eleicao
    S1->>S2: RequestVote(termo=2, ultimo_log)
    S1->>S3: RequestVote(termo=2, ultimo_log)
    S2-->>S1: voto concedido
    S3-->>S1: voto concedido
    Note over S1: 2 de 3 votos: lider do termo 2
    S1->>S2: AppendEntries(termo=2, entradas)
    S1->>S3: AppendEntries(termo=2, entradas)
    S2-->>S1: OK
    S3-->>S1: OK
    Note over S1: maioria respondeu: commit_index avanca
```

## Exemplo executável

O exemplo simula uma eleição, uma escrita, a partição do líder, um novo líder
em termo maior, um candidato desatualizado que não vence e a sincronização
final:

<InteractiveCodeSnippet
    src="code/mod27/raft_eleicao.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
eleicao inicial: Some((1, 1))
replicado a em indice=1: no=1 termo=1 estado=Lider log=1 commit=1 applied=1 estado_maquina={"a": "1"}
particao do lider 1: novo lider=Some((2, 2))
replicado b em indice=2: no=2 termo=2 estado=Lider log=2 commit=2 applied=2 estado_maquina={"a": "1", "b": "2"}
no 1 isolado: no=1 termo=1 estado=Lider log=1 commit=1 applied=1 estado_maquina={"a": "1"}
candidato desatualizado no 1: lider_atual=Some((2, 2)) log_no1=1
novo termo no no 0: Some((3, 0))
no 1 reaproveitado: no=1 termo=3 estado=Seguidor log=2 commit=2 applied=2 estado_maquina={"a": "1", "b": "2"}
seguranca: lider_unico_por_termo=true estado_convergido=true eleitos=[(1, 1), (2, 2), (3, 0)]
```

O que observar:

- **Eleição inicial:** o nó 1 pede votos aos nós 0 e 2 no termo 1, obtém
  maioria e vira líder. Todos os votos ficam registrados com o termo.
- **Escrita replicada:** o líder anexa a entrada de índice 1 no termo 1,
  replica e confirma com maioria. Todos aplicam `a=1`.
- **Partição do líder:** o nó 1 é separado; os nós 0 e 2 continuam se
  comunicando. O nó 2 inicia eleição no termo 2, recebe o voto do nó 0 e vira
  líder. Ele replica `b=2` para o nó 0 e confirma com a maioria formada por 0
  e 2.
- **Líder antigo isolado:** o nó 1 ainda se acha líder no termo 1, com log
  até o índice 1. Ele não tem como confirmar nada porque está sozinho.
- **Candidato desatualizado:** quando a partição é curada, o nó 1 tenta uma
  eleição no termo 2, mas seu log está atrasado (termo 1, índice 1) em relação
  aos nós 0 e 2 (termo 2, índice 2). Eles recusam o voto; ele não assume.
- **Renúncia e novo termo:** o nó 0 inicia eleição no termo 3, recebe votos,
  vira líder e sincroniza o nó 1. O nó 2, que era líder do termo 2, renuncia
  ao ver um termo maior. O nó 1 trunca seu log antigo, copia as entradas que
  faltavam e aplica `b=2`.
- **Segurança:** o histórico de líderes eleitos tem no máximo um líder por
  termo e todos os nós terminam com o mesmo estado aplicado.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| deixar qualquer candidato vencer, mesmo com log atrasado | entrada confirmada pode ser sobrescrita | exigir log pelo menos tão atualizado na votação |
| ignorar o termo nas mensagens | dois líderes agem ao mesmo tempo | toda RPC leva termo; termo maior faz renunciar |
| permitir dois votos no mesmo termo | dois candidatos podem se achar líderes | votar no máximo uma vez por termo |
| não usar timeout aleatório na vida real | eleições empatam repetidamente | jitter no timeout de eleição |
| confirmar entrada antiga sem regra de termo | líder novo pode confirmar algo que não está replicado | só confirmar entrada do termo atual por maioria |
| líder antigo continuar aceitando escrita após partição | cliente recebe resposta que será descartada | líder sem maioria retorna erro e não confirma |
| não truncar sufixo conflitante no seguidor | logs divergem para sempre | log matching com `prev_indice`/`prev_termo` e truncamento |

## Resumo

- Raft divide o tempo em termos e usa três papéis: seguidor, candidato e
  líder; há no máximo um líder por termo.
- O voto exige termo compatível e log pelo menos tão atualizado; isso impede
  que um nó atrasado sobrescreva entradas confirmadas.
- O líder replica entradas com índice e termo, confirma por maioria e propaga
  `commit_index`; seguidores aplicam até esse índice.
- O exemplo mostra eleição, partição, candidato desatualizado, renúncia e
  convergência com segurança verificada.

O log cresce a cada escrita. Na próxima aula você vai compactá-lo com snapshot
sem perder a capacidade de recuperar um nó:
[Snapshot, recuperação e compactação](./3-snapshot-recovery-compactacao.md).

<LessonComplete
    moduleId="rust-advanced-module-9"
    lessonId="2-raft-eleicao-termos-commit"
/>
