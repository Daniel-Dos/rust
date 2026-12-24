use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

fn hash(senha: &str) -> String {
    // Argon2::default() usa Argon2id. hash_password gera um salt aleatorio
    // novo a cada chamada e devolve a string PHC completa (algoritmo,
    // parametros, salt e hash), que e o que vai para o banco.
    Argon2::default()
        .hash_password(senha.as_bytes())
        .expect("gerar hash")
        .to_string()
}

fn verificar(senha: &str, hash_armazenado: &str) -> bool {
    // O parse separa algoritmo, parametros, salt e hash da string guardada.
    // verify_password refaz a derivacao com o salt e os parametros do hash
    // armazenado e compara com o resultado.
    let parsed = match PasswordHash::new(hash_armazenado) {
        Ok(parsed) => parsed,
        Err(_) => return false,
    };
    Argon2::default()
        .verify_password(senha.as_bytes(), &parsed)
        .is_ok()
}

fn main() {
    let senha = "correta cavalo bateria grampo";
    let primeiro = hash(senha);
    let segundo = hash(senha);

    println!("formato argon2id: {}", primeiro.starts_with("$argon2id$"));
    println!("salt aleatorio por hash: {}", primeiro != segundo);
    println!("senha correta aceita: {}", verificar(senha, &primeiro));
    println!("senha errada rejeitada: {}", !verificar("outra senha", &primeiro));
    println!(
        "hash corrompido rejeitado: {}",
        !verificar(senha, "nao-e-um-phc-string")
    );
}
