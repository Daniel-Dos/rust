---
sidebar_position: 2
sidebar_label: Testes de integração
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Testes de integração

Teste unitário olha para dentro do módulo. Teste de integração olha para o
crate como um usuário externo: só a API pública, exatamente como outro projeto
faria. Em Rust, eles vivem na pasta `tests/`, ao lado de `src/`.

## Objetivo

Ao final desta aula, você será capaz de:

- criar testes em `tests/` e explicar por que cada arquivo é um crate;
- importar a biblioteca com `use nome_do_crate::...`;
- compartilhar helpers com `tests/common/mod.rs`;
- rodar um arquivo específico com `cargo test --test nome`;
- marcar testes lentos com `#[ignore]` e rodá-los com `--ignored`;
- ver a saída com `-- --nocapture` e controlar threads com
  `-- --test-threads=1`;
- diferenciar teste unitário de integração.

## A pasta `tests/`

```text showLineNumbers
crud-core/
├── src/
│   ├── lib.rs
│   └── repositorio.rs
├── tests/
│   ├── common/
│   │   └── mod.rs
│   └── repositorio.rs
└── Cargo.toml
```

Cada arquivo `.rs` diretamente em `tests/` vira um **crate separado**, compilado
apenas sob `cargo test`. Por isso:

- o teste precisa importar a biblioteca: `use crud_core::...`;
- não existe `use super::*`;
- só a API `pub` é acessível;
- não é preciso `#[cfg(test)]` no arquivo, porque ele só é compilado em teste.

## Um teste de integração

<InteractiveCodeSnippet
    src="code/mod9/testes-integracao.rs"
    allowExecute={false}
    allowEdit={false} />

O `mod common;` importa o helper do subdiretório. O uso é o mesmo de um módulo
normal, mas o Cargo trata `tests/common/mod.rs` de forma especial: ele **não**
vira um crate de teste próprio.

<InteractiveCodeSnippet
    src="code/mod9/tests-common-mod.rs"
    allowExecute={false}
    allowEdit={false} />

Se você usasse `tests/common.rs`, o Cargo o compilaria como um crate de teste
vazio e ele apareceria na saída com `running 0 tests`. Por isso a convenção é
`tests/common/mod.rs`.

## Unitário versus integração

| Aspecto | Unitário | Integração |
| --- | --- | --- |
| Local | dentro de `src/` | `tests/` |
| Visibilidade | privada e pública | só API pública |
| Compilação | módulo do mesmo crate | crate separado |
| Foco | unidade isolada | partes trabalhando juntas |
| `#[cfg(test)]` | necessário | desnecessário |

Um projeto saudável tem os dois. O unitário aponta a função com defeito; o de
integração garante que o contrato público continua funcionando.

:::info[Binários e testes de integração]
Só bibliotecas expõem funções para integração. Se o pacote só tem `main.rs`,
não há o que importar em `tests/`. Por isso a lógica deve morar em `lib.rs` e o
binário apenas orquestrar, como visto no Módulo 08.
:::

## Rodando um arquivo específico

O nome do arquivo (sem `.rs`) é o nome do target de teste:

```bash showLineNumbers
cargo test --test repositorio
```

Isso roda só `tests/repositorio.rs`, ignorando unitários e doc tests.

## Testes lentos e `#[ignore]`

`#[ignore]` marca um teste para não rodar por padrão. Útil para integração com
banco, rede ou cargas grandes:

```rust showLineNumbers
#[test]
#[ignore = "precisa de banco local"]
fn importa_base_real() {
    // ...
}
```

Para rodar só os ignorados:

```bash showLineNumbers
cargo test -- --ignored
```

Para rodar todos, inclusive os ignorados:

```bash showLineNumbers
cargo test -- --include-ignored
```

## Saída, threads e ordem

O harness captura a saída dos testes para manter o relatório legível. Para ver
os `println!`:

```bash showLineNumbers
cargo test -- --nocapture
```

Os testes rodam em paralelo por padrão. Se precisar de execução serial (por
exemplo, um recurso global), use:

```bash showLineNumbers
cargo test -- --test-threads=1
```

Prefira, porém, projetar testes independentes. Ordem e estado compartilhado
produzem falhas intermitentes que ninguém consegue reproduzir.

Saída típica de um teste de integração:

```text
running 2 tests
test insere_e_busca_produto ... ok
test carga_grande ... ignored, exemplo de teste lento, rode com -- --ignored

test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out
```

## `dev-dependencies`

Crates usadas só nos testes entram em `[dev-dependencies]`:

```toml showLineNumbers
[dev-dependencies]
tempfile = "3"
rstest = "0.23"
proptest = "1"
```

Elas não são compiladas para o binário final nem propagadas para quem depende
do pacote. Você vai usá-las na aula 4.

<InteractiveCodeSnippet
    src="code/mod9/fixtures-tabela.rs"
    allowExecute={false}
    allowEdit={false} />

## Erros comuns

| Erro | Mensagem | Correção |
| --- | --- | --- |
| Importar item privado | `E0603: ... is private` | exponha na API pública ou teste como unitário |
| Nome com hífen | `unresolved import crud-core` | use `crud_core` |
| Helper aparece como teste | `running 0 tests` para `common` | mova para `tests/common/mod.rs` |
| Teste depende de ordem | falha intermitente | remova estado compartilhado |
| `--nocapture` no lugar errado | argumento interpretado pelo Cargo | use depois de `--` |

## Resumo

- `tests/` contém testes de integração, um crate por arquivo.
- Importe a biblioteca pelo nome do crate.
- Helpers vão em `tests/common/mod.rs`.
- `--test nome` roda um arquivo; `#[ignore]` + `--ignored` separa os lentos.
- `--nocapture` mostra a saída; `--test-threads=1` serializa.
- Integração valida o contrato público; unitário isola a unidade.

<LessonComplete
    moduleId="rust-basic-module-9"
    lessonId="2-testes-integracao"
/>

A seguir, os exemplos da documentação entram na suíte:
[doc tests](./3-doc-tests.md).
