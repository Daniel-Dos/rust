---
sidebar_position: 1
sidebar_label: 1. Camadas e domínio
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Camadas e domínio puro

## Objetivo

- separar domínio, aplicação, infraestrutura e apresentação;
- reconhecer o que pode depender do quê e onde ficam as regras;
- proteger invariantes com campos privados e construtores validados;
- converter DTO de entrada em tipo de domínio sem levar `serde` para o núcleo.

<LessonFigure
    name="owner"
    alt="Ferris segurando uma chave e cuidando de um conjunto de tipos, representando o domínio como dono das regras."
    caption="O domínio conhece as regras; HTTP e banco são detalhes ao redor."
    size="small"
    align="right"
/>

Hoje o `catalogo-api` valida campos dentro do handler, monta SQL no meio da
regra e lê variáveis de ambiente em qualquer função. Funciona, mas cada teste
precisa de banco e cada mudança de campo mexe em HTTP, validação e persistência
ao mesmo tempo. A saída não é criar pastas: é definir quem pode conhecer quem.

## Quatro camadas e uma regra

| Camada | Onde fica | Responsabilidade | Pode conhecer |
| --- | --- | --- | --- |
| Domínio | `catalogo-core` | tipos, invariantes e erros de negócio | só `std` |
| Aplicação | `catalogo-api` (`servico`) | casos de uso e orquestração | domínio e portas |
| Infraestrutura | `catalogo-api` (`repo`) | SQL, pool, HTTP externo | domínio e `sqlx` |
| Apresentação | `catalogo-api` (`api`) | rotas, DTOs, status e JSON | aplicação e `axum` |

A regra é a **direção das dependências**: apresentação depende de aplicação,
aplicação depende de domínio e infraestrutura implementa portas definidas por
dentro. O domínio não importa `axum`, `sqlx` nem `serde`. A borda HTTP pode
derivar `Serialize`/`Deserialize` nos DTOs; o núcleo continua independente de
formato.

## Domínio que protege invariantes

<InteractiveCodeSnippet
    src="code/mod15/camadas-dominio.rs"
    allowExecute={true}
    allowEdit={false} />

Saída:

```text
produto: SKU-001 | Camiseta | 4990 centavos
erros: 2
- sku não pode ser vazio
- preço deve ser maior que zero
```

O tipo `Produto` só nasce depois de `NovoProduto::em_produto`. Os campos são
privados e a validação devolve **todos** os erros de uma vez, não só o
primeiro: o cliente corrige o formulário em uma rodada. `ErroValidacao`
implementa `Display` e `Error` à mão, sem `thiserror`, porque o snippet roda no
Playground; no projeto, derive `thiserror::Error` faz o mesmo.

O ganho aparece quando a regra muda: `preco_centavos <= 0` é uma linha no
domínio e todos os chamadores (API, importador, fila) herdam a garantia. Não
existe `Produto` inválido circulando na aplicação.

## DTO não é domínio

O corpo JSON aceito na borda costuma ter nomes e formato diferentes do tipo
interno: `precoCentavos` em camelCase, `descricao` opcional, `id` que o banco
gera. Por isso existem dois tipos:

- **DTO** (`NovoProdutoDto`): mora na apresentação, deriva `Deserialize`,
  aceita o formato do cliente e valida tamanho/tipo sintático;
- **tipo de domínio** (`NovoProduto`, `Produto`): mora no núcleo, não conhece
  JSON e carrega as invariantes de negócio.

A conversão fica na borda, em um `impl TryFrom<NovoProdutoDto> for NovoProduto`
ou em um método `para_dominio`. Se o DTO virar o tipo usado no serviço e no
repositório, você perde a barreira: uma mudança de contrato JSON entra no
domínio e `serde` vira dependência do núcleo.

Nos módulos anteriores, `catalogo-core` derivava `Serialize` em `Produto` para
o handler responder direto. Aqui isso muda de propósito: o domínio perde
`serde`, e `ProdutoResposta` (na API) assume a serialização. Se o seu workspace
ainda tem o derive antigo, remova-o de `catalogo-core` ao aplicar este módulo;
`thiserror` pode continuar no núcleo, porque é só representação de erro, não
formato de transporte.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `catalogo-core` puxa `axum`/`sqlx` | regra escrita direto no handler/repo | mova o tipo e a validação para o núcleo |
| campo público alterado fora do construtor | invariante não protegida | campos privados e construtor validado |
| só o primeiro erro aparece | `return` dentro da validação | acumule em `Vec` e devolva no fim |
| DTO reutilizado como tipo de domínio | acoplamento do contrato ao negócio | tipo próprio no núcleo e conversão na borda |
| `serde` no domínio | formato virou responsabilidade do núcleo | derive apenas nos DTOs da borda |

## Resumo

- Domínio, aplicação, infraestrutura e apresentação têm responsabilidades
  distintas; dependências apontam para dentro.
- Invariantes ficam em tipos com campos privados e construtores validados.
- Valide acumulando erros para o cliente corrigir de uma vez.
- DTO de entrada e tipo de domínio são separados; a conversão acontece na
  borda.

<LessonComplete
    moduleId="rust-middle-module-5"
    lessonId="1-camadas-dominio"
/>

Agora que o núcleo está isolado, veja quem monta as peças em execução:
[Composition root](./2-composition-root.md).
