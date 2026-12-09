// Passo 5: registrar eventos com tracing.

use tracing::{info, instrument, warn};

#[instrument(skip(senha))]
fn autenticar(usuario: &str, senha: &str) -> bool {
    // TODO 1: use warn! quando a senha tiver menos de 8 caracteres.
    // TODO 2: use info! quando o login for aceito.
    info!(usuario, "verificando login");
    let _ = senha;
    true
}

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    autenticar("ana", "123");
    autenticar("bruno", "segredo-forte");
}
