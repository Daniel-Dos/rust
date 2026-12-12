---
sidebar_position: 3
sidebar_label: Estado compartilhado
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Estado compartilhado

## Objetivo

Ao final desta aula, você será capaz de:

- proteger estado mutável com `Arc<Mutex<T>>` e explicar o papel do guard;
- escolher entre `Mutex` e `RwLock` pelas leituras e escritas reais do seu
  código;
- limitar o escopo do guard, nunca segurá-lo durante I/O;
- decidir o que fazer quando um `lock()` devolve poisoning;
- evitar deadlock com uma ordem global de locks.

## O problema: estado que não viaja por canal

Alguns estados são compartilhados por natureza: o estoque em memória do
catálogo enquanto workers importam, um contador de progresso que todos
incrementam. Canal resolveria, mas com um intermediário dono do estado
fazendo round-trip por mensagem. O modelo idiomático é:

- **`Arc<T>`** reparte a *posse* entre threads (o `Rc` atômico);
- **`Mutex<T>`**serializa o *acesso*, quem tem o guard, mexe; quem não tem,
  espera.

Diferente de Java (`synchronized`/`ReentrantLock`) ou Go (`sync.Mutex` com
`Lock()`/`Unlock()` manual), aqui o compilador **força** o protocolo: não dá
para acessar o valor sem `lock()`, e o guard libera o lock no `drop`, é
impossível esquecer de liberar. O preço é que o escopo do guard vira uma
decisão de design, como veremos.

## O guard e o escopo do lock

`lock()` devolve `Result<MutexGuard<'_, T>, PoisonError<MutexGuard<'_, T>>>`. Enquanto o
guard vive, só a sua thread entra. Guard como **temporário**
(`*m.lock().unwrap() += 1;`) vive até o fim da linha; guard nomeado vive até
sair de escopo. A regra prática:

> Segure o guard só pelo tempo de mexer no dado. Copie o que precisa,
> **solte o guard**, faça I/O e chamadas lentas, e só então pegue o lock de
> novo para gravar o resultado.

Segurar o guard durante uma leitura de rede ou de disco bloqueia **todas**
as outras threads pelo tempo do I/O, e se esse I/O, por qualquer caminho,
tentar pegar o mesmo lock (callback, log estruturado sobre o mesmo estado),
você construiu um deadlock com as próprias mãos.

## `Mutex` vs `RwLock`

| | `Mutex<T>` | `RwLock<T>` |
| --- | --- | --- |
| Libera | 1 thread por vez, leitura ou escrita | vários leitores, **ou** 1 escritor |
| API | `lock()` | `read()` / `write()` |
| Melhor quando | maioria das operações escreve, ou leitura é curta | leituras dominam **e** são longas o bastante para competir |
| Custo/risco | simples e previsível | mais caro por lock; a política de prioridade leitor/escritor depende do SO, escritor pode esperar |

`RwLock` não é "o Mutex melhor": se o seu uso é 90% escrita, ele só adiciona
complexidade; se a leitura é um `i32` copiado em nanossegundos, a contenção é
irrelevante. Meça (Módulo 08) antes de trocar.

## Exemplo: contador com Mutex, leituras com RwLock

<InteractiveCodeSnippet
    src="code/mod11/estado-compartilhado.rs"
    allowExecute={true}
    allowEdit={true} />

```text
contador (4 threads x 10): 40
leituras concorrentes: [8, 8, 8] (soma = 8)
soma após a escrita: 10
```

Note que no contador o guard é **temporário**: cai no fim de cada linha, por
isso outras threads avançam entre um incremento e outro sem brigar pelo
escopo inteiro do loop.

## Poisoning: quando o panic acontece segurando o lock

Se uma thread entra em panic **segurando** o guard, o `Mutex` fica
*poisoned*: o dado pode estar no meio de uma operação, com invariante
quebrada. `lock()` passa a devolver `Err(PoisonError)`, que carrega o guard
dentro. O `unwrap()` dos exemplos antigos simplesmente propaga o panic para
quem tentou ler, decisão defensável ("se quebrou, quebre junto"), mas é
uma decisão, não um padrão obrigatório.

Recuperar é possível e explícito: `into_inner()` devolve o guard para você
inspecionar/restaurar o dado e, se ele estiver consistente de novo,
`lock.clear_poison()` (método do `Mutex`/`RwLock`, chamado com o guard
ainda vivo) limpa o estado. Sem esse passo, o próximo `lock()` continua
devolvendo `Err`:

