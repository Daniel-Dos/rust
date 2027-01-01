---
sidebar_position: 3
sidebar_label: 3. Filas e lock-free
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Estruturas lock-free e filas limitadas

## Objetivo

- diferenciar wait-free, lock-free e obstruction-free sem propaganda;
- entender por que capacidade e backpressure fazem parte do contrato de uma
  fila;
- comparar `std::sync::mpsc::sync_channel`, `crossbeam_queue::ArrayQueue`,
  `flume` e `arc_swap` pelo problema que resolvem;
- decidir entre implementar uma estrutura lock-free e usar uma crate testada;
- aplicar a escolha no ator de importação do `armazem`.

<LessonFigure
    name="rapido"
    alt="Ferris em uma esteira rolante com caixas entrando por uma comporta limitada, representando uma fila com capacidade máxima e backpressure."
    caption="Fila limitada é uma decisão de fluxo: quando enche, alguém precisa desacelerar ou receber recusa explícita."
    size="small"
    align="right"
/>

Até aqui as operações atômicas foram sobre um valor. Em sistemas reais, threads
também precisam trocar mensagens: um produtor entrega uma chave e um valor, um
consumidor grava, e alguém precisa saber se deu certo. A pergunta não é “qual é
a fila mais rápida?”, mas **quem pode bloquear, quem pode recusar, quem drena e
qual garantia de progresso o resto do sistema assume**.

## Progresso e linearizabilidade

As garantias de progresso descrevem quem consegue terminar sob contenção,
não são sinônimos de desempenho:

| Garantia | O que promete | Exemplo |
| --- | --- | --- |
| wait-free | toda operação termina em passos finitos, independentemente das outras threads | `fetch_add` em um contador |
| lock-free | alguma thread faz progresso no sistema; uma thread específica pode ficar para trás | fila CAS com laço de retry |
| obstruction-free | uma thread faz progresso se rodar sozinha o suficiente | algoritmos com fallback para lock |
| bloqueante | a thread pode dormir até outra liberar o recurso | `Mutex`, `sync_channel` |

Lock-free é uma garantia do **sistema**, não de cada chamada. Um laço CAS pode
girar muitas vezes enquanto outra thread vence a corrida; isso é aceitável
quando o algoritmo é livre de deadlock, mas não é mágica de desempenho.

Além do progresso, uma fila concorrente precisa ser **linearizável**: cada
`push` e `pop` parece acontecer instantaneamente em algum ponto entre a chamada
e o retorno, respeitando a ordem observada. Uma operação composta (“inserir em
duas chaves” ou “remover da fila e gravar no mapa”) não herda essa atomicidade
só porque cada passo individual é lock-free. No `armazem`, a operação de
negócio continua sendo a porta `Armazem`, e a fila é apenas transporte.

## Capacidade é contrato

Uma fila sem limite aceita `push` para sempre; se o consumidor estiver lento, a
memória cresce até o processo morrer. Uma fila limitada força uma política
quando enche:

- **bloquear o produtor** até abrir vaga (`send` em `sync_channel`);
- **recusar a operação** na hora (`try_send`, `ArrayQueue::push`);
- **descartar o item mais antigo** (policy de ring buffer, como `force_push`);
- **crescer** (fila ilimitada, aceitando o risco).

Nenhuma dessas políticas é “a correta” em abstrato; a correta é a que combina
com o chamador. A CLI do `armazem` pode bloquear, porque é interativa e
sequencial. Um servidor com timeout provavelmente prefere recusar e devolver
erro rápido. O que não pode é a fila crescer sem ninguém perceber.

## Canal limitado com `std`

O `sync_channel(capacidade)` da biblioteca padrão cria um canal com buffer
limitado: `send` bloqueia quando o buffer está cheio, `try_send` devolve
`TrySendError::Full` sem esperar, e `recv` bloqueia quando está vazio. Há um
único `Receiver`, o que casa com a topologia de ator em que um worker é dono
dos dados.

