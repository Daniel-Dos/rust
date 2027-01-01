---
sidebar_position: 3
sidebar_label: 3. Snapshot e recuperação
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Snapshot, recuperação e compactação do log

## Objetivo

- explicar por que um log replicado cresce sem limite e quando compactá-lo;
- criar um snapshot com último índice, último termo, estado e checksum;
- recuperar um nó a partir de snapshot mais o sufixo do log;
- escolher entre enviar entradas ou instalar um snapshot para um seguidor
  atrasado.

## Por que compactar o log

<LessonFigure
    name="cargo"
    alt="Ferris ao lado de um log longo, de uma fotografia do estado até um índice e de um log curto com apenas as entradas posteriores ao snapshot."
    caption="O snapshot guarda o estado até um índice; o log só precisa manter o que veio depois."
    size="small"
    align="right"
/>

No Módulo 05 você já usou snapshot para reduzir a leitura do WAL na
inicialização. Em Raft o problema se repete em cada réplica: se o cluster
recebe milhares de escritas por minuto, manter todas as entradas antigas em
memória e em disco cresce para sempre. Além disso, um seguidor que fica
muito tempo fora precisaria receber todo o histórico desde o início para
voltar a participar.

A solução é a mesma ideia do banco de dados, com dois artefatos:

| Artefato | O que é | Guarda | Quando usar |
| --- | --- | --- | --- |
| log | sequência de entradas desde o último snapshot | índice, termo e comando de cada operação | sempre, para replicar comandos novos |
| snapshot | fotografia do estado da máquina de estados | último índice coberto, último termo, estado e checksum | quando o log cresce ou para ajudar um seguidor atrasado |

O snapshot precisa registrar **até qual índice** ele corresponde. Se ele diz
cobrir até o índice 4, o nó não deve reaplicar as entradas 1 a 4 ao reiniciar;
ele carrega o estado do snapshot e aplica apenas o sufixo a partir do índice
5. Esse contrato evita dois erros graves: perder operações (se o snapshot
cobrir menos do que diz) e aplicar operações duas vezes em comandos não
idempotentes (se o snapshot cobrir mais do que deveria).

## O que entra no snapshot e no checksum

O snapshot do laboratório tem quatro partes:

- `ultimo_indice`: índice da última entrada incluída no estado;
- `ultimo_termo`: termo dessa entrada, para preencher a metainformação do log
  ao instalar o snapshot;
- `estado`: cópia ordenada do mapa chave-valor aplicado até aquele índice;
- `checksum`: FNV-1a dos campos e do estado ordenado, para detectar corrupção
  ou inconsistência antes de instalar o snapshot.

O checksum aqui tem o mesmo papel didático do CRC32C do WAL do Módulo 05:
não é assinatura criptográfica, é uma forma barata de perceber que os bytes
do snapshot mudaram. Em produção, você também gravaria o snapshot em arquivo
temporário, chamaria `sync_all`, faria `rename` e sincronizaria o diretório,
como você aprendeu no Módulo 05. A diferença é que agora o snapshot também é
um **comando de replicação**: o líder precisa enviá-lo a um seguidor que ficou
atrasado demais para recuperar todas as entradas uma a uma.

O recorte abaixo é exatamente o `criar_snapshot` do exemplo executável:

```rust showLineNumbers
fn criar_snapshot(&mut self, indice: u64) -> Snapshot {
    assert!(
        indice == self.applied_index,
        "snapshot precisa ser do indice aplicado"
    );
    let snap = Snapshot {
        ultimo_indice: indice,
        ultimo_termo: self
            .entrada(indice)
            .map(|e| e.termo)
            .or_else(|| self.snapshot.as_ref().map(|s| s.ultimo_termo))
            .unwrap_or(0),
        estado: self.estado_maquina.clone(),
        checksum: 0,
    };
    let checksum = checksum_snapshot(&snap);
    let snap = Snapshot { checksum, ..snap };
    self.snapshot = Some(snap.clone());
    self.log.retain(|e| e.indice > indice);
    self.primeiro_indice = indice + 1;
    snap
}
```

Repare no papel de `primeiro_indice`. Depois de compactar em `indice`, a
primeira entrada que pode existir no log é `indice + 1`; entradas anteriores
só existem dentro do snapshot. `anexar` de uma entrada nova continua usando
`ultimo_indice() + 1`, e `entrada(indice)` devolve `None` para índices que já
foram compactados.

## Enviar snapshot ou entradas?

Quando um seguidor volta depois de uma partição longa, o líder precisa
colocá-lo em dia. Cada seguidor lembra qual é o próximo índice que o líder
pretende enviar (`next_index`). A regra prática é:

- se `next_index <= ultimo_indice_do_snapshot`, o líder envia o snapshot e
  depois as entradas posteriores ao snapshot;
- caso contrário, o líder envia as entradas do log a partir de `next_index`.

