---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 05

Você começou com um `catalogo-api` que funcionava, mas misturava HTTP,
validação, SQL e configuração. Terminou com camadas explícitas: o domínio
protege invariantes, a aplicação depende de portas, a infraestrutura implementa
adaptadores, a configuração vira tipo válido na subida e os erros chegam ao
cliente no formato certo, sem vazar causa interna.

## O que você aprendeu

- Domínio, aplicação, infraestrutura e apresentação têm responsabilidades
  separadas; dependências apontam para dentro e o núcleo não conhece `axum`,
  `sqlx` nem `serde`.
- Invariantes ficam em tipos com campos privados e construtores validados;
  validação acumula todos os erros em vez de parar no primeiro.
- DTO é contrato de borda; converter DTO em tipo de domínio na fronteira evita
  que mudanças de JSON contaminem regras.
- Portas são traits; adapters são implementações concretas; o composition root
  é o único lugar que escolhe qual adapter usar.
- `Arc<dyn Trait + Send + Sync>` permite compartilhar o serviço entre handlers
  e trocar a implementação em testes; em portas assíncronas, `async-trait`
  mantém a objetabilidade.
- `serde`: `rename_all`, `rename`, `alias`, `default`, `skip_serializing_if` e
  `deny_unknown_fields` controlam o contrato; `flatten` compõe objetos, mas
  não combina com `deny_unknown_fields`; `try_from`/`into` validam e normalizam
  na desserialização/serialização.
- Configuração usa `config` 0.15 com `Config::builder().add_source(...)`:
  defaults do código, `default.toml`, `{ambiente}.toml`, `local.toml` (exceto
  em produção) e variáveis de ambiente, nessa ordem; `CATALOGO__AMBIENTE`
  escolhe o arquivo por allowlist e `try_parsing` converte tipos;
  `try_deserialize` falha cedo.
- Segredos ficam fora do repositório e são encapsulados em newtype com `Debug`
  mascarado.
- Erros são traduzidos por camada; `IntoResponse` centraliza status e corpo;
  Problem Details (RFC 9457) usa `Content-Type: application/problem+json`, e o
  cliente nunca vê SQL, host ou stack trace.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que o tipo de domínio não deve derivar <code>Serialize</code>/<code>Deserialize</code>?</summary>

Porque o formato de transporte é um detalhe da borda. Se o domínio deriva
`serde`, uma mudança de contrato JSON (nome de campo, inclusão de campo
opcional, tag de enum) altera o tipo que contém as regras e força recompilar e
retestar tudo. DTOs na apresentação absorvem essas mudanças e convertem para o
domínio apenas o que é válido.

</details>

<details>
<summary>2. Qual a diferença entre uma porta e um adapter no <code>catalogo-api</code>?</summary>

A porta é o contrato que o caso de uso precisa (por exemplo, a trait
`ProdutoRepository` com `listar` e `inserir`), definido perto de quem usa e sem
detalhes de SQL. O adapter é a implementação concreta de infraestrutura, como
`PostgresProdutoRepository`, que usa `sqlx` e traduz erros do banco. O
composition root liga um ao outro.

</details>

<details>
<summary>3. O que acontece se <code>ServicoProdutos::new</code> criar o próprio repositório dentro de cada handler?</summary>

Cada requisição ganha um repositório novo, então dados gravados em uma chamada
não existem na seguinte (por exemplo, um duplicado deixa de ser detectado) e
testes não conseguem injetar um fake. O serviço deve receber
`Arc<dyn ProdutoRepository>`; o repositório é criado uma vez no composition
root e compartilhado.

</details>

<details>
<summary>4. Por que <code>flatten</code> não funciona junto com <code>deny_unknown_fields</code>?</summary>

É uma limitação documentada do `serde`: o campo achatado é desserializado como
se o objeto externo continuasse aberto, então o derive não consegue garantir que
toda chave desconhecida do objeto externo seja rejeitada. Se você precisa dos
dois comportamentos, valide o objeto manualmente ou use um campo aninhado em vez
de `flatten`.

</details>

<details>
<summary>5. O que <code>#[serde(try_from = "NovoProdutoRaw")]</code> exige do tipo de erro?</summary>

