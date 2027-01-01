---
sidebar_position: 4
sidebar_label: 4. Readiness, liveness e degradação
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Readiness, liveness, degradação, carga e runbooks

## Objetivo

- distinguir liveness, readiness, startup e encerramento gracioso;
- modelar modos de degradação sem confundir falha de dependência opcional com
  indisponibilidade total;
- aplicar limite de carga e recusar requisições com motivos claros;
- escrever um runbook curto e acionável para cada modo de falha.

## Sinais de saúde não são a mesma coisa

<LessonFigure
    name="seguranca"
    alt="Ferris diante de um painel com dois semáforos, um de liveness e outro de readiness, e uma chave de drenagem que fecha a entrada de novas requisições."
    caption="Liveness pergunta se o processo está vivo; readiness pergunta se pode receber tráfego; drenagem pergunta se está seguro encerrar."
    size="small"
    align="right"
/>

No Módulo 01 a CLI já tinha prontidão e encerramento gracioso. Em produção, o
orquestrador usa sinais HTTP ou comandos para decidir o que fazer com a
instância. Se os sinais forem confundidos, acontecem dois tipos de acidente:

- **liveness falhando por dependência externa** faz o orquestrador reiniciar
  um processo saudável só porque o banco está lento;
- **readiness sempre verde** manda tráfego para um nó que perdeu a dependência
  obrigatória ou está drenando.

| Sinal | Pergunta que responde | O que deve verificar | O que não deve verificar |
| --- | --- | --- | --- |
| liveness | o processo está vivo e fazendo progresso? | laço interno, threads, ausência de deadlock local | banco, cache, API externa |
| readiness | pode receber tráfego agora? | estado pronto, dependências obrigatórias, drenagem | saúde detalhada de dependência opcional |
| startup | terminou de inicializar? | migrações, carregamento de snapshot, aquecimento | tráfego normal depois de pronto |
| shutdown | está drenando com segurança? | requisições em voo, filas, conexões, prazos | reinício automático imediato |

No laboratório, o `Servico` começa em `Iniciando` com `liveness=true` e
`readiness=false`. Só depois de `iniciar()` ele fica `Pronto`. Quando a
drenagem começa, o estado vira `Drenando`, a readiness cai para `false`, mas a
liveness continua `true` até `finalizar()` com zero requisições em voo. Esse
detalhe é o que permite o orquestrador tirar o nó do balanceador antes de
derrubar o processo.

## Modos de degradação

Degradar é reduzir funcionalidade para continuar atendendo o que é essencial.
Um sistema maduro define quais dependências são obrigatórias e quais são
opcionais, e o que fazer quando cada uma falha:

| Modo | Quando entra | Leitura | Escrita | Exemplo no `armazem` |
| --- | --- | --- | --- | --- |
| Normal | tudo saudável | atende | atende | operação comum |
| Degradado | dependência opcional fora | atende | atende | cache fora, vai ao storage |
| Somente leitura | escrita bloqueada ou risco de divergência | atende | recusa | migração de shard ou storage principal em manutenção |
| Indisponível | dependência obrigatória fora ou drenagem | recusa | recusa | storage fora, processo terminando |

O modo `SomenteLeitura` não é falha total: ele ainda responde leituras que
podem ser atendidas pelo estado local ou réplica, e recusa escritas com um
motivo explícito para o cliente decidir tentar depois. `Indisponivel` é o
último recurso quando nem leitura segura é possível. A transição entre modos
tem que ser observável: registre o modo atual, o motivo e a mudança em log ou
métrica; caso contrário, ninguém sabe por que o serviço recusa escritas.

## Carga, sobrecarga e drenagem

Capacidade finita significa que, em algum ponto, aceitar mais requisições piora
o serviço para todos. Um limite de concorrência (em voo) e uma política de
recusa explícita protegem o processo:

```rust showLineNumbers
if self.em_voo >= self.capacidade {
    return Err(Motivo::Sobrecarga);
}
match (self.modo, operacao) {
    (Modo::Indisponivel, _) => Err(Motivo::Indisponivel),
    (Modo::SomenteLeitura, Operacao::Escrita) => Err(Motivo::SomenteLeitura),
    _ => Ok(()),
}
```

