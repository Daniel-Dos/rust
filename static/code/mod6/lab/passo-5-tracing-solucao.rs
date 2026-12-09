// Passo 5 (solução): registrar eventos com tracing.

use tracing::{info, instrument, warn};

#[instrument(skip(senha))]
fn autenticar(usuario: &str, senha: &str) -> bool {
    if senha.len() < 8 {
        warn!(usuario, "senha curta");
        return false;
    }

    info!(usuario, "login aceito");
    true
}

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    autenticar("ana", "123");
    autenticar("bruno", "segredo-forte");
}
