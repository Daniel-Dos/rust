---
sidebar_position: 2
sidebar_label: O operador ?
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';
import ErrorFlowDiagram from '@site/src/components/ErrorFlowDiagram';

# O operador `?`

Escrever `match` em toda chamada que pode falhar deixa o caminho feliz
escondido. O operador `?` resolve isso: se o valor for `Ok`, ele é extraído; se
for `Err`, a função retorna imediatamente com o erro.

## Objetivo

Ao final desta aula, você será capaz de:

- usar `?` em funções que retornam `Result`;
- explicar a conversão automática de erro via `From`;
- usar `?` em `Option`;
- devolver `Result` no `main` e escolher entre `?` e `map_err`;
- reconhecer os erros de tipo que aparecem quando o retorno não combina.

## O que o `?` faz

Em uma expressão `expr?`, o compilador se comporta como este `match`:

```rust showLineNumbers
match expr {
    Ok(valor) => valor,
    Err(erro) => return Err(From::from(erro)),
}
```

Duas coisas acontecem quando há erro: a função retorna cedo e o erro passa por
`From`. É por isso que o `?` funciona mesmo quando o erro produzido não é
exatamente o erro declarado no retorno.

<InteractiveCodeSnippet
    src="code/mod6/question-mark.rs"
    allowExecute={true}
    allowEdit={true} />

`criar_usuario` devolve `Result<Usuario, ParseIntError>`, e o `parse` devolve
exatamente esse erro. Não há conversão visível, mas ela continua existindo: o
`From<ParseIntError> for ParseIntError` é a identidade.

<ErrorFlowDiagram
    variant="question-mark"
    caption="O operador interrogação separa o valor do erro: Ok segue, Err retorna da função."
/>

## Conversão com `From`

Quando o erro do retorno é diferente do erro da expressão, o `?` chama
`From::from`. Suponha uma função que lê um arquivo e converte o conteúdo em
número:

```rust showLineNumbers
use std::fs;
use std::num::ParseIntError;

#[derive(Debug)]
enum ErroConfig {
    Io(std::io::Error),
    Numero(ParseIntError),
}

impl From<std::io::Error> for ErroConfig {
    fn from(erro: std::io::Error) -> Self {
        ErroConfig::Io(erro)
    }
}

impl From<ParseIntError> for ErroConfig {
    fn from(erro: ParseIntError) -> Self {
        ErroConfig::Numero(erro)
    }
}

fn ler_numero(caminho: &str) -> Result<i64, ErroConfig> {
    let texto = fs::read_to_string(caminho)?;
    let numero = texto.trim().parse()?;
    Ok(numero)
}
```

Sem os dois `impl From`, o compilador recusa o `?` com `E0277`, dizendo que não
há conversão do erro original para `ErroConfig`. A aula 3 aprofunda esse enum.

## `?` em `Option`

O mesmo operador funciona em `Option`: `Some` extrai o valor e `None` retorna
`None` cedo.

<InteractiveCodeSnippet
    src="code/mod6/question-option.rs"
    allowExecute={true}
    allowEdit={true} />

Não misture os dois em uma mesma função: se o retorno é `Result`, o `?` espera
`Result`; se é `Option`, espera `Option`. Misturar gera `E0277`.

## `?` no `main`

`main` pode devolver `Result`. Nesse caso, use `?` normalmente e deixe o runtime
imprimir o erro com `Debug` e sair com código de falha:

```rust showLineNumbers
use std::fs;

fn main() -> Result<(), std::io::Error> {
    let texto = fs::read_to_string("config.txt")?;
    println!("{} bytes", texto.len());
    Ok(())
}
```

O tipo de erro precisa implementar `Debug`, porque é assim que o runtime o
imprime. Para aplicações que usam `anyhow`, o retorno costuma ser
`anyhow::Result<()>`; para código de biblioteca, prefira um erro tipado.

## `?` ou `map_err`?

Use `?` quando a conversão via `From` já existe ou quando você quer deixar o
erro subir. Use `map_err` quando precisa enriquecer o erro naquele ponto:

```rust showLineNumbers
fn ler_idade(texto: &str) -> Result<u8, String> {
    texto
        .parse::<u8>()
        .map_err(|erro| format!("idade inválida: {erro}"))
}
```

`map_err` recebe uma closure, tema do Módulo 07. Por enquanto, leia a assinatura
como "transforme o erro em outra coisa". Em código de aplicação, `anyhow` com
`context` costuma substituir o `map_err` manual.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

O `?` não esconde o tratamento de erro; ele o move para a borda. A função
intermediária só declara o que pode falhar, e quem chama decide o que fazer com
o erro.

Isso mantém o caminho feliz linear e deixa as decisões de recuperação em um
lugar só, normalmente no `main` ou no handler HTTP.

</div>
<div className="col col--5">

<LessonFigure
    name="seguranca"
    alt="Ferris com um escudo, representando a propagação segura de erros com o operador interrogação."
    caption="O ? propaga; a borda decide."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar `?` em função que retorna `()` | `E0277: the ? operator can only be used in a function that returns Result or Option` | mude o retorno ou trate o erro |
| Erro sem `From` compatível | `E0277: the trait bound ... is not satisfied` | implemente `From` ou use `map_err` |
| Misturar `Result` e `Option` | `E0277` | escolha um dos dois no retorno |
| `main` com `Result` sem `Debug` no erro | `E0277: ... doesn't implement Debug` | derive `Debug` no erro |
| Esquecer o `Ok(())` no fim | `E0308: expected Result, found ()` | finalize com `Ok(())` |

## Resumo

- `?` extrai `Ok`/`Some` e retorna `Err`/`None` cedo.
- No erro, o `?` chama `From::from`, permitindo converter tipos.
- `?` funciona em `Result` e em `Option`, mas não misture os dois.
- `main` pode retornar `Result`; o erro precisa de `Debug`.
- `map_err` serve para enriquecer o erro no ponto da chamada.

<LessonComplete
    moduleId="rust-basic-module-6"
    lessonId="2-operador-interrogacao"
/>

Na próxima aula você cria os seus próprios tipos de erro, em vez de depender dos
erros da biblioteca padrão: [erros customizados](./3-erros-customizados.md).
