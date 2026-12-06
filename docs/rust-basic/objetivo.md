---
sidebar_position: 20
sidebar_label: Desafio final
---

# Desafio final

Ao longo do curso você construiu, módulo a módulo, um CRUD em memória — e
depois o transformou em um serviço com persistência e deploy.

O desafio final é evoluir esse projeto para uma aplicação completa:

## Requisitos

1. **API REST** com pelo menos os endpoints de criar, listar, buscar,
   atualizar e remover.
2. **Persistência** em banco de dados (PostgreSQL, por exemplo) com
   migrations.
3. **Tratamento de erros** consistente, retornando os status HTTP corretos.
4. **Testes** unitários e de integração cobrindo os caminhos felizes e os
   erros.
5. **Observabilidade**: logs estruturados e um endpoint de health check.
6. **Empacotamento** com Docker e instruções de execução no `README`.

## Dicas

- Comece pequeno e mantenha o projeto compilando.
- Deixe o `clippy` e o `rustfmt` como parte do seu fluxo.
- Escreva testes antes de refatorar.
- Documente as decisões no próprio repositório.

## Certificado do curso

Ao concluir todos os módulos, gere o
[certificado do curso básico](./certificado.md) com a ementa completa.

Boa sorte e bem-vindo ao Rust! 🦀
