---
sidebar_position: 4
sidebar_label: Fixtures e padrões
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Fixtures e padrões

Depois de algumas dezenas de testes, o problema deixa de ser escrever
asserções e passa a ser **montar o cenário**. Esta aula mostra padrões para
reduzir repetição sem esconder o que o teste verifica.

## Objetivo

Ao final desta aula, você será capaz de:

- criar builders e fixtures reutilizáveis;
- usar `tempfile` para testes que tocam o sistema de arquivos;
- devolver `Result` de um teste e usar `?`;
- escrever testes orientados a tabela;
- substituir dependências por fakes via trait;
- reconhecer quando `rstest` e `proptest` ajudam;
- evitar estado compartilhado e dependência de ordem.

## Builders

Um builder evita repetir todos os campos em cada cenário. O `fixtures-demo`
abaixo monta pedidos com valores padrão e sobrescreve só o que importa:

<InteractiveCodeSnippet
    src="code/mod9/fixtures-demo.rs"
    allowExecute={true}
    allowEdit={true} />

O builder usa o padrão *fluente*: cada método consome `self` e devolve `Self`.
Isso deixa o teste declarativo. Em projetos maiores, vale ter um
`impl Default` ou um construtor `pedido_valido()` como fixture base.

## Testes orientados a tabela

Quando a regra é a mesma e só mudam entradas e saídas, uma tabela é mais
legível que vários testes quase idênticos:

<InteractiveCodeSnippet
    src="code/mod9/fixtures-tabela.rs"
    allowExecute={false}
    allowEdit={false} />

Dois cuidados:

- use uma mensagem com o índice ou a entrada para saber qual caso falhou;
- não transforme a tabela em desculpa para testar coisas diferentes na mesma
  função.

## `Result` como retorno

Um teste pode devolver `Result<(), E>`. Isso permite usar `?` e evita
`unwrap` espalhado:

```rust showLineNumbers
#[test]
fn le_arquivo_de_configuracao() -> Result<(), Box<dyn std::error::Error>> {
    let texto = std::fs::read_to_string("config.toml")?;
    assert!(texto.contains("versao"));
    Ok(())
}
```

O teste falha se qualquer `?` devolver `Err`. Não combine `Result` com
`#[should_panic]`: escolha um estilo.

## `tempfile` para I/O

Teste que escreve em disco não deve usar um caminho fixo. `tempfile` cria um
diretório temporário que se limpa ao sair do escopo:

```rust showLineNumbers
// Cargo.toml
// [dev-dependencies]
// tempfile = "3"

use std::fs;

#[test]
fn persiste_e_relê() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let caminho = dir.path().join("dados.txt");

    fs::write(&caminho, b"teclado")?;
    let conteudo = fs::read_to_string(&caminho)?;

    assert_eq!(conteudo, "teclado");
    Ok(())
}
```

O `dir` é removido quando o teste termina, mesmo em falha. Se você precisa do
caminho depois do escopo, chame `dir.keep()`, mas lembre de limpar.

:::info[Crate externa]
`tempfile` é uma `dev-dependency` e não roda no Playground. O bloco acima é
estático; em um projeto local, rode `cargo test` normalmente.
:::

## Fakes via trait

Mockar em Rust costuma ser mais simples com um **fake**: uma implementação de
teste do mesmo trait. O código de produção depende do trait, e o teste injeta
outra implementação.

O trait abaixo é **ilustrativo** e não é o `Armazenamento` do Módulo 08: aquele
guarda `Produto` e lista o catálogo, enquanto este simula um armazenamento de
texto com `id` e `nome`. O padrão é o mesmo; a interface muda conforme o
domínio.

```rust showLineNumbers
pub trait ArmazenamentoTexto {
    fn salvar(&mut self, id: u32, nome: &str) -> Result<(), String>;
    fn buscar(&self, id: u32) -> Option<&str>;
}

// Implementação de teste que falha de propósito.
struct ArmazenamentoQuebrado;

impl ArmazenamentoTexto for ArmazenamentoQuebrado {
    fn salvar(&mut self, _id: u32, _nome: &str) -> Result<(), String> {
        Err("disco cheio".to_string())
    }

    fn buscar(&self, _id: u32) -> Option<&str> {
        None
    }
}

fn cadastrar(
    armazenamento: &mut impl ArmazenamentoTexto,
    id: u32,
    nome: &str,
) -> Result<(), String> {
    armazenamento.salvar(id, nome)
}

#[test]
fn propaga_erro_do_armazenamento() {
    let mut armazenamento = ArmazenamentoQuebrado;
    let resultado = cadastrar(&mut armazenamento, 1, "Item");
    assert_eq!(resultado, Err("disco cheio".to_string()));
}
```

Isso testa o caminho de erro sem biblioteca de mock. Para interações mais
complexas (verificar chamadas, ordem, argumentos), aí sim considere `mockall`.

## `rstest` e `proptest`

Duas crates opcionais ajudam em casos específicos:

- **`rstest`**: fixtures parametrizadas e casos de teste em tabela com sintaxe
  mais rica que um vetor de tuplas;
- **`proptest`**: gera entradas aleatórias e procura contraexemplos,
  excelente para parsers e invariantes matemáticas.

```rust showLineNumbers
// rstest
#[rstest]
#[case(0.0, 0.0)]
#[case(10.0, 9.0)]
fn desconto(#[case] entrada: f64, #[case] esperado: f64) {
    assert!((calcular(entrada) - esperado).abs() < 1e-9);
}
```

```rust showLineNumbers
// proptest
proptest! {
    #[test]
    fn ida_e_volta(s in ".*") {
        assert_eq!(desserializar(&serializar(&s)), s);
    }
}
```

Ambas entram em `[dev-dependencies]`. Não adote antes de ter um caso que
justifique: tabela e fake resolvem a maioria dos testes de CRUD.

## Estado compartilhado e ordem

Testes rodam em paralelo por padrão. Qualquer estado global mutável, arquivo de
caminho fixo ou variável de ambiente alterada pode fazer um teste afetar outro.

Regras:

- cada teste cria seu próprio cenário;
- use `tempfile` em vez de caminhos fixos;
- não dependa da ordem de execução;
- se precisar serializar, use uma ferramenta de lock ou `--test-threads=1`
  conscientemente, não como muleta.

## Erros comuns

| Erro | Sintoma | Correção |
| --- | --- | --- |
| Caminho fixo em teste de I/O | falha intermitente ou colisão | use `tempfile` |
| Teste altera `std::env` | outros testes quebram | isole ou serialize |
| `unwrap` no teste | mensagem pobre | use `?` ou `expect` |
| Tabela gigante | difícil saber o caso | mensagem com índice |
| Mock demais | teste acoplado à implementação | prefira fake via trait |
| Ordem implícita | passa sozinho, falha na suíte | remova estado compartilhado |

## Resumo

- Builders reduzem repetição e deixam o cenário explícito.
- Tabelas servem para a mesma regra com entradas diferentes.
- Testes podem devolver `Result` e usar `?`.
- `tempfile` isola I/O.
- Fakes via trait substituem mocks na maioria dos casos.
- `rstest` e `proptest` são opcionais para casos específicos.
- Testes independentes não dependem de ordem nem de estado global.

<LessonComplete
    moduleId="rust-basic-module-9"
    lessonId="4-fixtures-e-padroes"
/>

Agora entram as ferramentas que analisam o código sem executá-lo:
[`clippy` e `rustfmt`](./5-clippy-rustfmt.md).
