---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: testes confiáveis em quatro etapas

<div className="row">
<div className="col">

**Objetivo:** transformar a promoção de preço do `catalogo-api` em um caso
testável e determinístico, cobrir propriedades e tempo pausado, e fechar com
integração isolada em Postgres e Redis reais em quatro etapas cumulativas.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco conferindo um relógio pausado, um tabuleiro de casos gerados e dois containers Postgres e Redis isolados na bancada."
    caption="Quatro etapas: determinismo, propriedades, tempo pausado e integração real."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Estratégia, isolamento e determinismo](./1-estrategia-testes.md);
- [Testes de integração com infraestrutura real](./2-integracao-infra.md);
- [Propriedades, contratos e tempo pausado](./3-propriedades-tempo.md);
- [Qualidade e cobertura em CI](./4-qualidade-ci.md);
- [Entrega contínua e operação](./5-entrega-operacao.md).

Os passos 1 a 3 rodam sem serviços externos. O passo 4 exige Postgres e Redis
de pé:

```bash showLineNumbers
docker run --name curso-pg -d \
  -e POSTGRES_USER=catalogo \
  -e POSTGRES_PASSWORD=catalogo \
  -e POSTGRES_DB=catalogo \
  -p 5432:5432 postgres:17-alpine

docker run --name curso-redis -d -p 6379:6379 redis:8-alpine
```

Se os containers já existirem, use `docker start curso-pg curso-redis`. Exporte
as URLs:

```bash showLineNumbers
export DATABASE_URL=postgres://catalogo:catalogo@127.0.0.1:5432/catalogo
export REDIS_URL=redis://127.0.0.1:6379/
```

Crie a crate de exercício:

```bash showLineNumbers
cargo new mod10-lab --bin
cd mod10-lab
```

Substitua o `Cargo.toml` gerado por:

```toml showLineNumbers
[package]
name = "mod10-lab"
version = "0.1.0"
edition = "2024"

[features]
integration = ["dep:sqlx", "dep:redis"]

[dependencies]
proptest = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full", "test-util"] }
sqlx = { version = "0.9.1", default-features = false, features = [
    "runtime-tokio", "postgres",
], optional = true }
redis = { version = "1.8", features = [
    "tokio-comp", "connection-manager",
], optional = true }
```

Crie `src/bin` e copie cada código inicial para `src/bin/passo-N.rs`. Os passos
1 a 3 rodam direto; o passo 4 pede a feature:

```bash showLineNumbers
cargo run --bin passo-1
cargo run --bin passo-2
cargo run --bin passo-3
cargo run --features integration --bin passo-4
```

Os passos 1 a 3 são determinísticos por construção, então repetem a mesma saída.
O passo 4 usa nomes únicos por execução e limpa o que criou. O fluxo das quatro
etapas:

