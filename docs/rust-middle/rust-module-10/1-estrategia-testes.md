---
sidebar_position: 1
sidebar_label: 1. Estratégia, isolamento e determinismo
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Estratégia, isolamento e determinismo

## Objetivo

- escolher o nível de teste adequado para cada risco do `catalogo-api`;
- substituir dependências externas por fakes sem esconder o que precisa ser
  validado;
- injetar relógio e outras fontes de variação para que o teste não dependa do
  ambiente;
- isolar dados e estado para que os testes rodem em paralelo e em qualquer
  ordem;
- reconhecer testes frágeis e escrever nomes que expliquem o comportamento.

<LessonFigure
    name="lab"
    alt="Ferris de jaleco organizando tubos de ensaio etiquetados em uma bancada, separando cada experimento de teste."
    caption="Um teste confiável controla as entradas e isola o que está sendo medido."
    size="small"
    align="right"
/>

Um teste que falha de vez em quando é pior do que um teste ausente. A equipe
para de confiar na suíte, alguém marca o teste como ignorado e o problema real
passa despercebido. A causa quase sempre é a mesma: o teste depende de algo que
não controla, como a hora atual, a ordem de execução, um banco compartilhado ou
um contador global.

O objetivo desta aula não é ensinar a sintaxe de `#[test]`, que você já usa
desde o básico. É organizar a estratégia e eliminar as fontes de
não determinismo do `catalogo-api` antes de partir para infraestrutura real e
property-based tests.

## Estratégia: cada teste no nível certo

Pense no que cada camada consegue provar:

| Nível | O que valida | Velocidade | Quando usar |
| --- | --- | --- | --- |
| Unitário | regra de negócio, validação, cálculo, transformação | milissegundos | maioria dos testes; sem rede e sem banco |
| Integração de processo | adapter com Postgres ou Redis real | centenas de milissegundos | queries, transações, TTL, serialização, constraints |
| Contrato | formato JSON, compatibilidade de API, `serde` | milissegundos | DTOs e mensagens que atravessam serviços |
| Ponta a ponta | fluxo HTTP completo com serviços de pé | segundos | poucos cenários críticos e smoke test de deploy |

A regra prática é testar no nível mais baixo que ainda cobre o risco. Não use
um teste HTTP completo para provar que a normalização de SKU rejeita espaço;
isso deixa o feedback lento e a causa da falha difícil de achar. Também não
substitua um teste de integração com Postgres por um mock de repositório quando
o que você quer provar é a query, a constraint ou o `RETURNING`.

O erro oposto é confiar só em mocks. Um fake de cache nunca mostra se o TTL
funciona; um stub de banco nunca mostra se o índice único viola ou não. Por isso
a aula 2 usa serviços reais para essas fronteiras.

## Injeção de dependência sem framework

O maior inimigo do determinismo é código que busca o ambiente escondido. Uma
função que chama `SystemTime::now()` diretamente não pode ser testada às 10h e
às 20h sem mudar o relógio da máquina. A solução é receber o tempo como
dependência:

```rust showLineNumbers
pub trait Relogio {
    fn agora_ms(&self) -> u64;
}

pub struct RelogioFixo(u64);

impl Relogio for RelogioFixo {
    fn agora_ms(&self) -> u64 {
        self.0
    }
}
```

Em produção, existe um `RelogioSistema` que chama `SystemTime::now()`. Nos
testes, `RelogioFixo(10 * 3_600_000)` significa exatamente 10h desde a época.
Nada de `sleep`, nada de esperar o relógio virar. O mesmo padrão vale para
gerador de números aleatórios, ID de requisição e cliente de serviços externos:
passe a dependência por trait ou parâmetro em vez de instanciar por dentro.

No exemplo seguinte, `preco_com_promocao` recebe o relógio e um `ProdutoRepo`.
O repositório falso conta consultas e devolve produtos fixos:

<InteractiveCodeSnippet
    src="code/mod30/estrategia-testes.rs"
    allowExecute={false}
    allowEdit={false} />

Rode com:

```bash showLineNumbers
cargo test --test estrategia-testes
```

Saída esperada:

