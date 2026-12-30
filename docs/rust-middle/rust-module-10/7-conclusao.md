---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 10

Você começou com testes que dependiam do relógio da máquina e terminou com
uma suíte determinística, integrada contra Postgres e Redis reais, com
propriedades, tempo pausado, pipeline de qualidade e entrega por digest com
rollback. O ganho não é ter mais testes: é conseguir confiar no verde e saber
reverter quando o verde não basta.

## O que você aprendeu

- Cada risco pede um nível de teste. Regra vai em teste unitário; query,
  constraint, TTL e serialização pedem integração real; contrato cobre o
  formato da borda; ponta a ponta fica para poucos fluxos críticos.
- Um teste instável é pior que um ausente. Relógio, aleatoriedade, ambiente e
  estado global são as fontes usuais de não determinismo.
- Injeção de dependência sem framework resolve relógio, repositório e serviços:
  receba por trait ou parâmetro em vez de buscar o ambiente dentro da função.
- Isolamento é dado único por execução. No Postgres, schema por teste ou
  transação com rollback; no Redis, prefixo de chave e `DEL` seletivo, nunca
  `FLUSHDB`.
- Feature `integration` com `required-features` mantém `cargo test` rápido e
  sem Docker, e o CI liga `--all-features` para não pular testes em silêncio.
- `sqlx` 0.9 exige `AssertSqlSafe` para SQL dinâmico; use só para
  identificador interno auditado, porque dado do usuário vai em `bind`.
- Property-based tests com `proptest` afirmam invariantes, encolhem a falha ao
  menor contraexemplo e salvam a semente em arquivo de regressão versionado.
- Contrato de `serde` precisa de roundtrip mais forma concreta do JSON e casos
  de campo ausente ou desconhecido.
- `#[tokio::test(start_paused = true)]` com a feature `test-util` testa
  timeout, retry e backoff em tempo simulado determinístico. Prefira o
  auto-advance com `sleep` ao salto manual com `advance`.
- Bordas conhecidas merecem teste explícito; propriedades cobrem o resto do
  espaço de entrada.
- Pipeline de qualidade separa jobs com responsabilidade clara: `fmt` e
  `clippy` com `-D warnings`, testes com matriz e serviços em health check,
  cobertura com `cargo llvm-cov` e piso realista, `cargo deny` no PR e
  auditoria agendada.
- Concorrência cancela execução antiga, cache usa o lockfile, permissões são
  mínimas por job e cada job tem limite de tempo.
- Entrega contínua constrói a imagem uma vez, identifica por digest e promove
  entre ambientes. Tag mutável não é referência de produção.
- Environment protege o deploy com aprovação e secrets próprios; OIDC troca
  credencial de longa duração por role temporária, com `id-token: write`.
- `sqlx migrate info` e `sqlx migrate run` são passo operacional único antes
  das réplicas. Evolução de schema usa expandir e contrair para manter rollback
  possível.
- Smoke test verifica readiness real depois do deploy e falha aciona rollback
  para o digest anterior, que precisa continuar compatível com o banco.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Quando um teste de integração com Postgres é obrigatório em vez de um fake?</summary>

Quando a regra que você quer provar está na fronteira com o banco: sintaxe da
query, tipos, constraints, transação, `RETURNING` ou índice único. Um fake nunca
mostra que a query falha ou que a constraint rejeita duplicata. Se a semântica
testada é apenas cálculo puro, o fake é suficiente e mais rápido.

</details>

<details>
<summary>2. Por que um teste de integração deve ficar atrás de uma feature?</summary>

Porque ele exige serviços de pé. Sem a feature, `cargo test` continua rodando
em uma máquina sem Docker e com feedback rápido. Com `required-features`, o
alvo nem é compilado quando a feature está desligada. No CI, o job liga
`--all-features` e sobe os serviços para que os testes não sejam pulados.

</details>

<details>
<summary>3. Por que não usar FLUSHDB no teste de Redis?</summary>

Porque ele apaga todas as chaves do servidor, inclusive dados de outros testes
ou de desenvolvimento que compartilham a mesma instância. O teste deve usar
prefixo único e remover apenas as chaves que criou com `DEL`, mantendo o
servidor seguro para execução em paralelo.

</details>

<details>
<summary>4. O que o shrinking do proptest resolve?</summary>

Quando uma propriedade falha com uma entrada grande, o `proptest` tenta reduzir
o valor para o menor caso que ainda quebra a regra. Isso transforma uma falha
difícil de reproduzir em um contraexemplo pequeno e legível, e a semente fica
registrada no arquivo de regressão para repetir o caso sem depender de sorte.

</details>

<details>
<summary>5. Por que `#[tokio::test(start_paused = true)]` precisa da feature test-util?</summary>