```mermaid
flowchart LR
    A["1. Relogio, fake e isolamento"] --> B["2. Propriedades e contrato"]
    B --> C["3. Tempo pausado e retry"]
    C --> D["4. Integracao Postgres e Redis"]
    D --> OK["Concluido"]
```

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-intermediario-modulo-10" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Determinismo e isolamento" default>

  **Objetivo:** implementar relógio injetado, repositório falso com contador e
  normalização de SKU para que o cálculo de promoção seja determinístico.

  **Tarefas:**

  1. Defina o trait `Relogio` com `agora_ms(&self) -> u64` e um `RelogioFixo`
     que devolve o valor recebido.
  2. Modele `Produto` com `sku` e `preco_centavos`, e um `ProdutoRepo` com
     `RepoFake` guardando `SKU-010` a 12990 e contando consultas em um
     `AtomicUsize`.
  3. Implemente `normalizar_sku`: remove espaços das pontas, passa para
     maiúsculas, rejeita vazio, texto com mais de 16 caracteres e caractere
     fora de `A-Z`, `0-9` e `-`.
  4. Implemente `preco_com_promocao`: normaliza o SKU, retorna `None` sem
     consultar o repositório se inválido; entre 9h e 17h do relógio injetado,
     aplica 10% de desconto com `preco * 90 / 100`.
  5. Imprima a normalização, a promoção das 10h, o preço das 20h e um SKU
     inválido, mostrando o contador de consultas em cada caso.

  **Dica:** o contador precisa continuar acessível depois que o repositório é
  passado como `&dyn ProdutoRepo`. Use `AtomicUsize` com `&self`, não
  `&mut self`. O horário sai de `(agora_ms / 3_600_000) % 24`.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod30/lab/passo-1-testes.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 1: testes deterministicos
  normalizacao: SKU-010
  promocao: preco=11691 consultas=1
  fora da promocao: preco=12990 consultas=2
  sku invalido: None consultas=2
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod30/lab/passo-1-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-2" label="2 · Propriedades e contrato">

  **Objetivo:** gerar entradas com `proptest` para provar idempotência da
  normalização, faixa do desconto e roundtrip JSON do produto.

  **Tarefas:**

  1. Implemente `normalizar_sku` devolvendo `String` (sem `Option`) e
     `preco_com_desconto(preco, percentual)` limitando o percentual a 50.
  2. Com `TestRunner::deterministic()`, gere 200 textos no padrão
     `[A-Za-z0-9 -]{0,40}` e prove que normalizar duas vezes é igual a
     normalizar uma vez.
  3. Gere 200 pares `(preco, percentual)` com `preco` em `0..1_000_000` e
     `percentual` em `0..=100`; prove que o resultado não aumenta o preço e não
     fica negativo.
  4. Derive `Serialize` e `Deserialize` em `Produto`, faça roundtrip JSON de um
     produto fixo e compare a igualdade.
  5. Imprima os contadores e o resultado do roundtrip.

  **Dica:** para gerar um único valor com um `Strategy`, chame
  `estrategia.new_tree(&mut runner)` e depois `.current()`. Combine duas
  estratégias com uma tupla, como `(0i64..1_000_000, 0u8..=100u8)`. Use a
  semente determinística para que a saída seja reproduzível.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod30/lab/passo-2-propriedades.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 2: propriedades e contrato
  normalizacao: 200 casos idempotentes
  desconto: 200 casos validos
  roundtrip json: ok
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod30/lab/passo-2-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-3" label="3 · Tempo pausado e resiliência">

  **Objetivo:** testar retry com backoff e timeout usando o tempo pausado do
  Tokio, provando que o tempo simulado é determinístico.

  **Tarefas:**

  1. Implemente `operacao_instavel(numero, falhas)`: espera 10 ms e devolve
     `Err("indisponivel")` enquanto `numero <= falhas`, senão `Ok("ok")`.
  2. Implemente `buscar_com_retry(falhas, max_tentativas)`: cada tentativa tem
     timeout de 100 ms; entre tentativas, durma `50 * 2^(tentativa-1)` ms;
     devolva o resultado e o total de chamadas.
  3. Crie um runtime com `Builder::new_current_thread().enable_all()
     .start_paused(true)`.
  4. Prove que, com 2 falhas e 4 tentativas, o retry vence na terceira chamada
     e gasta 180 ms simulados.
  5. Prove que `timeout` de 250 ms sobre um `sleep` de 30 s estoura em 250 ms
     simulados.

  **Dica:** `start_paused(true)` exige a feature `test-util` do `tokio`. Com o
  relógio pausado, `tokio::time::sleep` avança o tempo simulado quando não há
  outra tarefa pronta; use `tokio::time::Instant`, não `std::time::Instant`,
  para medir o tempo simulado.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod30/lab/passo-3-tempo-pausado.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 3: tempo pausado e resiliencia
  retry: tentativas=3 resultado=ok
  tempo simulado=180ms
  timeout: estourou em 250ms
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod30/lab/passo-3-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-4" label="4 · Integração real isolada">

  **Objetivo:** usar Postgres e Redis reais com schema e prefixo próprios,
  provar leitura e escrita e limpar apenas o que o processo criou.

  **Tarefas:**

  1. Ligue a feature `integration` e leia `DATABASE_URL` e `REDIS_URL` do
     ambiente, com padrão para os containers locais.
  2. Gere um sufixo único com PID e nanossegundos e crie um schema
     `lab10_<sufixo>` no Postgres.
  3. Crie a tabela `produtos` dentro do schema, insira `SKU-<sufixo>` com preço
     12990 e leia o preço de volta com `query_scalar`.
  4. No Redis, grave a chave `lab10:<sufixo>` com `SET EX` apontando para o SKU,
     leia e confirme o valor.
  5. Remova a chave com `DEL`, remova o schema com `DROP SCHEMA ... CASCADE` e
     confirme que o schema não existe mais.

  **Dica:** no `sqlx` 0.9, SQL montado em tempo de execução precisa de
  `sqlx::AssertSqlSafe`, mas apenas para identificadores gerados pelo próprio
  teste. O SKU e o preço vão em `bind`, nunca em `format!`. Não use `FLUSHDB`.
  Remova a chave criada com `DEL`.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod30/lab/passo-4-integracao.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 4: integracao isolada
  postgres: produto lido preco=12990
  redis: chave removida=1
  limpeza: schema removido=true
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod30/lab/passo-4-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>
</Tabs>

## Validação final

Rode a sequência completa, com os serviços de pé para o passo 4:

```bash showLineNumbers
cargo run --bin passo-1
cargo run --bin passo-2
cargo run --bin passo-3
cargo run --features integration --bin passo-4
```

