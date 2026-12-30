---
sidebar_position: 3
sidebar_label: 3. Propriedades, contratos e tempo pausado
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Propriedades, contratos e tempo pausado

## Objetivo

- escrever property-based tests com `proptest` em vez de listar exemplos à mão;
- validar invariantes e contratos de serialização com entrada gerada;
- entender shrinking e o arquivo de regressão gerado quando um caso falha;
- testar timeout, retry e backoff com o tempo pausado do Tokio;
- cobrir bordas e entradas inválidas sem deixar o teste lento ou instável.

<LessonFigure
    name="match"
    alt="Ferris encaixando peças de formatos diferentes em casas de um tabuleiro, representando a busca de um contraexemplo mínimo."
    caption="Property-based test procura o caso que quebra a regra e o reduz ao menor exemplo."
    size="small"
    align="right"
/>

Um teste comum verifica uma entrada específica. Um property-based test verifica
uma propriedade para muitas entradas geradas. Em vez de "o desconto de 10%
sobre 12990 dá 11691", você afirma "o desconto nunca aumenta o preço" e deixa
a ferramenta procurar um caso que contrarie isso.

O ganho não é escrever menos testes, é encontrar o caso que você não pensou.
Quando o `proptest` acha um contraexemplo, ele tenta reduzi-lo ao menor valor
que ainda falha. É isso que transforma "falhou com uma string de 200
caracteres" em "falhou com string vazia".

## `proptest` na prática

O `proptest` trabalha com três peças:

- **estratégia:** descreve como gerar valores, por exemplo
  `"[A-Z0-9-]{1,16}"` para SKU ou `0i64..1_000_000` para preço;
- **propriedade:** asserção que deve valer para todo valor gerado, escrita com
  `prop_assert!` e `prop_assert_eq!`;
- **test runner:** executa as propriedades, encolhe a falha e salva a semente
  que falhou para repetir o caso.

O exemplo abaixo testa três coisas do domínio do catálogo:

<InteractiveCodeSnippet
    src="code/mod30/property-based.rs"
    allowExecute={false}
    allowEdit={false} />

Rode com:

```bash showLineNumbers
cargo test --test property-based
```

Saída esperada:

```text
running 3 tests
test desconto_nunca_aumenta_o_preco ... ok
test normalizacao_e_idempotente ... ok
test roundtrip_json_preserva_o_produto ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
```

Os testes cobrem tipos diferentes de propriedade:

- **invariante:** o desconto limitado a 50% nunca deixa o preço negativo nem
  aumenta o valor original;
- **idempotência:** normalizar uma string duas vezes dá o mesmo resultado que
  normalizar uma vez, para qualquer texto gerado;
- **roundtrip de contrato:** serializar em JSON e desserializar devolve um
  `Produto` igual ao original, para SKUs e preços válidos.

Um detalhe de contrato que o roundtrip não pega sozinho: mudança de nome de
campo ou de formato. Se a API externa depende de `preco_centavos` exatamente
com esse nome, adicione um teste que compare o JSON serializado com o formato
esperado, por exemplo `{"sku":"SKU-010","preco_centavos":12990}`. O roundtrip
prova ida e volta; o formato fixo prova compatibilidade com quem lê.

## Shrinking, semente e regressão

Quando uma propriedade falha, o `proptest` registra o caso mínimo e o grava em
um arquivo de regressão (por padrão, sob `proptest-regressions/`). Versione esse
arquivo: ele é o teste que evita que o mesmo bug volte.

Algumas dicas para não criar flakiness ao usar `proptest`:

- não coloque lógica de negócio que depende de relógio real dentro da
  estratégia;
- evite estratégias amplas demais que geram entradas irrelevantes e fazem o
  shrinking custar caro;
- prefira ranges específicos (`0..1_000_000`) a `any::<i64>()` quando o domínio
  é conhecido;
- em CI, mantenha o número padrão de casos no job rápido e rode mais casos
  (`PROPTEST_CASES=10000`) em um job noturno ou agendado;
- falhou de novo com a mesma semente? O arquivo de regressão já reproduz o
  caso sem depender de sorte.

## Contrato vai além do `serde`

O contrato do `catalogo-api` tem várias faces: JSON de resposta, payload de
mensagem, corpo aceito na entrada e compatibilidade entre versões. Um teste de
contrato útil responde:

- campos obrigatórios existem e têm o tipo esperado;
- campo opcional ausente é aceito e vira `None`;
- campo desconhecido é rejeitado ou ignorado conforme a decisão documentada;
- versão nova mantém compatibilidade para quem ainda envia o formato antigo.