Recusar não é vazamento de detalhe: é parte do contrato. O cliente precisa
saber se deve tentar mais tarde (`Sobrecarga`), se a operação não é permitida
naquele modo (`SomenteLeitura`) ou se o serviço está encerrando (`Drenando`).
Na borda HTTP, isso costuma virar `503` ou `429` com `Retry-After` e uma
mensagem sem stack trace; na CLI, um código de saída não zero e uma mensagem
objetiva.

```mermaid
stateDiagram-v2
    accTitle: Ciclo de vida e modos de um servico
    accDescr: O servico comeca Iniciando, com liveness verdadeira e readiness falsa. Depois de iniciar fica Pronto. Pode ir para degradado ou somente leitura e voltar ao normal. Ao iniciar drenagem vai para Drenando, recusando novos pedidos enquanto conclui os em voo; quando chega a zero finaliza em Encerrado.
    [*] --> Iniciando
    Iniciando --> Pronto: iniciar com dependencias obrigatorias
    Pronto --> Pronto: Normal ou Degradado
    Pronto --> SomenteLeitura: degradar escrita
    SomenteLeitura --> Pronto: normalizar
    Pronto --> Drenando: iniciar drenagem
    Drenando --> Encerrado: em_voo == 0
```

## Runbooks: transformar alerta em ação

Um alerta sem runbook transfere o problema para quem está de plantão. Um bom
runbook é curto, verifica o sintoma antes de agir e inclui como confirmar que
a ação funcionou:

1. **Sintoma e impacto:** o que o SLO ou o alerta está dizendo, qual cliente
   afetado.
2. **Verificação inicial:** quais painéis, métricas, logs e traces olhar,
   com consulta ou comando prontos.
3. **Ações seguras:** kill switch de feature flag, degradar para leitura,
   aumentar timeout de forma controlada, escalar réplicas ou reverter deploy.
4. **Não fazer:** ações que pioram a situação, como reiniciar todos os nós ao
   mesmo tempo ou apagar o WAL.
5. **Critério de recuperação:** burn rate voltando ao normal, erros zerados,
   fila drenada, readiness verde.
6. **Comunicação:** quem avisar, com qual frequência e por qual canal.

| Modo de emergência | Sinal que dispara | Ação inicial do runbook |
| --- | --- | --- |
| latência alta | p95 acima do SLO ou burn rate de latência | verificar fila e dependência; ativar cache/fallback se houver |
| erro alto | burn rate de disponibilidade acima do limite | verificar último deploy e flags; kill switch se suspeito |
| storage obrigatório fora | readiness vermelho e `Indisponivel` | investigar I/O e disco; não reiniciar em massa |
| sobrecarga | `Sobrecarga` e fila crescente | limitar entrada, escalar horizontalmente se possível |
| vazamento de memória | memória crescente sem tráfego | coletar perfil, drenar nó e reiniciar um por vez |

## Exemplo executável

O exemplo percorre as transições do `Servico`: inicialização, falha de cache,
falha de storage, recuperação, modo somente leitura, sobrecarga, drenagem e
encerramento:

<InteractiveCodeSnippet
    src="code/mod28/operacao_estado.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
