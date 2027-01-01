---
sidebar_position: 2
sidebar_label: 2. API pública e semver
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Design de API pública e semver

## Objetivo

- decidir o que fica público em uma crate de domínio e o que é detalhe;
- usar newtypes e tipos opacos para impedir estados inválidos na API;
- escolher entre enum fechado, `#[non_exhaustive]` e erro opaco;
- reconhecer as mudanças que quebram compatibilidade semântica (semver);
- saber quando uma trait deve ser selada e quando um parâmetro deve aceitar
  `impl Into<T>`.

<LessonFigure
    name="owner"
    alt="Ferris segurando uma chave e uma placa de contrato, representando uma API pública pequena e validada."
    caption="API pública é um contrato: quanto menor a superfície, menor o custo de manter compatibilidade."
    size="small"
    align="right"
/>

No Módulo 05 intermediário você concentrou invariantes no construtor e separou
DTOs de domínio. Aqui a pergunta é de longo prazo: quais assinaturas você
consegue manter compatíveis enquanto o sistema evolui por vários módulos? Um
tipo como `Chave(String)` com campo público parece prático e transforma cada
mudança de validação em quebra de API.

## Invariantes no construtor

Se `Chave` existe, ela deveria ser sempre válida. A forma mais direta é campo
privado e construtor que devolve `Result`:

```rust showLineNumbers
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chave(String);

impl Chave {
    pub fn nova(texto: impl Into<String>) -> Result<Self, ErroChave> {
        let texto = texto.into();
        if texto.trim().is_empty() {
            return Err(ErroChave::Vazia);
        }
        Ok(Self(texto))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
```

Quem recebe `&Chave` não precisa revalidar: o único jeito de obter uma é
passando pelo construtor (ou por `Clone`/`Deserialize`, que também precisam
respeitar a validação). O compilador transforma uma regra de negócio em
invariante de tipo.

O construtor aceitar `impl Into<String>` é ergonômico para `&str` e `String`,
mas cuidado com o efeito em semver, que não é simétrico:

- trocar `String` por `impl Into<String>` é em geral aditivo (aceita mais
  chamadas), mas pode quebrar casos raros de inferência de tipo ou o uso da
  função como ponteiro `fn(String)`;
- trocar `impl Into<String>` por `String` é breaking para quem chamava com
  `&str` ou `Cow<str>`.

Escolha cedo e trate a assinatura como contrato.

## `#[must_use]`, erros e o que vaza

- `#[must_use]` em funções que produzem um valor importante (construtores,
  `Result`, handles) evita que o chamador ignore silenciosamente um erro ou um
  cálculo.
- Erros públicos devem ser tipos nomeados com `Display` e
  `std::error::Error`, não `String` solta, para permitir `?`, `source()` e
  testes por variante.
- Evite expor `MutexGuard`, tipos de uma crate de I/O ou detalhe de banco na
  assinatura. Se o chamador precisa de um guard para operar, a API não fechou
  a concorrência.

## Enum fechado, `#[non_exhaustive]` e erro de borda

Uma enum pública sem `#[non_exhaustive]` é fechada: acrescentar uma variante em
uma versão minor quebra todo `match` exaustivo fora da crate. Em tipos de erro
e enum de eventos, isso costuma ser um custo alto demais. `#[non_exhaustive]`
obriga consumidores externos a incluir um braço `_`:

```rust showLineNumbers
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroArmazem {
    NaoEncontrado(Chave),
    LimiteExcedido { limite: usize },
    FalhaInterna,
}
```

Dentro da própria crate o `match` continua exaustivo; quem está em outra crate
precisa do curinga. O código abaixo exercita os tipos validados, o erro público
e a mensagem de borda:

<InteractiveCodeSnippet
    src="code/mod19/api-publica.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
chave: sku-42
vazia rejeitada: chave nao pode ser vazia
longa rejeitada: chave tem 33 bytes; limite de 32
erro publico: chave nao encontrada: sku-42
mensagem bruta: recurso nao encontrado
```

A mensagem pública para o cliente HTTP/CLI (`recurso nao encontrado`) é
diferente do `Display` completo do erro. O erro interno pode carregar a chave
para log e diagnóstico; a borda decide o que devolver sem vazar caminho de
arquivo, SQL ou stack trace.

## Trait selada: extensível por você, fechada para fora

Quando uma trait define um conjunto de operações que precisa evoluir sem que
adapters externos implementem métodos arbitrários, use o padrão **sealed
trait**: uma trait privada como supertrait.

```rust showLineNumbers
mod privado {
    pub trait Selada {}
}