```rust showLineNumbers
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let lock = Arc::new(Mutex::new(0));
    let lock2 = Arc::clone(&lock);

    // Esta thread cai segurando o guard: o mutex fica poisoned.
    let _ = thread::spawn(move || {
        let _guard = lock2.lock().unwrap();
        panic!("falha segurando o lock");
    })
    .join();

    // Recuperação deliberada: into_inner devolve o guard mesmo poisoned.
    let mut guard = match lock.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    *guard += 1;
    // Invariante restaurado: limpe o poison no Mutex, com o guard vivo.
    // Sem isto, o próximo lock() voltaria a devolver Err.
    lock.clear_poison();
    println!("recuperado: {guard}");
}
```

```text
recuperado: 1
```

(A linha `thread '<unnamed>' panicked ...` vai para o `stderr`, é o panic
da thread trabalhadora sendo reportado, não um erro do programa.)

Recuperar sem restaurar o invariante é varrer sujeira para debaixo do
tapete: só use `into_inner()`/`lock.clear_poison()` quando você sabe por que o
valor ainda é válido (por exemplo, a escrita é atômica por construção:
escreve o campo inteiro de uma vez).

## Deadlock e lock ordering

Com um lock só, deadlock é difícil. Com **dois** locks, basta ordem
inconsistente:

```text
Thread A: pega L1 → tenta L2
Thread B: pega L2 → tenta L1
Resultado: A espera B, B espera A. Para sempre.
```

A correção é uma **ordem global única** (por exemplo: locks sempre na ordem
em que aparecem nesta lista, em toda thread do programa):

```rust showLineNumbers
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // Ordem global do programa: estoque (L1) sempre antes de auditoria (L2).
    let estoque = Arc::new(Mutex::new(0));
    let auditoria = Arc::new(Mutex::new(0));

    thread::scope(|s| {
        for _ in 0..2 {
            // Dentro do scope, emprestar o Arc é suficiente: sem clone nem move.
            s.spawn(|| {
                // Em toda thread, a ordem é estoque, depois auditoria.
                let mut e = estoque.lock().unwrap();
                let mut a = auditoria.lock().unwrap();
                *e += 1;
                *a += 1;
            });
        }
    });

    println!(
        "estoque: {}, auditoria: {}",
        estoque.lock().unwrap(),
        auditoria.lock().unwrap()
    );
}
```

```text
estoque: 2, auditoria: 2
```

Duas defesas complementares:

- **Um lock por invariante.** Se dois dados andam juntos, proteja-os com o
  mesmo `Mutex` (uma struct) em vez de dois locks coordenados na mão.
- **Não segure um guard durante I/O nem enquanto chama código de
  terceiros.** Faça a parte lenta sem o guard e só pegue locks na ordem
  global; depois de pegar outro lock, reavalie o dado, ele pode ter
  mudado enquanto você esperava.

:::info[Guard não viaja bem]
`MutexGuard` não é `Send`: você não pode mandar um guard para outra thread
(o Módulo 10 do básico mostrou esse guard sendo barrado ao atravessar um
`await`). Código que precisa montar um
valor e entregá-lo a outra thread copia o dado para fora do guard e solta o
lock antes.
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| Guard segurado em I/O | todas as threads param durante rede/disco | copie, solte, faça I/O, relogue |
| Ordem de locks invertida | deadlock entre threads | ordem global única documentada |
| Dois locks, um invariante | estados inconsistentes entre os dois | um `Mutex` só, com a struct dos dois dados |
| `unwrap()` em todo `lock()` | um panic vira cascata silenciosa | decida: propagar ou recuperar com `into_inner()` |
| `RwLock` para tudo | overhead sem ganho, escritor faminto | `Mutex` primeiro; meça antes de trocar |
| Guard é RAII (libera no drop) | achar que precisa liberar manualmente depois da função | escopo `{}` curto ou `drop(guard)` explícito |

</div>
<div className="col col--5">

<LessonFigure
    name="erros"
    alt="Ferris diante de uma placa de erro, representando poisoning e deadlock em locks mal utilizados."
    caption="Panic segurando o lock vira poisoning; ordem global de locks evita deadlock."
    size="medium"
/>

</div>
</div>

## Resumo

- `Arc` reparte posse; `Mutex`/`RwLock` serializam acesso, e o tipo
  impede acessar o dado sem o guard.
- Guard vive até o fim do escopo (ou da linha, se temporário): segure só
  para mexer no dado, nunca durante I/O.
- `RwLock` só compensa com leituras dominantes e longas; prioridade
  leitor/escritor varia por SO.
- Panic segurando o lock = poisoning. `unwrap()` propaga; `into_inner()` +
  `lock.clear_poison()` recuperam **quando o invariante é restaurável**.
- Deadlock se evita com ordem global de locks e um lock por invariante.

<LessonComplete
    moduleId="rust-middle-module-1"
    lessonId="3-estado-compartilhado"
/>

Para contadores e flags simples, lock é martelo grande. Próxima aula:
[Atomics e coordenação](./4-atomics-coordenacao.md).
