// TODO: conecte configuracao, adapter e comandos na composition root.
//
// Tarefas:
// 1. Leia `std::env::args().skip(1)` e valide com `config::parse`.
// 2. Construa o `Memoria` e guarde como `Box<dyn Armazem>`.
// 3. Leia comandos do stdin: inserir, obter, remover, listar, saude, encerrar.
// 4. Imprima `pronto=true ...` ao iniciar e `shutdown: ...` ao encerrar.
// 5. Devolva `ExitCode` 2 para configuracao/composicao invalida e 1 se houve erro.

mod config;

use armazem_core::Armazem;
use armazem_store::Memoria;

fn main() {
    let _ = config::Config::default();
    let _: Option<Box<dyn Armazem>> = Some(Box::new(Memoria::nova()));
    println!("passo 4: ainda nao implementado (composition root e comandos)");
}
