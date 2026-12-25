//! Ownership como fronteira: a API decide o que move, o que empresta e qual
//! handle barato pode atravessar threads.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Handle clonavel e barato: cada clone compartilha o mesmo estado.
#[derive(Clone, Default)]
pub struct ArmazemHandle {
    dados: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroArmazem {
    NaoEncontrado(String),
    FalhaInterna,
}

impl ArmazemHandle {
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }

    /// Recebe a chave e o valor por valor: quem chama nao precisa mais deles.
    pub fn inserir(&self, chave: String, valor: Vec<u8>) -> Result<(), ErroArmazem> {
        let mut dados = self.dados.lock().map_err(|_| ErroArmazem::FalhaInterna)?;
        dados.insert(chave, valor);
        Ok(())
    }

    /// Empresta a chave e devolve uma copia do valor: o chamador nao segura lock.
    pub fn obter(&self, chave: &str) -> Result<Vec<u8>, ErroArmazem> {
        let dados = self.dados.lock().map_err(|_| ErroArmazem::FalhaInterna)?;
        dados
            .get(chave)
            .cloned()
            .ok_or_else(|| ErroArmazem::NaoEncontrado(chave.to_owned()))
    }

    pub fn remover(&self, chave: &str) -> Result<Vec<u8>, ErroArmazem> {
        let mut dados = self.dados.lock().map_err(|_| ErroArmazem::FalhaInterna)?;
        dados
            .remove(chave)
            .ok_or_else(|| ErroArmazem::NaoEncontrado(chave.to_owned()))
    }

    #[must_use]
    pub fn quantidade(&self) -> usize {
        self.dados.lock().map(|dados| dados.len()).unwrap_or(0)
    }
}

fn main() {
    let handle = ArmazemHandle::novo();
    let produtor = handle.clone();

    // O clone do handle e `'static` e pode ser movido para outra thread.
    let thread = std::thread::spawn(move || {
        produtor
            .inserir("sku-1".to_owned(), b"abc".to_vec())
            .expect("insercao na thread");
    });

    handle
        .inserir("sku-2".to_owned(), b"defg".to_vec())
        .expect("insercao na thread principal");

    thread.join().expect("thread sem panic");
    println!("estado final: quantidade={}", handle.quantidade());

    let valor = handle.obter("sku-1").expect("sku-1 existe");
    println!("sku-1 = {} ({:?})", String::from_utf8_lossy(&valor), valor);
    println!(
        "remocao recebe emprestimo: removido={:?}",
        handle.remover("sku-2").expect("sku-2 existe")
    );
    println!("estado final: quantidade={}", handle.quantidade());
}
