---
sidebar_position: 5
sidebar_label: 5. Testes de concorrência
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Testes de concorrência: `loom`, estresse e invariantes

## Objetivo

- separar teste de contrato, teste de estresse e modelo determinístico;
- escrever um teste de estresse com `Barrier` e invariantes verificadas;
- usar `loom::model` para explorar entrelaçamentos pequenos;
- reconhecer os limites do `loom` e não vender mais garantia do que ele dá;
- fechar o laboratório com a suíte de testes do `armazem` executável.

<LessonFigure
    name="match"
    alt="Ferris analisando um tabuleiro com várias peças em posições alternativas, representando entrelaçamentos diferentes de threads."
    caption="Testar concorrência é comparar o invariante com muitas ordens possíveis, não torcer para o bug aparecer."
    size="small"
    align="right"
/>

Um teste sequencial que passa uma vez é uma evidência razoável. Um teste
concorrente que passa uma vez não é quase nada: a falha pode aparecer em uma
execução entre um milhão, em uma CPU diferente ou quando o escalonador resolve
trocar de thread no pior ponto. A suíte do Módulo 02 combina três camadas com
papéis diferentes:

| Camada | O que pergunta | Ferramenta no `armazem` |
| --- | --- | --- |
| contrato | a operação funciona na ordem que o cliente espera? | testes unitários de `ArmazemSharded` e `Importador` |
| estresse | sob paralelismo real, os invariantes finais continuam valendo? | `tests/concorrencia.rs` com `Barrier` |
| modelo | todos os entrelaçamentos de um algoritmo pequeno preservam a propriedade? | `tests/loom_modelo.rs` com `loom` |

## Teste de estresse com invariante

O teste de estresse não tenta adivinhar a ordem das operações. Ele fixa o que
não pode variar ao final e lança threads para tentar quebrar isso. Um
invariante bem escolhido é mais forte que “não deu panic”:

- cada thread insere chaves únicas e, ao final, `quantidade()` tem de ser
  `THREADS * POR_THREAD`;
- o contador `insercoes` tem de bater com o total inserido;
- `listar("th-")` tem de devolver todas as chaves em ordem estrita;
- nenhum valor lido pode ser uma mistura dos valores escritos.

<InteractiveCodeSnippet
    src="code/mod20/estresse.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
esperado=8000
obtido=8000
```

O `Barrier` no teste de verdade (não no snippet mínimo) faz as threads
começarem juntas, aumentando a chance de disputa. Mesmo assim, estresse com
`fetch_add(Relaxed)` só prova que *esse* invariante se manteve naquelas
execuções. Ele é excelente para detectar regressões grosseiras, corrupção e
deadlocks, mas não cobre todas as ordens possíveis. Para isso entra o modelo.

## Modelo determinístico com `loom`

O crate `loom` substitui os tipos de sincronização e o escalonador por versões
que exploram diferentes execuções válidas de um trecho pequeno. O código testado
precisa usar os tipos do `loom` (`loom::sync::Arc`, `loom::sync::atomic`,
`loom::thread`) dentro de `loom::model(|| ...)`. A estrutura mínima é:

```rust showLineNumbers
#[test]
fn dois_incrementos_somam_dois() {
    loom::model(|| {
        let contador = loom::sync::Arc::new(
            loom::sync::atomic::AtomicUsize::new(0),
        );
        let primeiro = loom::sync::Arc::clone(&contador);
        let t1 = loom::thread::spawn(move || incrementar(&primeiro));
        // segunda thread, joins e assert_eq!(contador.load(...), 2)
    });
}
```

Em um crate real, a mesma função costuma ser compilada com tipos diferentes
conforme `cfg(loom)`: `use loom::sync::...` quando `loom` está ativo e
`use std::sync::...` no build normal. Sem essa troca, o modelo não enxerga as
operações feitas direto em `std::sync`.

<InteractiveCodeSnippet
    src="code/mod20/loom-modelo.rs"
    allowExecute={false}
    allowEdit={true} />

No workspace do repositório de códigos (`lets-rust-codigo/avancado/mod20`,
espelhado em `static/code/mod20`), o modelo é um teste de integração de
`armazem-store`:

```bash showLineNumbers
cd lets-rust-codigo/avancado/mod20
cargo test -p armazem-store --test loom_modelo --release
```

Saída esperada (resumo):

```text
running 1 test
test dois_incrementos_com_cas_sempre_somam_dois ... ok

test result: ok. 1 passed; 0 failed
```

Sem `loom`, dois incrementos com CAS poderiam passar “por sorte” enquanto o
escalonador não intercalasse as leituras. Com o modelo, a única ordem em que o
primeiro thread lê 0 e o segundo também lê 0 antes de qualquer CAS é explorada;
um CAS escrito errado (por exemplo, sem laço ou sobrescrevendo com `store`)
falha. O modelo é um teste de propriedade sobre um algoritmo pequeno, e roda
em release para suportar centenas de permutações rápido.

### O que o `loom` não faz

A documentação do `loom` deixa os limites explícitos:

- **não intercepta `std::sync`.** Se o código usar `std::sync::Arc` ou
  `AtomicUsize` misturados com tipos do `loom`, essas operações ficam invisíveis
  ao modelo. Para testar código real, a crate precisa de um módulo de
  compatibilidade com `#[cfg(loom)]` que troque os tipos; ou o modelo testa uma
  função escrita com os tipos do `loom`, como no nosso teste.