pub trait Motor: privado::Selada {
    fn processar(&self, entrada: &[u8]) -> Vec<u8>;
}

#[derive(Debug)]
pub struct MotorMemoria;

impl privado::Selada for MotorMemoria {}

impl Motor for MotorMemoria {
    fn processar(&self, entrada: &[u8]) -> Vec<u8> {
        entrada.to_vec()
    }
}
```

Externamente ninguém consegue implementar `privado::Selada`, então a lista de
implementadores de `Motor` é controlada pela crate. Isso serve para
`Armazem`? **Não** no nosso caso: adapters de armazenamento são justamente o
ponto de extensão e vivem em outra crate, então `Armazem` continua aberta.
Use trait selada para detalhes internos de extensão, não para portas de
arquitetura.

## Semver na prática

O Rust não exige um número de versão para compilar, então a compatibilidade é
uma promessa social do autor. O guia oficial de semver do Cargo trata a API
pública de crates com `1.x`; antes de `1.0`, minor pode quebrar. Mesmo assim,
vale mapear o impacto:

| Mudança | Em geral | Por quê |
| --- | --- | --- |
| adicionar item público | minor | não quebra quem não usa |
| remover/renomear item público | major | referências deixam de compilar |
| adicionar campo a struct pública que pode ser construída com literal | major | literais existentes ficam incompletos |
| adicionar variante a enum público sem `#[non_exhaustive]` | major | `match` exaustivo quebra |
| adicionar método obrigatório a trait pública | major | implementações existentes quebram |
| adicionar método com implementação padrão | minor, com ressalvas | pode colidir com método de nome igual em tipos que implementam a trait |
| mudar `Send`/`Sync`, auto-trait ou bound de tipo público | major | código que dependia do bound deixa de compilar |
| estreitar retorno (`String` → `&'static str`) | major | quem guardava `String` precisa adaptar |
| aumentar a MSRV | minor, mas anunciada | quebra builds em toolchains antigas |

```mermaid
flowchart TD
    accTitle: Árvore de decisão para mudança em API pública
    accDescr: Antes de mudar uma assinatura pública, verifique se é adicionar item novo, mudar comportamento ou alterar tipo existente; adicionar item pode ser minor, alterar tipo ou enum fechado é major, e comportamento deve ser documentado e testado.
    A["Vai mudar API pública?"] --> B{"É só adicionar item?"}
    B -->|Sim| C["Minor, se não houver colisão de nomes"]
    B -->|Não| D{"Muda assinatura, enum fechado ou bound?"}
    D -->|Sim| E["Major: nova versão e nota de migração"]
    D -->|Não| F["Mudança de comportamento: teste, documente e considere opt-in"]
```

Para automatizar a maior parte dessa análise existe `cargo-semver-checks`,
que compara a API pública de duas versões usando rustdoc. Ainda assim, ele não
detecta toda mudança de comportamento: trocar um algoritmo que retorna `Ok`
por outro que retorna `Err` em certo caso não muda assinatura, mas muda o
contrato.

## Erros comuns

| Erro | Efeito | Como evitar |
| --- | --- | --- |
| `pub struct Chave(pub String)` | qualquer crate cria chave inválida | campo privado + construtor validado |
| enum de erro sem `#[non_exhaustive]` | adicionar caso vira breaking | marcar o enum público e documentar o curinga |
| retornar `MutexGuard` | expõe a estratégia de lock e impede troca | copiar o dado ou expor operação na porta |
| trait selada sem necessidade | bloqueia extensão legítima | reserve para detalhes internos de extensão; portas devem ser abertas |
| usar `anyhow::Error` na API pública de biblioteca | cliente perde capacidade de tratar casos | erro tipado na biblioteca; `anyhow` na borda ou binário |
| aumentar MSRV sem aviso | CI de quem consome quebra | registre MSRV no `Cargo.toml` e no changelog |

## Resumo

- Tipos validados por construtor impedem estados inválidos de circular.
- A superfície pública é contrato: esconda dados e detalhes de I/O.
- `#[non_exhaustive]` protege enums de crescimento; trait selada protege
  implementações internas; portas de arquitetura devem permanecer abertas.
- Semver é o efeito observável de assinatura, bounds e comportamento; registre
  decisões e use ferramentas de comparação como apoio.

<LessonComplete
    moduleId="rust-advanced-module-1"
    lessonId="2-design-api-publica-semver"
/>

Com a API desenhada, falta decidir quem é dono do quê quando chamadas cruzam
threads: [Ownership como fronteira de concorrência](./3-ownership-concorrencia.md).
