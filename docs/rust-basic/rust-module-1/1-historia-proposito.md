---
sidebar_position: 1
sidebar_label: História e propósito
---

import LessonComplete from '@site/src/components/LessonComplete';

# História e propósito do Rust

**Objetivo:** entender de onde o Rust veio e qual problema ele resolve, para que
os próximos tópicos façam sentido.

Rust nasceu de um problema bem concreto: como escrever software de sistemas
rápido e seguro sem abrir mão de controle sobre a memória? A resposta da
linguagem foi criar um modelo de propriedade (*ownership*) verificado em tempo de
compilação.

## Linha do tempo

| Ano | Marco |
| --- | --- |
| 2006 | Graydon Hoare começa o projeto como um experimento pessoal na Mozilla |
| 2010 | Anúncio público da linguagem |
| 2012 | Primeiro release numerado (`0.1`) |
| 2015 | Lançamento do **Rust 1.0**, com garantia de estabilidade |
| 2021 | Criação da **Rust Foundation**, com apoio de Mozilla, AWS, Google, Microsoft e Huawei |
| Hoje | Adoção no kernel do Linux, Windows, Android, Firefox, AWS, Cloudflare, Discord e muitos outros |

## O problema que o Rust resolve

Linguagens como C e C++ dão controle total sobre a memória, mas transferem para
o programador a responsabilidade de evitar erros como:

- uso de memória já liberada (*use-after-free*);
- acessos fora dos limites de um array;
- vazamentos de memória;
- condições de corrida entre threads.

Já linguagens com coletor de lixo (*garbage collector*, o mecanismo que libera
memória automaticamente), como Java, Go e C#, resolvem boa parte disso, mas
cobram um preço em previsibilidade e, em alguns casos, performance.

O Rust ocupa um meio-termo: **segurança de memória sem coletor de lixo**, com
verificações feitas em tempo de compilação. Se o programa compila, boa parte
desses erros simplesmente não pode acontecer.

:::tip[O compilador como professor]
No começo, o compilador do Rust parece exigente. Com o tempo, você percebe que
ele está apontando exatamente os bugs que passariam despercebidos em outras
linguagens.
:::

## Por que aprender Rust?

- **Confiabilidade:** o código que compila tende a ter menos surpresas em
  produção.
- **Performance:** desempenho próximo de C/C++, com inicialização rápida.
- **Concorrência:** data races são impedidas em tempo de compilação.
- **Ferramentas:** `cargo`, `rustfmt`, `clippy` e `rust-analyzer` tornam o dia a
  dia produtivo.
- **Mercado:** demanda crescente em cloud, sistemas embarcados, blockchain e
  infraestrutura.

## Comparação rápida

| Linguagem | Gerenciamento de memória | Segurança | Facilidade de aprendizado |
| --- | --- | --- | --- |
| C | manual | baixa | média |
| C++ | manual/RAII | média | baixa |
| Java | garbage collector | alta | alta |
| Go | garbage collector | alta | alta |
| **Rust** | ownership em compilação | **alta** | **média/baixa** |

O Rust não é a linguagem mais fácil de aprender, mas é uma das que mais
recompensa o esforço.

## Resumo

- Rust surgiu na Mozilla e chegou ao 1.0 em 2015.
- Seu diferencial é garantir segurança de memória sem GC.
- É usado em sistemas operacionais, navegadores, serviços de nuvem e muito mais.

<LessonComplete
    moduleId="rust-basic-module-1"
    lessonId="1-historia-proposito"
/>

No próximo tópico veremos as [características da linguagem](./2-caracteristicas.md)
que tornam tudo isso possível.
