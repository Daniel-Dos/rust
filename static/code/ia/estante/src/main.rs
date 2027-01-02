use std::process::ExitCode;

use estante::perguntar;

#[tokio::main]
async fn main() -> ExitCode {
    let pergunta = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let pergunta = pergunta.trim();

    if pergunta.is_empty() {
        eprintln!("Uso: cargo run -- \"sua pergunta\"");
        return ExitCode::from(2);
    }

    match perguntar(pergunta).await {
        Ok(resposta) => {
            println!("{resposta}");
            ExitCode::SUCCESS
        }
        Err(erro) => {
            eprintln!("Erro: {erro}");
            ExitCode::FAILURE
        }
    }
}
