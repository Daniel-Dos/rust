---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 08

Você deixou o mundo de um processo só e construiu um cluster simulado e
determinístico: falhas de rede, timeout, retry idempotente, relógios lógicos,
consistência, quórum, leases e fencing. O `armazem` ganhou a crate
`armazem-dist`, que serve de base para a replicação do Módulo 09.

## O que você aprendeu

- **Timeout é suspeita, não prova de morte.** Use `Instant` e deadlines
  propagados para limitar o tempo total; `SystemTime` pode pular com NTP.
- **Retry exige idempotência.** Chave de idempotência no servidor evita
  duplicar efeitos; backoff exponencial com jitter e orçamento evita
  tempestade de retentativas; circuit breaker protege a dependência doente e
  precisa de fallback.
- **Relógios diferentes respondem perguntas diferentes.** `Instant` mede
  intervalo local; Lamport preserva causalidade; HLC combina relógio físico e
  contador lógico sem retroceder em mensagens. Nenhum deles substitui consenso.
- **Consistência é uma propriedade da história.** Linearizabilidade exige
  ordem total compatível com o tempo real; causal preserva happens-before;
  eventual só promete convergência. CAP vale durante partição; PACELC lembra
  da latência também fora dela.
- **Quórum exige interseção.** `W + R > N` faz leitura e escrita se encontrarem
  em pelo menos um nó. `N=3, W=2, R=2` tolera um nó fora; não é consenso para
  escritores concorrentes.
- **Lease precisa de fencing.** Permitir por tempo não impede um líder pausado
  de acordar depois do prazo. O armazenamento valida tokens monotônicos por
  chave e rejeita tokens menores que o maior já visto.
- **Testes distribuídos são determinísticos.** `RelogioManual` + rede
  simulada com fila ordenada + injetor de falhas substituem `sleep`; invariantes
  e cenários reproduzíveis provam o comportamento.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que um timeout não prova que a operação remota falhou?</summary>

Porque a operação pode ter sido aplicada e apenas a resposta ter se perdido,
ou o servidor pode estar lento. O cliente só sabe que o prazo acabou; repetir
sem idempotência pode duplicar o efeito. Use deadline, chave de idempotência e
limites de tentativa.

</details>

<details>
<summary>2. Qual a diferença entre backoff exponencial com e sem jitter?</summary>

Sem jitter, muitos clientes que falharam no mesmo instante repetem no mesmo
instante, criando picos sincronizados. O jitter adiciona variação aleatória ao
atraso, espalhando as retentativas no tempo e reduzindo a carga sobre o serviço
que está se recuperando.

</details>

<details>
<summary>3. O que um relógio de Lamport garante e o que ele não garante?</summary>

Se um evento causou outro (`a → b`), então `L(a) < L(b)`. O contrário não
vale: `L(a) < L(b)` não prova causalidade, e eventos concorrentes podem ter
contadores iguais ou diferentes. Para distinguir concorrência, use vetores de
versão ou outro mecanismo; para ordem total, desempate por id do nó.

</details>

<details>
<summary>4. Como o HLC se comporta quando o relógio de parede atrasa?</summary>

O componente físico fica no máximo entre o físico local e o remoto e nunca
retrocede; quando o relógio de parede cai, o HLC mantém o físico e incrementa
o contador lógico. Assim o timestamp é monotônico para mensagens causais e
continua próximo do relógio de parede.

</details>

<details>
<summary>5. Por que a leitura com <code>W=2, R=1</code> em três nós pode ver um valor antigo?</summary>

Porque `W + R = 3` não é maior que `N = 3`: a leitura pode consultar um nó que
não recebeu a última escrita confirmada. Não há interseção garantida entre o
conjunto de escrita e o de leitura. Para garantir leitura da última escrita,
escolha `W + R > N`.

</details>

<details>
<summary>6. Um lease válido impede dois líderes ao mesmo tempo?</summary>

Não por si só. O relógio pode ter skew, o processo pode pausar e acordar depois
do prazo achando que ainda é líder. O lease reduz a janela, mas a segurança vem
do fencing token: o armazenamento rejeita escritas com token menor que o maior
já visto.

</details>

<details>
<summary>7. Onde o fencing token deve ser validado e por quê?</summary>

No armazenamento/recurso compartilhado, persistido junto da escrita. Se a
validação ficasse no cliente, um líder antigo pausado ou com bug poderia
ignorá-la e sobrescrever o líder novo. O cliente envia o token; o recurso é
quem decide se a geração é atual.

</details>

<details>
<summary>8. Por que <code>loom</code> não substitui uma simulação de rede com falhas?</summary>

Porque `loom` explora entrelaçamentos de operações de memória (atomics, locks)
dentro de um modelo pequeno. Ele não modela partição de rede, atraso de
mensagem, relógio manual, expiração de lease ou duplicação de requisição. São
camadas diferentes: use `loom` para concorrência local e simulação
determinística para o protocolo distribuído.

</details>

<ModuleCertificate
    moduleId="rust-advanced-module-8"
    moduleName="Módulo 08: Sistemas distribuídos I (falhas, tempo e consistência)"
/>

## O que vem depois

O [Módulo 09](../rust-module-9/index.md) transforma o cluster simulado em
replicação de verdade: líder e seguidores, log de replicação, `applied_index`,
snapshot, Raft com termos/eleição/commit e rebalanceamento com consistent
hashing. As primitivas de tempo, quórum, lease e fencing que você acabou de
construir são os blocos de base. Consulte também a
[ementa completa](../conteudo.md) e a
[estrutura da trilha](../estrutura.md).
