---
sidebar_position: 4
sidebar_label: 4. Consistent hashing
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Consistent hashing, nós virtuais e rebalanceamento

## Objetivo

- explicar por que `hash(chave) % N` causa migração em massa quando `N` muda;
- construir um anel de consistent hashing com nós virtuais;
- calcular quanto o anel equilibra e quantas chaves mudam ao adicionar ou
  remover um membro;
- planejar a migração de chaves sem perder dados durante uma mudança de
  configuração.

## Do módulo simples ao anel

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um anel de posições de hash com vários pontos virtuais por nó e setas mostrando chaves caindo no primeiro ponto à direita."
    caption="No anel, adicionar um nó muda apenas as chaves que caem entre o novo membro e o vizinho anterior."
    size="small"
    align="right"
/>

O Módulo 02 já mostrou sharding por hash em um processo só: `hash(chave) % N`
escolhe um dos `N` shards. Esse módulo funciona enquanto `N` não muda. Quando
você adiciona ou remove um nó, o valor de `N` muda e **quase todas as chaves**
passam a apontar para outro shard, porque o resto da divisão muda para todo
mundo. Em um cache isso é só perda de localidade; em um banco de dados é uma
migração gigantesca.

**Consistent hashing** resolve esse problema colocando os nós e as chaves em
um mesmo anel circular de posições de hash. O hash de uma chave é procurado no
anel: o primeiro ponto de nó com posição maior ou igual ao hash (dando a volta
se necessário) é o responsável pela chave. Adicionar um nó acrescenta novos
pontos no anel e só move as chaves que estavam no intervalo entre o novo
ponto e o ponto do nó seguinte; remover um nó move apenas as chaves que
pertenciam a ele.

| Estratégia | Como escolhe o dono | O que muda ao mudar `N` | Equilíbrio |
| --- | --- | --- | --- |
| `hash % N` | resto da divisão por `N` | quase todas as chaves podem mudar | geralmente bom com chaves uniformes |
| anel com 1 ponto por nó | primeiro ponto do anel depois do hash da chave | só chaves vizinhas do ponto novo | depende muito da posição aleatória dos nós |
| anel com nós virtuais | primeiro de muitos pontos virtuais do anel | só fatia vizinha de cada ponto virtual | bem mais equilibrado, mesmo com poucos nós |

## Nós virtuais: um nó, vários pontos

Se cada nó tivesse apenas um ponto no anel, o acaso da função de hash poderia
concentrar dois nós próximos e deixar um intervalo enorme para outro. O nó
com o maior intervalo receberia a maior parte das chaves, mesmo que todos os
nós fossem idênticos. A solução é dar a cada nó vários **nós virtuais**
(`vnodes`): para cada nó `no` e cada réplica `i`, inserimos o hash de
`"{no}#{i}"` no anel, todos apontando para o mesmo dono real.

Os benefícios aparecem em três frentes:

- o equilíbrio melhora porque o nó tem muitos intervalos pequenos espalhados
  pelo anel em vez de um intervalo gigante;
- adicionar ou remover um nó virtual move um pedaço pequeno de cada vez, o
  que suaviza a migração;
- nós mais fortes podem receber mais réplicas virtuais, embora o exemplo use
  o mesmo número para todos.

O custo é memória e busca: o anel guarda `N * replicas` pontos ordenados.
Com 100 réplicas por nó, um cluster de 100 nós tem 10 mil pontos; uma
`BTreeMap` resolve busca em `O(log P)` e ainda permite percorrer intervalos
para planejar migração.

```rust showLineNumbers
fn responsavel(&self, chave: &str) -> Option<&str> {
    if self.pontos.is_empty() {
        return None;
    }
    let alvo = hash(chave.as_bytes());
    self.pontos
        .range(alvo..)
        .next()
        .or_else(|| self.pontos.iter().next())
        .map(|(_, dono)| dono.as_str())
}
```

## Planejar a migração e mudar membros

Quando um membro entra ou sai, o anel muda **antes** de os dados físicos
mudarem. O plano de rebalanceamento é uma lista de operações
`(chave, dono_antigo, dono_novo)` que o operador (ou o coordenador) executa
enquanto o cluster continua atendendo. No laboratório, você compara o anel
antes e depois e constrói essa lista ordenada por chave; em um sistema real,
você também precisa:

1. **colocar o nó novo em dia** com snapshot mais sufixo antes de ele receber
   tráfego e votos;
2. **mover uma chave por vez** ou em lotes, mantendo leitura e escrita
   disponíveis e aceitando um período de duplicidade controlada;
3. **confirmar a cópia** no destino antes de remover a origem;
4. **mudar a configuração de membros** de forma coordenada, evitando duas
   configurações concorrentes que poderiam eleger maiorias incompatíveis.