```mermaid
flowchart TD
    accTitle: Decisao de transferencia para um seguidor atrasado
    accDescr: O lider compara next_index com o ultimo indice do snapshot. Se next_index for menor ou igual ao snapshot, envia o snapshot e o sufixo do log. Se for maior, envia apenas as entradas que faltam. Nos dois casos o seguidor termina com estado e applied_index iguais aos do lider.
    INICIO["Seguidor pede sincronizacao"] --> COMP{"next_index <= snapshot?"}
    COMP -->|"sim"| SNAP["Envia snapshot<br/>ultimo_indice e estado"]
    SNAP --> SUF["Envia sufixo do log<br/>indices > snapshot"]
    COMP -->|"nao"| ENTRADAS["Envia entradas do log<br/>a partir de next_index"]
    SUF --> OK["Seguidor aplica e iguala applied_index"]
    ENTRADAS --> OK
```

A complicação de segurança é que o snapshot tem que ser consistente com o
estado no índice coberto. Por isso o nó só cria snapshot do índice que está
aplicado (ou seja, `ultimo_indice == applied_index`), e só instala um snapshot
se o `commit_index` do líder for pelo menos o índice do snapshot. Se um
snapshot chegar corrompido (checksum inválido) ou com sufixo descontíguo
(primeira entrada do sufixo diferente de `snapshot.ultimo_indice + 1`), a
instalação deve falhar antes de tocar no estado.

## Exemplo executável

O exemplo aplica seis entradas, tira snapshot no índice 4, aplica o sufixo 5
e 6, compacta o log, recupera um nó e coloca um seguidor atrasado em dia com
snapshot mais sufixo:

<InteractiveCodeSnippet
    src="code/mod27/snapshot_recovery.rs"
    allowExecute={true}
    allowEdit={true}
/>

Saída:

```text
antes de aplicar o sufixo: snapshot_indice=4 chaves_no_snapshot=4 log_restante=2
apos aplicar 5 e 6: commit=6 applied=6 primeiro_indice=5 entradas_no_log=2
checksum_valido=true estado_chaves=6
recuperacao: ok=Ok(()) applied=6 snapshot=4 estado_igual=true
seguidor atrasado antes: ultimo_indice=2 applied=2 snapshot=0
seguidor atrasado depois: ultimo_indice=6 applied=6 snapshot=4 estado_igual=true
```

O que observar:

- **Snapshot no índice 4:** o estado tem quatro chaves (`k1` a `k4`) e o
  checksum cobre exatamente esse estado. O log mantém apenas as entradas 5 e
  6; `primeiro_indice` vira 5.
- **Sufixo:** depois de aplicar 5 e 6, o `commit_index` e o `applied_index`
  chegam a 6, mas o log continua com apenas duas entradas. O estado tem seis
  chaves.
- **Recuperação:** o nó reconstruído carrega o estado do snapshot, define
  `applied_index = 4` e aplica o sufixo 5 e 6. O estado final é idêntico ao do
  nó original e `applied_index` volta a 6.
- **Seguidor atrasado:** o seguidor tinha só as entradas 1 e 2 e `applied=2`.
  Ao receber o snapshot 4 mais o sufixo 5 e 6, ele fica com `applied=6` e o
  mesmo estado do líder, sem precisar receber as entradas 1 a 4.
- **Checksum:** `recuperar` compara o checksum antes de substituir o estado e
  devolve `Err("checksum invalido")` se um byte do snapshot mudou. No
  laboratório, `verificar_snapshot` devolve `ErroSnapshot::ChecksumInvalido` e
  `instalar_snapshot` valida checksum, commit e sufixo contíguo antes de tocar
  no nó; o exemplo acima instala um snapshot já consistente para manter o foco
  em índice, sufixo e compactação.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| criar snapshot com índice maior que `applied_index` | snapshot contém estado que ainda não foi aplicado | exigir `indice == applied_index` |
| reaplicar entradas já cobertas pelo snapshot | operação não idempotente pode duplicar efeito | começar o sufixo em `snapshot.ultimo_indice + 1` |
| compactar o log sem atualizar `primeiro_indice` | próxima entrada recebe índice errado | avançar `primeiro_indice` para `indice + 1` |
| instalar snapshot sem validar checksum | estado corrompido se espalha pelo cluster | verificar checksum antes de substituir estado e log |
| enviar entrada por entrada para um nó muito atrasado | recuperação lenta e log já compactado não tem os dados | enviar snapshot quando `next_index <= ultimo_snapshot` |
| snapshot com sufixo descontíguo | `applied_index` e próximo índice não batem | validar que a primeira entrada do sufixo é `snapshot.ultimo_indice + 1` |
| confiar no snapshot como atômico sem `fsync` em produção | queda no meio deixa arquivo parcial | escrever temporário, `sync_all`, `rename` e sincronizar diretório |

## Resumo

- Snapshot guarda estado, último índice, último termo e checksum; o log mantém
  apenas o sufixo posterior ao snapshot.
- Recuperar um nó significa carregar o snapshot e aplicar o sufixo até o
  `commit_index`.
- Seguidor muito atrasado recebe snapshot mais sufixo; seguidor próximo recebe
  apenas entradas do log.
- Validação de checksum, commit e contiguidade evita instalar estado
  inconsistente.

Agora que o cluster replica e recupera bem, falta distribuir as chaves entre
os membros e mudar a configuração sem mover o banco inteiro:
[Consistent hashing e rebalanceamento](./4-consistent-hashing-rebalanceamento.md).

<LessonComplete
    moduleId="rust-advanced-module-9"
    lessonId="3-snapshot-recovery-compactacao"
/>