inicial: estado=Iniciando liveness=true readiness=false modo=Normal
iniciar=true estado=Pronto readiness=true
cache fora: modo=Degradado readiness=true leitura=Ok(()) escrita=Ok(())
storage fora: modo=Indisponivel readiness=false leitura=Err(Indisponivel) escrita=Err(Indisponivel)
recuperado: modo=Normal readiness=true escrita=Ok(())
somente leitura: modo=SomenteLeitura leitura=Ok(()) escrita=Err(SomenteLeitura)
carga cheia: leitura=Err(Sobrecarga) escrita=Err(Sobrecarga)
drenando: estado=Drenando liveness=true readiness=false pedido=Err(Drenando)
finalizar com trabalho em voo=false
finalizar apos drenar=true estado=Encerrado liveness=false readiness=false pedido=Err(Encerrado)
```

O que observar:

- **Iniciando x Pronto:** antes de `iniciar`, `liveness=true` e
  `readiness=false`. O processo está vivo, mas ainda não deve receber
  tráfego.
- **Cache fora:** dependência opcional gera `Degradado`, mas a readiness
  continua `true` e leitura/escrita funcionam. O serviço não foi derrubado por
  um componente que só acelera.
- **Storage fora:** dependência obrigatória gera `Indisponivel` e readiness
  `false`; leitura e escrita são recusadas com motivo explícito.
- **Somente leitura:** leitura continua `Ok`, escrita retorna
  `Err(SomenteLeitura)`. É uma degradação planejada, não uma queda total.
- **Carga cheia:** com `em_voo == capacidade`, novas requisições recebem
  `Sobrecarga`. O serviço não aceita trabalho que não consegue concluir.
- **Drenagem:** o estado vira `Drenando`, readiness cai, liveness permanece
  `true` e novos pedidos recebem `Drenando`. `finalizar()` só retorna `true`
  quando `em_voo` chega a zero; depois o processo está `Encerrado` e a
  liveness fica `false`.
- **Depois de encerrado:** qualquer pedido recebe `Encerrado`, não
  `Indisponivel`; o motivo é diferente e ajuda o cliente a entender o que
  aconteceu.

## Integração no `armazem-service`

A máquina de estados vira o contrato de saúde do serviço real. O `Servico`
responde `saude` e `pronto` na CLI e `HEALTH`/`READY` no protocolo v2; o
servidor usa essa decisão para recusar escrita ou leitura com códigos
específicos.

```rust showLineNumbers
assert!(servico.readiness());
servico.degradar_somente_leitura();
let erro = servico.inserir(chave, valor);
assert!(erro.is_err());
servico.normalizar();
servico.drenar();
assert!(!servico.readiness());
```

No modo cluster, o health inclui `cluster_id`, `lider` e `termo`. O servidor
drena requisições em voo no shutdown e o `ErroArmazem` distingue
`Indisponivel`, `SomenteLeitura`, `Sobrecarga`, `Drenando` e `Encerrado`, que
o protocolo v2 traduz para códigos de erro distintos.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| liveness consulta banco ou cache | falha externa reinicia processo saudável | liveness local; readiness verifica dependência obrigatória |
| readiness sempre verdadeira | tráfego vai para nó sem dependência ou drenando | readiness falsa em `Iniciando`, `Drenando` e dependência obrigatória fora |
| derrubar processo com requisições em voo | cliente perde respostas e estado fica inconsistente | drenar aceitação, aguardar em voo e finalizar com prazo |
| dependência opcional derruba tudo | perda de disponibilidade sem necessidade | modo `Degradado` com fallback para storage |
| aceitar carga sem limite | fila cresce, timeout em cascata e memória esgota | capacidade em voo e recusa `Sobrecarga` |
| alerta sem runbook | plantonista improvisa e agrava incidente | runbook curto com sintoma, verificação, ação e critério de recuperação |
| confundir modo com detalhe interno | cliente não sabe se tenta depois | contrato de erro com motivos distintos e mensagem clara |

## Resumo

- Liveness é local; readiness depende do estado pronto e das dependências
  obrigatórias; shutdown é drenagem controlada.
- Dependência opcional leva a modo degradado; dependência obrigatória fora
  leva a indisponível; escrita bloqueada pode virar somente leitura.
- Capacidade limitada com recusa explícita protege o serviço e dá ao cliente
  um motivo acionável.
- Runbook transforma alerta em passos verificáveis e critério de recuperação.

Com o serviço observável e controlável, falta testar se as suposições
continuam verdadeiras quando algo falha de propósito. A última aula trata de
caos, carga, SLO e operação de incidentes:
[Caos, carga, SLO e operação de incidentes](./5-caos-carga-slo-incidentes.md).

<LessonComplete
    moduleId="rust-advanced-module-10"
    lessonId="4-operacao-readiness-carga-runbooks"
/>