<InteractiveCodeSnippet
    src="code/mod20/fila-limitada.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
enfileirado: 10
enfileirado: 20
fila cheia: 30 recusado
recebido: 10
recebido: 20
recebido: 30
```

Observe a sequência: com capacidade 2, o terceiro `try_send` falha com `Full`
devolvendo o valor. Depois de duas leituras, a vaga reaparece e o mesmo valor
passa. O `Full` não é um erro interno nem perda de dado: é a política de
backpressure aparecendo no tipo.

## Fila lock-free com `crossbeam-queue`

O `ArrayQueue` do crate `crossbeam-queue` é uma fila MPMC de capacidade fixa,
alocada na construção e implementada com operações atômicas. `push` devolve
`Err(valor)` quando está cheia; `pop` devolve `None` quando está vazia. Não há
bloqueio nem alocação por operação, o que a torna adequada quando o produtor
não pode dormir e a política é recusar.

<InteractiveCodeSnippet
    src="code/mod20/fila-crossbeam.rs"
    allowExecute={false}
    allowEdit={true} />

Como o snippet depende de uma crate externa, rode localmente com
`crossbeam-queue = "0.3"` no `Cargo.toml` (o projeto
[`lets-rust-codigo/avancado/mod20`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod20)
já inclui a dependência nas aulas).

Saída esperada:

```text
push 1: ok
push 2: ok
push 3: ok
push 4: fila cheia
pop: Some(1)
pop: Some(2)
push 4: Ok(())
pop: Some(3)
pop: Some(4)
pop: None
```

`ArrayQueue::new(capacidade)` entra em panic se a capacidade for zero ou
grande demais para o tipo; valide a configuração antes. Para uma fila
ilimitada, o crate oferece `SegQueue`, mas ilimitada não combina com
backpressure: só use quando o produtor tiver outro limite a montante.

## Um mapa de decisão

Use o seu padrão de acesso (quantos produtores/consumidores, bloqueio ou
recusa, fechamento) para escolher a ferramenta:

| Necessidade | Ferramenta provável | Por quê |
| --- | --- | --- |
| um consumidor, backpressure bloqueante, encerrar e drenar | `std::sync::mpsc::sync_channel` | vem da std, fecha quando os `Sender` somem, integra com ator |
| um consumidor, recusar quando cheia, sem bloquear | `ArrayQueue` (ou `try_send`) | `push`/`pop` atômicos e política explícita de recusa |
| vários consumidores no mesmo canal | `flume` ou `crossbeam-channel` | canais MPMC com `recv` concorrente e ferramentas de seleção |
| trocar uma configuração/índice quase imutável sem lock | `arc-swap` | leitores carregam um `Arc` atual publicado atomicamente; escritores trocam o handle |
| fila de prioridade ou atraso | crate especializada | a estrutura precisa de ordenação, não só FIFO |

`flume` oferece canais MPMC com API bloqueante e recursos como `select!`; é uma
alternativa quando o `mpsc` de um receptor só não basta. `arc_swap` não é fila:
ele resolve **publicação de snapshots**: por exemplo, trocar toda a
configuração do `armazem` de uma vez enquanto leitores continuam servindo, sem
copiar o estado a cada leitura. Escolha a ferramenta pelo padrão de acesso, não
pelo benchmark de outro problema.

## Implementar ou usar uma crate?

Implementar uma fila lock-free “de produção” é um projeto de pesquisa:
recuperação de memória (epochs, hazard pointers ou `Arc` com custo), ABA,
progresso sob contenção e compatibilidade de memória. A lista a seguir resume
quando faz sentido escrever a sua:

- **estude** para entender CAS, ABA e linearizabilidade, como nesta aula;
- **implemente** quando a estrutura tem um requisito que nenhuma crate atende
  e você tem testes de modelo, fuzzing e perfil para sustentar;
- **use** uma crate madura quando o problema é comum;
- **não escreva** uma fila lock-free só para evitar um `Mutex` curto sem medir
  a contenção e sem medir o ganho.

No `armazem`, o ator de importação não precisa de fila lock-free. O consumidor
é único, a operação é serializada pelo próprio ator e o que importa é ter
fechamento, dreno e confirmação bem definidos. Por isso o laboratório usa
`sync_channel` da std com capacidade validada.

## No `armazem`: o ator de importação

A crate `armazem-import` nasce no Módulo 02 com um contrato pequeno:

```rust showLineNumbers
pub struct Importador {
    tx: Option<SyncSender<Mensagem>>,
    worker: Option<JoinHandle<()>>,
}