- **`Relaxed` não é modelado por completo.** O `loom` não emula todo o
  reordenamento dentro de uma thread e entre variáveis com `Relaxed`, então
  alguns bugs de memória fraca podem escapar.
- **explosão combinatória.** O número de execuções cresce rapidamente com
  threads e operações; `loom` tem limite de threads e pode ficar inviável em
  modelos grandes. Use modelos pequenos e, se precisar, restrinja com
  `LOOM_MAX_PREEMPTIONS` (por exemplo, `LOOM_MAX_PREEMPTIONS=3`).
- **é exaustivo dentro do modelo, não do sistema.** Ele não prova que
  `ArmazemSharded` está livre de bugs; o teste de integração com `std` continua
  necessário.

Para depurar uma falha, o `loom` permite salvar o caminho que falhou com
`LOOM_CHECKPOINT_FILE` e acompanhar trocas de contexto com `LOOM_LOG`; a
documentação do crate descreve o fluxo completo.

## Como o laboratório fecha essa etapa

O passo 4 do laboratório reúne as duas frentes no projeto real:

1. **Estresse no store**: `armazem-store/tests/concorrencia.rs` cria
   `ArmazemSharded` com 4 shards, 8 threads e um `Barrier`; cada thread insere
   200 chaves únicas, verificando ao final `quantidade()`, `insercoes`, a
   ordenação de `listar` e o valor final de uma chave compartilhada.
2. **Modelo com `loom`**: `armazem-store/tests/loom_modelo.rs` copia o
   algoritmo do CAS da Aula 2 para os tipos do `loom` e exige soma 2 em todos os
   entrelaçamentos.
3. **Testes do importador**: a crate `armazem-import` mantém um teste
   determinístico de backpressure: um `Armazem` falso bloqueia o worker, a
   fila de capacidade 1 fica cheia e o terceiro `tentar_importar` recebe
   `Sobrecarga`. Esse teste não usa tempo nem `sleep`; usa canais para
   sincronizar as etapas.
4. **Suíte completa**: `cargo test --workspace` roda contrato, importador,
   integração e `loom`; `cargo run -p armazem-cli` continua reproduzindo o
   fluxo da CLI.

O teste de backpressure é um bom modelo mental de teste concorrente
determinístico sem `loom`: em vez de esperar “provavelmente o worker está
ocupado”, o teste **prova** que o worker está ocupado (recebeu o sinal de
`iniciou`) e só então faz a chamada que deve falhar.

## Checklist de revisão concorrente

Antes de considerar um trecho concorrente pronto, responda:

- qual é o invariante e onde ele é verificado?
- toda variável compartilhada está protegida por lock, atomic ou canal? O
  `Ordering` foi escolhido ou copiado?
- quem pode bloquear, por quanto tempo e o que acontece se chegar a fila cheia?
- o shutdown fecha os canais, drena o que foi aceito e faz `join`?
- um panic em uma thread é detectado, registrado e não derruba o processo em
  silêncio?
- existe teste de estresse com `Barrier` e modelo `loom` quando há algoritmo
  atômico não trivial?
- o teste falha de forma determinística quando o bug é reintroduzido?

Se a resposta de alguma pergunta for “acho que sim”, a implementação ainda não
está pronta.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| testar concorrência só com `sleep` | teste lento e instável | usar canais/barrier para coordenar os passos |
| thread sem `Barrier` que executa antes das outras | o teste virou sequencial por acidente | barreira para liberar todas juntas |
| assertar a ordem de saída/execução | falha intermitente sem bug real | verificar invariante, não ordem não prometida |
| rodar `loom` sobre `std::sync` | o modelo não vê as operações | usar tipos do `loom` ou `cfg(loom)` na crate |
| modelo grande demais | suíte demora minutos e ninguém roda | reduzir operações/threads; usar preemption bound |
| confiar no modelo como prova total | bug de `Relaxed` ou de integração passa | manter contrato + estresse + revisão |

## Resumo

- Contrato, estresse e modelo respondem perguntas diferentes; um não substitui
  o outro.
- Estresse usa `Barrier` e verifica invariantes fortes, não “não deu panic”.
- `loom::model` explora entrelaçamentos de um algoritmo pequeno com tipos do
  `loom`; ele não intercepta `std::sync` nem modela todo o `Relaxed`.
- O laboratório combina estresse do store, modelo CAS e backpressure
  determinística do importador.
- Teste concorrente bom é aquele que falha quando você reintroduz o bug.

<LessonComplete
    moduleId="rust-advanced-module-2"
    lessonId="5-testes-concorrencia-loom-estresse"
/>

Agora o desenho está completo. No [laboratório](./6-laboratorio.md), ele vira o
`armazem` com shards, métricas, ator de importação e testes de concorrência em
quatro etapas cumulativas.
