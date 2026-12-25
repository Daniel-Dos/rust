---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 01

Você começou com a pergunta de escala — como um sistema Rust deixa de ser um
projeto e passa a ter fronteiras que o compilador cobra — e terminou com o
workspace `armazem` compilando: domínio e porta isolados, adapter em memória,
configuração validada, CLI com prontidão e encerramento gracioso.

## O que você aprendeu

- **Crate é fronteira, `mod` é organização.** Uma crate separa a API pública do
  detalhe e permite testar e evoluir cada parte sem quebrar as outras.
- **A direção das dependências é arquitetura.** `armazem-cli` conhece core e
  store; store conhece core; core não conhece ninguém. Ciclos de crates são
  recusados pelo Cargo, e a regra do órfão ajuda a manter traits e tipos no
  lugar certo.
- **Features do Cargo são globais no grafo.** Elas devem ser aditivas, nunca
  mudar semântica nem criar combinações que só compilam por acidente; teste com
  `--no-default-features` quando houver `no_std` ou dependência opcional.
- **Invariantes pertencem ao tipo.** `Chave` e `Valor` só existem validados;
  construtores devolvem `Result`, campos são privados e `#[must_use]` evita
  descartar erros.
- **`#[non_exhaustive]` protege a evolução.** Enums de erro e eventos podem
  ganhar variantes sem quebrar consumidores externos; dentro da crate o `match`
  continua exaustivo.
- **Trait selada é para extensão interna.** Portas de arquitetura, como
  `Armazem`, ficam abertas para adapters de outras crates; traits que precisam
  controlar implementadores usam o padrão selado.
- **Semver também é comportamento.** Tipos de parâmetro e retorno, bounds,
  auto-traits e variantes de enum mudam compatibilidade; `cargo-semver-checks`
  ajuda, mas não substitui testes de contrato.
- **Ownership é a fronteira de concorrência.** Mover na escrita, emprestar na
  leitura e devolver handles `Clone` baratos mantém a API pequena e evita
  copiar dados a cada chamada.
- **Lock guard não cruza a API.** O `Mutex` vive dentro da operação; o
  chamador recebe um valor copiado ou um handle e nunca segura o lock sem
  saber.
- **`Send + Sync` no contrato da porta.** O bound fica no trait, não espalhado
  por cada assinatura, e o erro aparece no ponto certo quando um adapter não
  cumpre o contrato.
- **Topologia não é moda.** Monólito modular é o ponto de partida; ator com
  estado privado e canal limitado resolve serialização e ordem quando há ganho
  real, e supervisão transforma falha de ator em política recuperável.
- **Operação é requisito.** Configuração é validada na borda, liveness e
  readiness são estados distintos, shutdown recusa comandos e informa
  contadores, e erros de configuração, uso, domínio e falha interna têm
  tratamento e códigos diferentes.
- **ADR registra o porquê.** Contexto, decisão e consequência em poucas linhas
  evitam arqueologia quando o sistema crescer nos próximos módulos.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que o domínio do `armazem` deve ficar em uma crate separada da CLI, mesmo que a CLI o importe?</summary>

Porque a crate define uma API pública que o compilador protege. Itens privados
e `pub(crate)` do core não ficam acessíveis à CLI, e a CLI não consegue depender
de detalhes internos do adapter. Isso também impede dependência circular e
permite trocar a implementação de `Armazem` sem tocar no domínio; os testes de
contrato ficam no adapter.

</details>

<details>
<summary>2. O que muda se você remover `#[non_exhaustive]` de `ErroArmazem` e depois adicionar uma variante?</summary>

Para consumidores externos, qualquer `match` exaustivo sobre `ErroArmazem`
passa a falhar na compilação quando a variante nova aparece. Com
`#[non_exhaustive]`, eles já são obrigados a escrever um braço curinga, então
acrescentar variantes é uma mudança compatível em geral (minor). Dentro da
crate, onde a enum é definida, o `match` continua exaustivo.

</details>

<details>
<summary>3. Por que `obter` devolve um `Vec<u8>` em vez de `&[u8]` ou de um `MutexGuard`?</summary>

O dado não pode ser emprestado sem manter o lock vivo ou o estado vivo enquanto
o empréstimo existe. Devolver `&[u8]` exigiria um lifetime ligado a `&self`,
mas o `MutexGuard` seria solto antes do retorno e o dado poderia mudar em
seguida. Devolver `MutexGuard` vazaria o mecanismo de sincronização e deixaria
o chamador segurar o lock por tempo indeterminado, criando risco de deadlock.
Copiar uma vez para `Vec<u8>` (ou usar um tipo imutável com `Bytes` em módulos
posteriores) mantém a API simples e segura.

</details>

<details>
<summary>4. Qual a diferença entre mover `String` no parâmetro e aceitar `impl Into<String>`?</summary>

Receber `String` deixa a assinatura concreta: quem tem `&str` precisa alocar
antes. `impl Into<String>` aceita `String`, `&str` e `Cow<str>` e mantém a
ergonomia, mas o tipo exato do parâmetro fica “opaco” na assinatura pública: o
compilador ainda gera um parâmetro genérico. Trocar um pelo outro depois pode
quebrar código que dependia da forma concreta e da inferência de tipos, então a
escolha precisa ser tratada como contrato desde a primeira versão.

</details>

<details>
<summary>5. Um ator está lento e a fila de entrada cresce sem parar. Qual combinação de problemas isso indica?</summary>

Indica falta de backpressure ou de isolamento de trabalho lento. Um canal
ilimitado aceita mensagens para sempre, e um ator que faz I/O ou processamento
pesado dentro do loop serializa todos os comandos. A solução combina canal
limitado (produtor bloqueia ou recebe `Full`), timeouts e cancelamento no
chamador, e delegação do trabalho lento para workers separados, com
supervisão e métricas de profundidade da fila.

</details>

## Próximos passos

O `armazem` agora tem esqueleto funcional em memória. O próximo módulo
aprofunda o motor de concorrência:
[Módulo 02: Concorrência avançada](../rust-module-2/index.md) (sharding,
ordenação de memória, CAS, lock-free, filas limitadas, `loom` e testes de
estresse). Consulte a [estrutura da trilha](../estrutura.md), a
[ementa completa](../conteudo.md) e o repositório de códigos
[`lets-rust-codigo/avancado/mod19`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod19).

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-advanced-module-1"
    moduleName="Módulo 01: Arquitetura de sistemas e APIs em Rust"
/>

## O que vem depois

O [Módulo 02](../rust-module-2/index.md) transforma o armazenamento em memória
em um store com shards, contadores atômicos, fila limitada e testes de
concorrência. A trilha avançada tem 10 módulos; o projeto final integra todos
os estágios no `armazem` completo.

Até a próxima!