O `TryFrom<NovoProdutoRaw>` precisa de um tipo de erro que implemente `Display`;
o `serde` usa essa mensagem no erro de desserialização. Também é preciso que
`NovoProdutoRaw` implemente `Deserialize`, claro. Se a validação acumular vários
erros, junte-os em uma mensagem (como `erros.join("; ")`) no erro de conversão.

</details>

<details>
<summary>6. Qual é a ordem de precedência da configuração no módulo, e por que ela importa?</summary>

Defaults do código (`serde(default = "...")`) vêm primeiro, depois
`config/default.toml`, depois `config/{ambiente}.toml` escolhido por
`CATALOGO__AMBIENTE`, depois `config/local.toml` (opcional e nunca em
produção) e por último as variáveis de ambiente; `add_source` chamado depois
sobrescreve o anterior. Isso permite um `config/default.toml` seguro para
desenvolvimento, arquivos por ambiente versionados sem segredos e ajustes de
máquina fora do Git. A ordem precisa ser explícita e documentada para ninguém
ser surpreendido por um valor antigo.

</details>

<details>
<summary>7. Como garantir que a URL do banco não apareça em logs?</summary>

Encapsule o valor em um newtype (`Segredo(String)`) com `Debug` manual que
imprime `Segredo(***)` e forneça um método explícito (`revelar`) usado somente
no composition root. Nunca derive `Debug` em structs que contenham o segredo
como `String`, não imprima a variável de ambiente e mantenha arquivos locais com
credenciais fora do Git.

</details>

<details>
<summary>8. Por que <code>ApiError::Interno</code> não deve devolver a mensagem do <code>sqlx</code> no corpo?</summary>

Porque a mensagem do banco pode conter nome de tabela, coluna, constraint,
trecho de SQL e até dados sensíveis. A causa completa deve ser registrada no
servidor com `tracing::error!` (preservando a cadeia com `#[source]`), enquanto
o cliente recebe uma mensagem fixa como `"erro interno"` e um `type` estável de
Problem Details.

</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e rodei os exemplos executáveis no Playground;
- [ ] sei explicar por que o domínio não depende de `axum`, `sqlx` nem `serde`;
- [ ] defino portas com traits e injeto a implementação no composition root;
- [ ] entendo por que `Arc<dyn Trait + Send + Sync>` aparece no `AppState`;
- [ ] uso `rename_all`, `alias`, `skip_serializing_if` e `deny_unknown_fields`
      no ponto certo;
- [ ] sei que `flatten` não combina com `deny_unknown_fields`;
- [ ] valido com `try_from` e converto com `into` quando faz sentido;
- [ ] carrego configuração tipada com precedência e segredo mascarado;
- [ ] mapeio erros por camada e devolvo Problem Details sem vazar causas;
- [ ] completei o laboratório (opcional) com as saídas esperadas.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `unknown field ...` em JSON de configuração | `deny_unknown_fields` ativo; corrija o nome ou remova a chave |
| `the trait bound ... is not satisfied` com `Arc<dyn Trait>` | falta `Send + Sync` na trait ou coerção explícita na variável |
| `the trait ... is not dyn compatible` | método genérico ou assíncrono sem `async-trait` na porta |
| `missing field ...` ao carregar configuração | nenhuma origem forneceu o campo; confira prefixo e arquivo |
| `the trait Display is not implemented` em `try_from` | o erro de conversão precisa de `Display` |
| `flatten` + `deny_unknown_fields` | escolha um dos dois ou valide manualmente |
| `Debug` mostrando `Segredo(***)` em vez do valor | esperado: use `revelar()` no ponto de uso |
| resposta de erro com `Content-Type` errado | ajuste para `application/problem+json` |

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-middle-module-5"
    moduleName="Módulo 05: Arquitetura e serde avançado"
/>

## O que vem depois

O [Módulo 06: Mensageria com RabbitMQ e SQS](../rust-module-6/index.md) coloca
a importação do catálogo em uma fila, com ack/nack, redelivery, DLQ,
idempotência e shutdown gracioso dos consumidores. Consulte também a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).

Até a próxima!
