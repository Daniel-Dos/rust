//! Durabilidade básica com `std::fs`: escrever, sincronizar e reabrir.
//!
//! O `write` só entrega os bytes ao cache do sistema operacional. `sync_data`
//! espera os dados chegarem ao dispositivo; `sync_all` espera também metadados
//! como tamanho e datas. O exemplo grava quatro registros, confirma cada um e
//! reabre o arquivo como se o processo tivesse acabado de subir.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

fn arquivo_temporario(nome: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("armazem-durabilidade-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    Ok(dir.join(nome))
}

fn sincronizar_diretorio(dir: &Path) -> io::Result<()> {
    // Em sistemas Unix, abrir o diretório e chamar `sync_all` garante que a
    // criação/renomeação do arquivo também sobrevive a uma queda.
    let diretorio = File::open(dir)?;
    diretorio.sync_all()
}

fn main() -> io::Result<()> {
    let caminho = arquivo_temporario("dados.wal")?;
    let temporario = caminho.with_extension("wal.tmp");

    {
        let mut arquivo = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&temporario)?;

        for lsn in 1..=4u64 {
            let registro = format!("lsn={lsn};chave=sku-{lsn};valor=v{lsn}\n");
            arquivo.write_all(registro.as_bytes())?;
            // Sem esta linha, os bytes podem ficar só no cache e desparecer
            // numa queda de energia. `sync_all` também persiste metadados.
            arquivo.sync_data()?;
        }
        arquivo.sync_all()?;
    }

    // Troca atômica: ou o arquivo antigo continua, ou o novo aparece inteiro.
    fs::rename(&temporario, &caminho)?;
    sincronizar_diretorio(caminho.parent().expect("arquivo tem diretorio pai"))?;

    let mut conteudo = String::new();
    File::open(&caminho)?.read_to_string(&mut conteudo)?;
    let linhas: Vec<&str> = conteudo.lines().collect();
    println!("arquivo: {}", caminho.display());
    println!("registros reabertos: {}", linhas.len());
    println!("ultimo: {}", linhas.last().copied().unwrap_or("(vazio)"));
    println!("temporario sumiu: {}", !temporario.exists());

    // Limpa o diretório criado pelo exemplo.
    if let Some(dir) = caminho.parent() {
        let _ = fs::remove_dir_all(dir);
    }
    Ok(())
}
