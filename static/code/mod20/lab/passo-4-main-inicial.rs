// TODO: conecte sharding, importador e métricas na composition root.
//
// Mantenha os comandos e as saídas do Módulo 01. Neste passo:
// 1. Em `construir`, crie `ArmazemSharded::novo(config.shards)`, guarde o
//    handle `Metricas` e compartilhe o armazém como `Arc<dyn Armazem>`.
// 2. Construa `Importador::novo(Arc::clone(&armazem), config.capacidade,
//    metricas.clone())`.
// 3. Adicione `importar <chave> <valor>` (fila bloqueante + confirmação) e
//    `metricas` (shards, capacidade e contadores do snapshot).
// 4. Mantenha `saude`, `encerrar` e o código de saída 1 quando houver erros.
// 5. Antes do `shutdown`, chame `importador.encerrar()` para drenar a fila.
// 6. Trate as novas variantes `Configuracao` e `Sobrecarga` em `erro_dominio`.

use std::process::ExitCode;

mod config;

fn main() -> ExitCode {
    let _ = config::Config::default();
    println!("passo 4: composition root, importador e métricas ainda não ligados");
    ExitCode::SUCCESS
}