Confira:

- o passo 1 termina com `sku invalido: None consultas=2`, provando que SKU
  inválido não consulta o repositório;
- o passo 2 imprime 200 casos em cada propriedade e `roundtrip json: ok`;
- o passo 3 gasta 180 ms simulados no retry e 250 ms no timeout, sem esperar
  isso em tempo real;
- o passo 4 mostra preço 12990, remove a chave e confirma schema removido;
- rode o passo 4 duas vezes seguidas: a saída deve ser a mesma, com sufixos
  diferentes internamente.

## Critérios de aceite

- [ ] os passos 1 a 3 rodam sem Docker e sem `sleep` real;
- [ ] o relógio é injetado e não há `SystemTime::now()` no cálculo de preço;
- [ ] o contador prova que SKU inválido não consulta o repositório;
- [ ] as propriedades cobrem idempotência, faixa do desconto e roundtrip JSON;
- [ ] o passo 3 usa `start_paused(true)` e mede tempo simulado com
      `tokio::time::Instant`;
- [ ] o passo 4 só compila com a feature `integration` e usa `bind` para dados
      variáveis;
- [ ] o passo 4 usa `DEL` e `DROP SCHEMA`, nunca `FLUSHDB` nem `TRUNCATE` global;
- [ ] nenhum passo depende de ordem de execução entre execuções.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| passo 4 não aparece no build padrão | feature `integration` desligada | rode com `--features integration` |
| passo 4 falha ao conectar | containers parados ou URL errada | suba os containers e confira `pg_isready` e `redis-cli ping` |
| SQL dinâmico não compila no `sqlx` 0.9 | `String` passada em `query` | use `AssertSqlSafe` só em identificador interno auditado |
| schema do teste anterior atrapalha | nome fixo | gere sufixo com PID e nanossegundos |
| teste de retry demora de verdade | `start_paused` ausente ou `test-util` sem feature | ative `test-util` e `start_paused(true)` |
| tempo simulado aparece errado | mediu com `std::time::Instant` | use `tokio::time::Instant` |
| propriedade falha com texto gigante | estratégia ampla demais | restrinja o gerador ao domínio, como `{0,40}` |
| saída do passo 2 muda | usou `TestRunner::new` com semente padrão variável | use `TestRunner::deterministic()` no exercício |
| chave do Redis ficou para trás | `DEL` antes do assert ou exceção no meio | mantenha limpeza no caminho feliz e nomes únicos |

## Aplicando no `catalogo-api`

No workspace real, os testes ficam em três lugares com responsabilidades
distintas:

```text
catalogo/
└── crates/
    ├── catalogo-core/
    │   ├── src/preco.rs              # regra pura e Relogio injetado
    │   └── tests/preco_props.rs      # proptest e bordas
    └── catalogo-api/
        ├── src/
        │   ├── repositorio_pg.rs     # SQLx
        │   ├── cache_redis.rs        # Redis
        │   └── main.rs               # composition root
        └── tests/
            ├── integracao_pg.rs      # schema por teste
            ├── integracao_redis.rs   # prefixo por teste
            └── resiliencia.rs        # start_paused
```

Checklist de integração:

- [ ] o domínio não conhece Postgres, Redis nem Tokio;
- [ ] relógio e gerador de ID entram por parâmetro ou trait;
- [ ] testes unitários e de propriedade rodam sem Docker;
- [ ] integração fica atrás da feature `integration` com `required-features`;
- [ ] schema por teste no Postgres e prefixo por processo no Redis;
- [ ] SQL dinâmico limitado a identificadores auditados; dados em `bind`;
- [ ] retry e timeout testados com tempo pausado e feature `test-util`;
- [ ] `proptest-regressions/` versionado se algum contraexemplo for salvo;
- [ ] CI liga `--all-features` e sobe os serviços com health check;
- [ ] smoke test verifica readiness real após deploy, não só `200`.

## Desafio extra (opcional)

1. Adicione um `#[tokio::test(start_paused = true)]` para a busca do produto
   com timeout de 200 ms sobre uma dependência que responde em 2 s e confirme
   que o fallback para o banco ocorre em tempo simulado.
2. Configure `PROPTEST_CASES` em um workflow agendado para rodar 10.000 casos
   por propriedade só na branch `main`, mantendo o padrão no pull request.
3. Crie um workflow de entrega com `workflow_dispatch` que recebe um digest de
   imagem e faz rollback em homologação, validando com o smoke test.

<LessonComplete
    moduleId="rust-middle-module-10"
    lessonId="6-laboratorio"
/>

O módulo fecha com revisão, quiz e certificado: [Conclusão](./7-conclusao.md).
