---
sidebar_position: 5
sidebar_label: 5. Injeção de falhas e testes
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Injeção de falhas e testes determinísticos

## Objetivo

- explicar por que `sleep` e retry real são péssimas ferramentas para testar
  sistemas distribuídos;
- construir um ambiente simulado com relógio manual, rede controlada e
  injeção de falhas;
- distinguir teste de unidade, teste de contrato e teste de história
  (invariantes/propriedades);
- separar o escopo do `loom` (memória concorrente) do escopo de simulação
  distribuída.

## Por que `sleep` não é um teste de falha

<LessonFigure
    name="lab"
    alt="Ferris em um laboratório diante de uma rede simulada com nós, mensagens atrasadas, uma partição e um relógio manual, anotando invariantes em um caderno."
    caption="Um teste distribuído bom controla tempo e mensagens: ele não espera a falha aparecer por acaso."
    size="small"
    align="right"
/>

No Módulo 02, os testes de concorrência usaram `Barrier`, estresse e `loom`;
no Módulo 05, um disco simulado separou cache de persistido para injetar queda
entre `write` e `fsync`. Sistemas distribuídos pedem a mesma disciplina em
outra escala. Um teste que faz `thread::sleep(Duration::from_secs(2))` para
"dar tempo de a mensagem chegar" tem três problemas:

1. é lento e pode ficar ainda mais lento em CI carregada;
2. pode falhar de forma intermitente quando a máquina está rápida ou lenta
   demais;
3. **não controla qual mensagem atrasou, qual foi descartada ou se houve
   partição**: ele só torce para o pior entrelaçamento aparecer.

A alternativa é uma **simulação determinística**: o tempo é um contador, a
rede é uma fila de envelopes com `(entrega_em, seq)` e as falhas são regras
explícitas aplicadas antes de cada operação. Rodar o mesmo cenário duas vezes
produz exatamente a mesma saída e o mesmo resultado.

## As peças do simulador

O simulador tem cinco responsabilidades bem separadas; a tabela mostra o que
cada peça controla no nosso laboratório:

| Peça | O que controla | Como a simulação faz |
| --- | --- | --- |
| relógio | prazos, timeout, expiração de lease | `RelogioManual::avancar`; `agora_ms` explícito |
| rede | ordem, atraso, partição, perda, duplicação | fila ordenada por `(entrega_em_ms, seq)` e regras antes do envio |
| falhas | quando um nó cai ou uma mensagem some | `InjetorFalhas` aplicado antes de cada passo |
| estado observável | invariantes e histórico | cenário devolve `ResultadoCenario` e verifica valores/versões |
| repetibilidade | reprodução de um bug | sequência fixa de eventos (e semente fixa se houver RNG); sem tempo real |

Um injetor de falhas declarativo deixa o cenário legível:

```rust showLineNumbers
let mut rede = RedeSimulada::nova();
InjetorFalhas::novo()
    .particionar_no(2)
    .descartar(1)
    .duplicar(1)
    .atraso(50)
    .aplicar(&mut rede);
rede.avancar(50);
let entregues = rede.entregar_proximas();
```

Esse trecho mostra a diferença de mentalidade: em vez de dormir 50 ms, você
**avança o relógio em 50 ms** e pede as mensagens que venceram. Em vez de
"provavelmente uma mensagem se perdeu", você diz exatamente quantas descartar
e em que ponto do cenário.

## O que testar (e o que cada teste prova)

- **Contrato de operação:** uma escrita com quórum confirmada é lida de volta
  com a maior versão; um nó particionado não recebe nem envia; retry com o
  mesmo `idem` devolve a mesma versão e não reaplica.
- **Invariantes de segurança:** nunca existe escrita confirmada por minoria
  (`acks >= W`), token de fencing menor que o último nunca é aceito, lease
  expirado não é renovado, nenhum líder novo recebe token menor que o anterior.
- **Propriedades de convergência:** depois que a partição é curada e todas as
  mensagens pendentes são entregues, réplicas terminam com o mesmo valor; uma
  história de operações é linearizável quando o quórum confirma e não é quando
  uma leitura salta o quórum.
