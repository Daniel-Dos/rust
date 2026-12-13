---
sidebar_position: 3
sidebar_label: Timeouts, retries e backoff
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Timeouts, retries e backoff

## Objetivo

Ao final desta aula, você será capaz de:

- aplicar `timeout` por tentativa, em vez de um prazo único para o retry inteiro;
- escrever um retry com limite de tentativas e erro final preservado;
- implementar backoff exponencial com teto e explicar o papel do jitter;
- decidir quando **não** repetir uma operação.

## Timeout é por operação, não por tentativa

No básico, `tokio::time::timeout` apareceu como um limite para um future. A
partir do momento em que existe retry, a pergunta muda: o prazo é do **total**
ou de **cada tentativa**?

Na prática, quase sempre é por tentativa. Um prazo total curto demais corta o
retry no meio; um prazo total longo demais deixa o usuário esperando uma soma de
timeouts. O padrão é:

```rust showLineNumbers
let resultado = tokio::time::timeout(
    Duration::from_millis(200),
    buscar_preco(&sku),
)
.await;

match resultado {
    Ok(Ok(preco)) => Ok(preco),          // respondeu a tempo com sucesso
    Ok(Err(erro)) => Err(erro),          // respondeu a tempo com erro
    Err(_) => Err(Erro::Timeout),        // estourou: o future foi cancelado
}
```

O `timeout` devolve três estados porque “não respondeu” é diferente de
“respondeu que falhou”. Tratar os dois como o mesmo erro esconde a causa.

## Retry: sempre com limite

Retry sem limite transforma uma falha do serviço em negação de serviço contra
ele. O esqueleto mínimo tem três peças: **máximo de tentativas**, **erro final**
e **uma espera entre tentativas**:

```rust showLineNumbers
for tentativa in 1..=MAX {
    match operacao().await {
        Ok(valor) => return Ok(valor),
        Err(erro) if tentativa == MAX => return Err(erro),
        Err(_) => tokio::time::sleep(espera).await,
    }
}
```

O `if tentativa == MAX` é o que preserva o último erro: sem ele, o laço termina
sem dizer por que desistiu. E note que o `return` vence o `break`: o valor de
sucesso sai na hora.

## Backoff: esperar mais a cada falha

Repetir imediatamente é pior que não repetir: todos os clientes batem no
serviço no mesmo instante. O backoff exponencial dobra a espera a cada falha,
com um teto para não virar “desisti em uma hora”:

```text
tentativa 1: espera 10 ms
tentativa 2: espera 20 ms
tentativa 3: espera 40 ms
tentativa 4: espera 80 ms (teto)
```

O teto importa mais que o fator: sem ele, a décima tentativa espera mais de 5
segundos e o usuário já foi embora. Em produção, some **jitter** (um valor
aleatório pequeno em cada espera) para espalhar clientes que falharam juntos. O
jitter não muda o teto; ele só evita que todos acordem no mesmo milissegundo.

## Quando não repetir

Retry só faz sentido para falha **transitória** e operação **idempotente**:

| Situação | Repetir? | Por quê |
| --- | --- | --- |
| Timeout de leitura (`GET`) | sim | a operação não mudou estado |
| Erro 5xx/indisponibilidade | sim, com backoff | o outro lado pode voltar |
| Erro 4xx de validação | **não** | repetir vai falhar igual |
| `POST` que cria pedido | **não** sem chave de idempotência | pode duplicar o pedido |
| Falha de autenticação | **não** | renovar credencial é outro fluxo |

Para operações que mudam estado, a alternativa é uma **chave de idempotência**
que o servidor reconhece, ou uma transação que possa ser repetida com segurança.

## Exemplo: retry com backoff e teto

<InteractiveCodeSnippet
    src="code/mod12/retry-backoff.rs"
    allowExecute={true}
    allowEdit={true} />

```text
falha transitória na tentativa 1; aguardando 10ms
falha transitória na tentativa 2; aguardando 20ms
preco: 1500
```

O que observar:

- a terceira tentativa dá certo e retorna antes de a espera de 40 ms acontecer;
- o `if tentativa == max_tentativas` devolveria o erro da última tentativa, não
  um erro genérico;
- o teto de 80 ms está no `.min(...)`; sem ele, a espera cresceria sem controle;
- a saída é determinística: nenhum `sleep` é medido, só a sequência de eventos.

:::info[Jitter em uma linha]
Um jitter simples é `espera + Duration::from_millis(rand::random_range(0..=espera_ms / 2))`.
O `rand` é dependência externa; a ideia é só espalhar as esperas para que
clientes que falharam juntos não voltem no mesmo milissegundo.
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| Retry sem limite | carga multiplicada durante a falha | máximo de tentativas |
| Backoff sem teto | esperas enormes e usuário abandonando | `.min(teto)` |
| Sem jitter | todos os clientes batem juntos | espalhe a espera |
| `timeout` no retry inteiro | corta tentativas legítimas | `timeout` por tentativa |
| Repetir erro 4xx | falha garantida e carga inútil | classifique o erro antes |
| Repetir `POST` sem idempotência | pedidos duplicados | chave de idempotência ou transação |
| Perder o último erro | falha sem causa registrada | retorne o `Err` da última tentativa |

</div>
<div className="col col--5">

<LessonFigure
    name="erros"
    alt="Ferris diante de uma placa de erro, representando falhas transitórias tratadas com retry e backoff."
    caption="Retry é para falha transitória; backoff evita a tempestade."
    size="medium"
/>

</div>
</div>

## Resumo

- `timeout` por tentativa separa “não respondeu” de “respondeu erro”.
- Retry precisa de limite, erro final preservado e espera entre tentativas.
- Backoff exponencial com teto evita repetir em rajada; jitter espalha clientes.
- Só repita falha transitória de operação idempotente.

<LessonComplete
    moduleId="rust-middle-module-2"
    lessonId="3-timeouts-retries-backoff"
/>

Com retry resolvido, falta coordenar várias tasks sem corrida. Próxima aula:
[Canais e sincronização do Tokio](./4-canais-tokio.md).