Para formatos pequenos, um teste de roundtrip mais uma asserção do JSON literal
já resolve. Para contratos grandes, vale ter um arquivo de exemplo real da
borda no repositório e testar que o código aceita aquele arquivo. Não deixe o
teste de contrato dependendo de um serviço externo: o contrato é sobre o
formato, não sobre a disponibilidade de ninguém.

## Tempo pausado no Tokio

Timeout e retry com `sleep` real deixam o teste lento e sujeito a variação do
scheduler. O Tokio permite congelar o relógio do runtime em testes com a opção
`start_paused = true` (`#[tokio::test(start_paused = true)]`). Ela exige a
feature `test-util` do `tokio`.

Com o relógio pausado, quando todas as tasks ficam esperando por um timer, o
runtime avança o tempo sozinho até o próximo timer. O `sleep` de 50 ms termina
"instantaneamente" no tempo real, mas `Instant::now()` avança 50 ms. É isso que
torna o teste determinístico:

<InteractiveCodeSnippet
    src="code/mod30/tempo-pausado.rs"
    allowExecute={false}
    allowEdit={false} />

Rode com:

```bash showLineNumbers
cargo test --test tempo-pausado
```

Saída esperada:

```text
running 3 tests
test retry_desiste_depois_do_limite ... ok
test retry_vence_na_terceira_tentativa_sem_espera_real ... ok
test timeout_estoura_no_tempo_simulado ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

O teste de retry vence na terceira tentativa. Cada chamada gasta 10 ms, e os
backoffs somam 50 ms e 100 ms, totalizando 180 ms no relógio simulado. O teste
de timeout prova que `timeout` estoura exatamente em 250 ms, sem esperar um
quarto de segundo de verdade.

:::info[Cuide da API de avanço manual]
Existe também `tokio::time::advance(Duration)`, que salta o relógio de uma vez.
Ele é útil para simular um instante específico, mas a documentação do Tokio
avisa que o salto não garante que todos os timers do intervalo já tenham sido
processados. Para testar timeout e retry, prefira deixar o auto-advance agir
com `sleep` como no exemplo.
:::

## Bordas que valem um teste explícito

Property-based tests encontram muita coisa, mas algumas bordas são baratas
demais para deixar ao acaso. Liste-as no próprio código:

- string vazia, só espaços, tamanho máximo, tamanho máximo mais um;
- número zero, negativo quando proibido, valor máximo do tipo;
- coleção vazia, um elemento, limite de paginação, limite mais um;
- horário exatamente no início e no fim da promoção;
- primeira e última tentativa de retry, quando `max_tentativas` é 1.

Para esses casos, um teste unitário explícito documenta a intenção e o
property-based test cobre o resto do espaço. Os dois convivem bem.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| propriedade falha com entrada irrelevante | estratégia ampla demais | restrinja range ou uso de domain type válido |
| shrinking para no primeiro caso | valor gerado por dependência externa ou sem estratégia | gere dados puros e derive o restante dentro do teste |
| suíte fica lenta | milhares de casos em todo PR | mantenha padrão no PR e aumente `PROPTEST_CASES` em job agendado |
| falha some ao corrigir código | arquivo de regressão não versionado | commite `proptest-regressions/` |
| teste de timeout usa `sleep` real | esqueceram `start_paused = true` ou feature `test-util` | use `#[tokio::test(start_paused = true)]` e `test-util` |
| `advance` não dispara o timer esperado | salto não processa timers imediatamente | prefira `sleep` com auto-advance |
| contrato quebra sem o roundtrip falhar | só testaram ida e volta | adicione asserção do JSON literal e caso de campo desconhecido |
| `prop_assert_eq!` sem mensagem | falha fica difícil de interpretar | inclua contexto que ajude a entender a entrada |

## Resumo

- Property-based test afirma invariantes para entradas geradas e encontra
  contraexemplos que um exemplo manual não encontraria.
- O `proptest` reduz a falha ao menor caso e salva a semente em arquivo de
  regressão; versione esse arquivo.
- Contrato de `serde` precisa de roundtrip mais forma concreta e casos de
  compatibilidade.
- `#[tokio::test(start_paused = true)]` com a feature `test-util` testa timeout,
  retry e backoff com tempo simulado determinístico.
- Bordas conhecidas merecem testes explícitos; propriedades cobrem o resto.

Com testes confiáveis no lugar, o próximo passo é automatizar a verificação em
todo push: [Qualidade e cobertura em CI](./4-qualidade-ci.md).

<LessonComplete
    moduleId="rust-middle-module-10"
    lessonId="3-propriedades-tempo"
/>