- **Determinismo:** rodar o cenário duas vezes produz o mesmo `ResultadoCenario`
  (mesmas linhas, mesmas versões, mesmas contagens). Se falhar, o problema é
  lógico, não "flaky".

`loom` continua útil para o que ele faz: explorar entrelaçamentos de memória
dentro de um processo pequeno (`Atomic*`, `Mutex`, `Arc`). Ele **não** simula
uma partição de rede, um relógio quebrado ou um lease expirado; para isso a
simulação distribuída acima é a ferramenta adequada. Use os dois em camadas
diferentes em vez de tentar resolver um com o outro.

## Exemplo executável

O exemplo roda um cenário determinístico com partição de um nó, requisição
duplicada, lease expirado, escrita do líder antigo rejeitada por fencing e
partição de dois nós. No fim, compara duas execuções:

<InteractiveCodeSnippet
    src="code/mod26/injecao_falhas.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
escrita na particao: acks=[(0, Ok(1)), (1, Ok(1))]
retry com mesmo idem: respostas=[(1, Ok(1)), (1, Ok(1))] versoes=(1,1)
escrita nova: versao=2 valor="novo"
mensagem atrasada do lider antigo: [(0, Err("token obsoleto: recebido=1 atual=2")), (1, Err("token obsoleto: recebido=1 atual=2")), (2, Err("token obsoleto: recebido=1 atual=2"))]
estado final: n0=(2, "novo") n1=(2, "novo") n2=(2, "novo") descartadas=3 entregues=10
deterministico=true
deadline: antes=false depois=true
```

Leitura da saída:

- **Partição de um nó:** apenas os nós 0 e 1 aplicam a escrita, e ainda assim
  o quórum de 2 é atingido. O nó 2 fica fora da primeira rodada, e depois é
  curado.
- **Duplicação e idempotência:** a retry envia a mesma chave `idem-1`; o nó 1
  aparece duas vezes nas respostas (uma entrega duplicada), mas a versão
  aplicada continua `1`. A operação não foi reaplicada.
- **Fencing:** a escrita nova usa token `2` e a mensagem atrasada do líder
  antigo chega com token `1`. Todos os nós rejeitam com token obsoleto; o valor
  final é `"novo"` e todos os nós convergiram para a versão `2`.
- **`deadline`:** o relógio manual mostra `antes=false` em 299 ms e
  `depois=true` em 300 ms, sem `sleep`.
- **Determinismo:** `deterministico=true` porque a segunda execução produziu
  exatamente as mesmas linhas. Em um teste real, essa igualdade seria uma
  asserção.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| usar `sleep` para sincronizar entrega | teste lento e instável | relógio manual + `entregar_proximas` |
| testar só o caminho feliz | o bug aparece em produção na partição | injete partição, perda, duplicação e atraso |
| verificar só "não deu panic" | não prova invariante | asserte versões, acks, tokens e estado final |
| teste depende de ordem de `HashMap` | resultado muda entre execuções | use `BTreeMap` ou ordene a saída |
| querer que `loom` teste rede/lease | ferramenta errada, modelo gigante | simulação distribuída para falhas de rede; `loom` para memória |
| não guardar semente/cenário | bug não reproduzível | seed fixa e cenário declarativo versionado |
| esquecer de curar a partição e entregar pendências | réplicas "continuam divergentes" por erro do teste | execute o passo de cura e drene a rede antes de afirmar convergência |

## Resumo

- Simulação determinística controla tempo, rede, falhas e ordem; o mesmo
  cenário roda sempre igual e substitui `sleep` por avanço explícito.
- Teste contrato, invariantes de segurança, convergência e determinismo; cada
  teste deve falhar quando a propriedade é violada.
- `loom` cobre entrelaçamentos de memória em processos pequenos; partição,
  relógio e lease pertencem à simulação distribuída.
- O laboratório transforma essas ideias em quatro etapas cumulativas, com
  transporte, quórum, fencing e cenário de falhas.

<LessonComplete
    moduleId="rust-advanced-module-8"
    lessonId="5-injecao-falhas-testes"
/>

No [laboratório](./6-laboratorio.md), você implementa o cluster simulado em
quatro etapas e valida cada invariante com testes determinísticos.