O Raft original tem uma regra conservadora de mudança de membros: o cluster
passa por uma configuração conjunta (`C_old,new`) em que decisões precisam de
maioria nas duas configurações antes de entrar na nova. A ideia é nunca
trocar a definição de quórum de uma vez de forma que dois grupos diferentes
possam se considerar maioria ao mesmo tempo. Em um sistema de produção, essa
parte é tão delicada que normalmente vem de uma biblioteca de consenso
testada.

```mermaid
flowchart LR
    accTitle: Anel com nos virtuais e migracao ao adicionar membro
    accDescr: Um anel contem pontos virtuais de no-a, no-b e no-c. Quando no-d entra, ele coloca novos pontos no anel. Apenas as chaves cujo primeiro ponto sucessor passa a ser um ponto de no-d mudam de dono, e o plano de migracao lista essas chaves.
    A["no-a#0"] --> B["no-b#0"]
    B --> C["no-c#0"]
    C --> A
    D["no-d#0 (novo)"] -.->|"assume intervalo vizinho"| B
    K["chave sku-123"] -->|"primeiro ponto a direita"| D
```

## Exemplo executável

O exemplo compara 1 vnode e 100 vnodes por nó, adiciona um quarto nó e remove
um nó, mostrando a distribuição de 1200 chaves e quantas chaves migraram:

<InteractiveCodeSnippet
    src="code/mod27/consistent_hashing.rs"
    allowExecute={true}
    allowEdit={true}
/>

Saída:

```text
3 nos, 1 vnode cada: {"no-a": 344, "no-b": 654, "no-c": 202}
3 nos, 100 vnodes cada: {"no-a": 386, "no-b": 422, "no-c": 392}
mesma chave sempre no mesmo no=true
adicionar no-d: chaves_migradas=295 de 1200 (24.6%) distribuicao={"no-a": 256, "no-b": 346, "no-c": 303, "no-d": 295}
remover no-b: chaves_migradas=346 de 1200 (28.8%)
distribuicao apos remover no-b: {"no-a": 395, "no-c": 404, "no-d": 401}
```

O que observar:

- **Sem vnodes o equilíbrio é ruim:** com um ponto por nó, `no-b` ficou com
  654 das 1200 chaves, mais que o dobro de `no-c`. Isso não é bug do hash:
  é o intervalo aleatório do anel.
- **Com 100 vnodes o equilíbrio melhora:** os três nós ficam perto de 400
  chaves cada, porque cada nó tem muitos intervalos pequenos espalhados.
- **Mesma chave, mesmo dono:** consultar o responsável várias vezes para a
  mesma chave devolve o mesmo nó, enquanto o anel não muda.
- **Adicionar `no-d`:** só 295 chaves migram (24,6%, perto de 1/4 esperado
  para 4 nós), e todas vão para o nó novo. É o efeito de inserir pontos no
  anel sem mudar `hash % N`.
- **Remover `no-b`:** migram 346 chaves, exatamente as que pertenciam a
  `no-b`; as outras continuam nos seus donos. O plano de migração é ordenado
  e determinístico para o mesmo conjunto de chaves e anéis.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| usar `hash(chave) % N` com membros variáveis | mudança de membro remapeia quase todas as chaves | usar anel de consistent hashing |
| um único ponto virtual por nó | distribuição muito desigual | usar dezenas ou centenas de vnodes por nó |
| considerar o anel como fonte de verdade dos dados | chave pode ficar sem dono durante migração | executar plano de migração com cópia e confirmação |
| adicionar nó já com tráfego antes de sincronizar | escritas antigas ou ausentes no novo membro | catch-up por snapshot mais sufixo antes de mudar o anel |
| mudar dois membros ao mesmo tempo | quóruns incompatíveis e risco de split-brain | mudar um membro por vez ou usar configuração conjunta |
| ordenar mal os pontos do anel | responsável errado ou busca linear | manter pontos em `BTreeMap` ordenado |
| ignorar colisão de pontos | um vnode sobrescreve outro silenciosamente | aceitar como caso raro ou usar hash mais largo com tratamento explícito |

## Resumo

- Consistent hashing coloca nós e chaves no mesmo anel; o responsável é o
  primeiro ponto de nó à direita do hash da chave.
- Nós virtuais espalham cada nó em vários pontos do anel e melhoram o
  equilíbrio sem aumentar a fração de chaves migradas além do esperado.
- Adicionar ou remover um membro move só a fatia vizinha; o plano de migração
  deve ser ordenado, confirmado no destino e acompanhado de catch-up do nó.
- Mudanças de membros em consenso exigem cuidado extra: o novo nó precisa
  estar atualizado e a configuração não pode trocar de quórum de forma
  ambígua.

A última aula junta operação de membros, um cluster em `localhost` e os testes
de segurança que verificam se todas essas regras continuam valendo:
[Operação de membros, cluster em localhost e testes](./5-operacao-membros-testes-seguranca.md).

<LessonComplete
    moduleId="rust-advanced-module-9"
    lessonId="4-consistent-hashing-rebalanceamento"
/>
