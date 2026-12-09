---
sidebar_position: 1
sidebar_label: Generics
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';
import DispatchDiagram from '@site/src/components/DispatchDiagram';

# Generics

Suponha que você precise da função "maior elemento" para `i32`, depois para
`f64`, depois para `&str`. Sem abstração, são três funções quase idênticas. Java
resolve com `Object` ou com genéricos apagados em runtime; Go resolve com
generics desde a 1.18; Rust resolve com **generics monomorfizados**: uma
definição no código, uma versão especializada por tipo no binário.

## Objetivo

Ao final desta aula, você será capaz de:

- escrever funções, structs e enums genéricos com parâmetros de tipo;
- entender o que é `impl<T>` e por que o `impl` repete o parâmetro;
- explicar monomorphization e seu efeito no tamanho do binário;
- reconhecer quando falta um trait bound.

## Funções genéricas

O parâmetro de tipo vai entre `<>` depois do nome da função:

<InteractiveCodeSnippet
    src="code/mod5/generics-funcao.rs"
    allowExecute={true}
    allowEdit={true} />

`maior<T: PartialOrd>` lê-se "para qualquer tipo `T` que possa ser comparado".
Sem o bound `PartialOrd`, o operador `>` não existe para `T` e o compilador
recusa o código. O bound é o contrato que a função exige do tipo.

Repare que o retorno é `Option<&T>`, não `T`: devolver uma referência ao elemento
do slice evita copiar o valor e funciona para tipos que não são `Copy`.

## Structs e enums genéricos

O mesmo `T` pode parametrizar campos e variantes:

<InteractiveCodeSnippet
    src="code/mod5/generics-struct.rs"
    allowExecute={true}
    allowEdit={true} />

Dois detalhes importantes:

- o `impl` precisa repetir o parâmetro: `impl<T: Display> Ponto<T>`, senão `T`
  não existe no escopo da implementação;
- `Option<T>` e `Result<T, E>` são apenas enums genéricos da biblioteca padrão.
  Você já os usava sem perceber que eram genéricos.

Structs com mais de um parâmetro, como `Par<T, U>`, permitem tipos diferentes em
cada campo. Não há relação automática entre `T` e `U`: se a regra de negócio
exige o mesmo tipo, declare um só parâmetro.

## Monomorphization

Generics em Rust não usam apagamento de tipo nem despacho dinâmico. O compilador
gera uma cópia da função para cada tipo concreto usado:

<InteractiveCodeSnippet
    src="code/mod5/generics-monomorphization.rs"
    allowExecute={true}
    allowEdit={true} />

`type_name::<T>()` mostra o tipo que o compilador escolheu. As duas chamadas
apontam para a mesma definição de `tipo_de`, mas o binário contém duas versões
especializadas: uma para `i32`, outra para `String`.

<DispatchDiagram
    variant="generics"
    caption="Cada tipo usado gera uma versão da função: mais código no binário, zero consulta em runtime."
/>

O custo é **tamanho de binário**: muitos tipos instanciados geram muito código.
O ganho é **performance**: não há indireção nem vtable em tempo de execução.
É por isso que generics em Rust são descritos como abstração de custo zero.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Como não há consulta em runtime, o otimizador consegue embutir a função e
especializar cada versão. O preço aparece no tempo de compilação e no tamanho
final do executável, não na execução.

Na aula 5 você verá a alternativa: `dyn`, que troca a especialização por uma
consulta em vtable.

</div>
<div className="col col--5">

<LessonFigure
    name="rapido"
    alt="Ferris em uma pista de corrida, representando o custo zero do dispatch estático dos generics."
    caption="Generics: o compilador especializa antes de o programa rodar."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar `>` sem bound | `E0369: binary operation ... cannot be applied to type T` | adicione `T: PartialOrd` |
| Esquecer `T` no `impl` | `E0412: cannot find type T` | repita `impl<T>` |
| Chamar método inexistente em `T` | `E0599: no method named ...` | adicione o trait correspondente ao bound |
| Achar que generics são dinâmicos | nenhum erro, mas o modelo mental fica errado | lembre da monomorphization |

## Resumo

- Generics parametrizam funções, structs, enums e `impl`s.
- Um bound (`T: PartialOrd`) declara o comportamento que o tipo precisa ter.
- O `impl` repete o parâmetro de tipo para que ele exista no escopo.
- Monomorphization gera uma versão por tipo concreto: custo zero em runtime,
  mais código no binário.
- `Option<T>` e `Result<T, E>` são genéricos da biblioteca padrão.

<LessonComplete
    moduleId="rust-basic-module-5"
    lessonId="1-generics"
/>

Na próxima aula, o bound `T: PartialOrd` deixa de ser um detalhe e vira o tema
central: os [traits](./2-traits.md), os contratos que os tipos cumprem.