Porque o controle do relógio simulado do runtime faz parte dos utilitários de
teste do Tokio, disponibilizados pela feature `test-util`. Sem ela, a opção
`start_paused` não está compilada e o teste falha na compilação. Com a feature,
quando as tasks ficam esperando por um timer, o runtime avança o tempo sozinho.

</details>

<details>
<summary>6. Por que um piso de cobertura alto demais atrapalha em vez de ajudar?</summary>

Porque um portão que falha em todo pull request leva o time a desligá-lo ou a
escrever testes vazios só para atingir número. Cobertura de linha é sinal de
áreas sem teste, não prova de qualidade. Comece abaixo do valor atual e suba aos
poucos, acompanhando a cobertura das mudanças e das regras de negócio.

</details>

<details>
<summary>7. Por que o deploy deve usar o digest da imagem, e não a tag?</summary>

Porque a tag é mutável: pode apontar para outra imagem depois de um novo push.
O digest `sha256:...` identifica exatamente a imagem construída a partir daquele
commit. Usar o digest garante que produção roda o que passou pelo pipeline e
permita rollback preciso para a versão anterior, sem depender de reconstruir ou
adivinhar.

</details>

<details>
<summary>8. Como uma migração destrutiva quebra o rollback e o que fazer no lugar?</summary>

Se o deploy novo renomeia ou remove uma coluna, a versão anterior do binário
passa a falhar contra o schema novo, então voltar a imagem não basta. Use
expandir e contrair: primeiro adicione a coluna nova de forma compatível e
faça o deploy do código que lida com as duas formas; só em outra entrega, depois
de todas as réplicas estarem na versão nova, remova a coluna antiga.

</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e rodei os exemplos;
- [ ] escolho o nível de teste pelo risco que quero cobrir;
- [ ] injeto relógio, aleatoriedade e serviços em vez de buscar o ambiente;
- [ ] uso dados únicos por teste e não dependo de ordem de execução;
- [ ] integração fica atrás da feature `integration` com serviços reais no CI;
- [ ] no Postgres, isolo por schema ou transação; no Redis, por prefixo e `DEL`;
- [ ] SQL dinâmico usa `AssertSqlSafe` só em identificador auditado e dados em
      `bind`;
- [ ] escrevo propriedades com `proptest` e versiono `proptest-regressions/`;
- [ ] testo contrato de `serde` além do roundtrip;
- [ ] testo timeout e retry com `start_paused` e `test-util`;
- [ ] pipeline roda `fmt`, `clippy`, matriz de testes, cobertura e `cargo deny`;
- [ ] deploy usa environment, OIDC e permissões mínimas por job;
- [ ] migração é passo único, compatível, e o rollback usa digest anterior;
- [ ] smoke test verifica readiness real e aciona rollback em falha;
- [ ] completo o laboratório (opcional) com as saídas esperadas.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| teste passa local e falha em CI | relógio, porta ou ordem de execução diferente; injete dependências e use nomes únicos |
| `cargo test` verde sem testar banco | feature `integration` desligada; CI deve usar `--all-features` |
| integração falha ao conectar | serviço sem health check ou URL errada; configure e aguarde readiness |
| teste de integração apaga dados alheios | `FLUSHDB` ou schema fixo; prefixo e schema únicos, limpeza seletiva |
| erro de compilação no `sqlx` 0.9 | `String` em `query`; use `AssertSqlSafe` só para identificador interno |
| propriedade instável | estratégia com dependência externa ou semente variável; gere dados puros |
| teste de retry trava | `start_paused` ausente ou `advance` mal usado; use `sleep` com auto-advance |
| cobertura sobe sem qualidade | teste sem asserção; foque nas mudanças e nas regras |
| pipeline lento em cada push | falta `concurrency` ou cache; cancele execuções antigas e use cache pelo lockfile |
| deploy usa tag alterada | tag mutável em produção; referencie o digest |
| credencial de produção exposta | environment sem proteção ou chave fixa; use OIDC e revisor |
| rollback falha após deploy | migração destrutiva no mesmo passo; expanda e contraia em entregas separadas |
| smoke test sempre passa | health sempre `200`; verifique dependência essencial e readiness real |

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-middle-module-10"
    moduleName="Módulo 10: Testes avançados e entrega contínua"
/>

## O que vem depois

Com este módulo, a trilha intermediária está completa: dez módulos, quarenta
horas estimadas e um serviço que vai do CRUD às rotas, mensageria, segurança,
performance, cache e entrega verificada. O
[projeto final opcional](../projeto-final.md) integra tudo em um serviço em
produção, com Postgres, segurança, mensageria, cache, performance medida,
testes confiáveis e entrega contínua, e não bloqueia o certificado. Consulte
também a [ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).

Até a próxima!