impl Importador {
    pub fn novo(
        armazem: Arc<dyn Armazem>,
        capacidade: usize,
        metricas: Metricas,
    ) -> Resultado<Self> { /* valida 1..=1024 e cria o sync_channel */ }

    pub fn importar(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        self.enfileirar_bloqueante(chave, valor)?.aguardar()
    }

    pub fn tentar_importar(
        &self,
        chave: Chave,
        valor: Valor,
    ) -> Resultado<Confirmacao> { /* try_send; Full vira Sobrecarga */ }

    pub fn encerrar(&mut self) -> Resultado<()> { /* fecha e faz join */ }
}
```

As duas entradas cobrem as duas políticas de backpressure:

- `importar` usa `send` e espera a confirmação. Se a fila estiver cheia, a
  chamada bloqueia até abrir vaga; é o caminho da CLI, que quer resultado
  determinístico por comando.
- `tentar_importar` usa `try_send` e devolve `ErroArmazem::Sobrecarga` quando a
  fila está cheia. O teste da crate bloqueia o worker artificialmente para
  provar que a terceira mensagem é recusada sem espera.

Cada `Mensagem` carrega um `SyncSender<Resultado<()>>` de capacidade 1 para a
confirmação. Esse canal de resposta é independente do canal de comandos; o
worker não fica preso se o chamador desistir de esperar. No erro de inserção,
o contador `importados` não sobe; no sucesso, o store já contou a inserção e o
ator conta a importação.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| `mpsc::channel()` ilimitado no caminho quente | memória cresce e latência explode | `sync_channel` com capacidade medida |
| `try_send` ignorando `Full` | perda silenciosa de itens | tratar `Full` como recusa explícita e contar erro |
| `Receiver` em lock e `recv` segurando o lock | deadlock ou serialização desnecessária | o ator é dono do `Receiver`; não compartilhe |
| esquecer de fechar o canal no shutdown | worker nunca termina | dropar os `Sender` e fazer `join`; drenar antes |
| usar `ArrayQueue` achando que uma operação composta é atômica | estado intermediário entre chaves | transação/porta no domínio; fila só transporta |
| implementar fila lock-free para fugir de um `Mutex` sem medir | complexidade e bugs sem ganho | medir contenção; começar com lock, sharding ou ator |

## Resumo

- Lock-free é progresso do sistema; linearizabilidade é a ilusão de operação
  atômica. Nenhum dos dois estende uma transação de negócio.
- Fila limitada transforma sobrecarga em política: bloqueie, recuse, descarte
  ou cresça: escolha explicitamente.
- `sync_channel` é a opção direta para um consumidor com backpressure;
  `ArrayQueue` serve para recusa sem bloqueio; `flume` brilha com MPMC;
  `arc_swap` publica snapshots imutáveis.
- Implemente estrutura lock-free para aprender ou para requisito real; use
  crates testadas para produção.
- No `armazem`, o ator de importação usa `sync_channel` e expõe `importar`
  (bloqueante) e `tentar_importar` (`Sobrecarga`), com dreno no `encerrar`.

<LessonComplete
    moduleId="rust-advanced-module-2"
    lessonId="3-lock-free-filas-limitadas"
/>

Com filas resolvidas, falta distribuir o estado entre shards e coordenar o ator
com o restante do sistema: [Sharding, atores e contenção](./4-sharding-atores-contencao.md).