```text
running 5 tests
test tests::aplica_desconto_no_horario_de_promocao ... ok
test tests::fora_do_horario_mantem_o_preco ... ok
test tests::rejeita_sku_vazio_ou_com_caractere_invalido ... ok
test tests::normaliza_sku_com_espacos_e_minusculas ... ok
test tests::sku_invalido_nao_consulta_o_repositorio ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Repare no que cada teste deixa claro:

- o relógio fixo elimina a pergunta "que horas são no servidor de CI?";
- o contador de consultas prova que um SKU inválido nem chega ao repositório;
- o fake devolve clones de `Produto`, então o teste não depende de estado
  mutável compartilhado;
- o nome descreve o comportamento observado, não o nome da função interna.

## Isolamento de dados e paralelismo

O executável de teste roda vários testes em threads ao mesmo tempo. Qualquer
estado global, arquivo fixo, variável de ambiente ou registro com ID fixo vira
corrida. No `catalogo-api`, o cuidado se aplica a:

- **banco:** cada teste usa um schema, transação ou prefixo próprio; nunca
  assume que a tabela está vazia nem apaga dados de outros testes;
- **arquivos:** use `std::env::temp_dir()` com um sufixo único e remova o que
  criou, ou uma crate de diretório temporário;
- **variáveis de ambiente:** `std::env::set_var` é global e, na edition 2024,
  é `unsafe` justamente por causa de concorrência; prefira configurar por
  parâmetro ou criar uma struct `Config` a partir de um mapa no teste;
- **chaves de cache:** prefixo com identificador do processo e do teste, como
  você viu no Módulo 09;
- **ordem:** um teste não pode depender do que outro deixou preparado.

Se um teste só passa com `--test-threads=1`, isso costuma ser sintoma de estado
compartilhado, não uma característica da suíte. A exceção legítima é um teste
que exercita um recurso global do processo e precisa de serialização explícita;
mesmo assim, documente o motivo.

## Relógio, aleatoriedade e panic

Além do relógio, três fontes comuns de variação pedem cuidado:

- **aleatoriedade:** em teste unitário, use uma semente fixa (`seed = 42`) para
  reproduzir a falha; testes que precisam de muitas entradas diferentes vêm na
  aula 3 com `proptest`;
- **`#[should_panic]`:** ele passa com qualquer panic, inclusive um `unwrap()`
  em campo `None` que não tem a ver com o contrato. Prefira retornar `Result`
  e verificar a variante do erro. Quando o panic for o contrato, use
  `#[should_panic(expected = "...")]` com a mensagem mais específica possível;
- **tempo de espera:** `sleep` em teste é frágil. Para timers reais, use tempo
  pausado do Tokio, como na aula 3.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| teste passa de manhã e falha à noite | `SystemTime::now` dentro do código | injete um relógio por trait ou parâmetro |
| teste passa sozinho e falha em paralelo | estado global ou arquivo compartilhado | crie dados únicos por teste e remova no fim |
| `should_panic` passa por motivo errado | panic genérico aceito | verifique o erro esperado ou use `expected` |
| mock de banco esconde bug de query | query e constraints não são exercitadas | teste a integração contra Postgres real |
| teste depende do primeiro executado | dados left over de outro teste | cada teste cria e limpa o que usa, sem ordem |
| CI lento demais | teste HTTP ponta a ponta para regra unitária | desça o teste para o nível mais baixo que cobre o risco |
| `set_var` concorrente derruba o teste | variável de ambiente é global | injete configuração; se inevitável, serializar e documentar |
| teste ignora erro de clone ou de I/O | `let _ = ...` no setup | use `?` ou `expect` com mensagem clara |

## Resumo

- Teste unitário cobre regra; integração cobre infraestrutura; contrato cobre a
  borda; ponta a ponta fica para poucos fluxos críticos.
- Receba relógio, aleatoriedade e serviços por dependência em vez de buscar o
  ambiente por dentro.
- Fakes servem para o que é substituto; não para esconder a semântica de banco
  ou cache que você quer validar.
- Dados únicos e limpeza pontual tornam os testes paralelos e independentes de
  ordem.
- `#[should_panic]` é uma ferramenta específica, não a forma padrão de testar
  erro.

Agora que os testes unitários são determinísticos, vamos provar o que só um
serviço real mostra: [Testes de integração com infraestrutura real](./2-integracao-infra.md).

<LessonComplete
    moduleId="rust-middle-module-10"
    lessonId="1-estrategia-testes"
/>
