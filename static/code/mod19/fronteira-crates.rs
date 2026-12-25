//! Fronteira entre dominio, porta e adapter em um unico arquivo.
//!
//! Em um workspace de verdade cada `mod` abaixo vira uma crate; aqui eles
//! mostram a mesma regra de dependencia: o dominio nao conhece o adapter e o
//! adapter depende da porta, nunca o contrario.

use std::collections::BTreeMap;

mod dominio {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Chave(String);

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Valor(Vec<u8>);

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum ErroArmazem {
        ChaveVazia,
        NaoEncontrado(Chave),
        FalhaInterna(String),
    }

    impl Chave {
        pub fn nova(texto: &str) -> Result<Self, ErroArmazem> {
            if texto.trim().is_empty() {
                return Err(ErroArmazem::ChaveVazia);
            }
            Ok(Self(texto.to_owned()))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }

    impl Valor {
        pub fn novo(bytes: impl Into<Vec<u8>>) -> Self {
            Self(bytes.into())
        }

        pub fn len(&self) -> usize {
            self.0.len()
        }

        pub fn into_bytes(self) -> Vec<u8> {
            self.0
        }
    }
}

mod porta {
    use crate::dominio::{Chave, ErroArmazem, Valor};

    /// Contrato que qualquer mecanismo de armazenamento precisa cumprir.
    pub trait Armazem {
        fn inserir(&self, chave: Chave, valor: Valor) -> Result<(), ErroArmazem>;
        fn obter(&self, chave: &Chave) -> Result<Valor, ErroArmazem>;
        fn remover(&self, chave: &Chave) -> Result<(), ErroArmazem>;
        fn listar(&self) -> Vec<Chave>;
    }
}

mod adaptador {
    use std::cell::RefCell;

    use crate::dominio::{Chave, ErroArmazem, Valor};
    use crate::porta::Armazem;

    /// Adapter em memoria: conhece o dominio, mas o dominio nao o conhece.
    #[derive(Default)]
    pub struct Memoria {
        dados: RefCell<std::collections::BTreeMap<String, Vec<u8>>>,
    }

    impl Armazem for Memoria {
        fn inserir(&self, chave: Chave, valor: Valor) -> Result<(), ErroArmazem> {
            self.dados
                .borrow_mut()
                .insert(chave.as_str().to_owned(), valor.into_bytes());
            Ok(())
        }

        fn obter(&self, chave: &Chave) -> Result<Valor, ErroArmazem> {
            self.dados
                .borrow()
                .get(chave.as_str())
                .cloned()
                .map(Valor::novo)
                .ok_or_else(|| ErroArmazem::NaoEncontrado(chave.clone()))
        }

        fn remover(&self, chave: &Chave) -> Result<(), ErroArmazem> {
            self.dados
                .borrow_mut()
                .remove(chave.as_str())
                .map(|_| ())
                .ok_or_else(|| ErroArmazem::NaoEncontrado(chave.clone()))
        }

        fn listar(&self) -> Vec<Chave> {
            self.dados
                .borrow()
                .keys()
                .filter_map(|texto| Chave::nova(texto).ok())
                .collect()
        }
    }
}

mod caso_de_uso {
    use crate::dominio::{Chave, ErroArmazem, Valor};
    use crate::porta::Armazem;

    /// A borda so enxerga a porta; o adapter concreto e injetado.
    pub fn inserir_dois(
        armazem: &dyn Armazem,
        primeiro: (&str, &[u8]),
        segundo: (&str, &[u8]),
    ) -> Result<(), ErroArmazem> {
        for (chave, bytes) in [primeiro, segundo] {
            let chave = Chave::nova(chave)?;
            armazem.inserir(chave, Valor::novo(bytes.to_vec()))?;
        }
        Ok(())
    }
}

use adaptador::Memoria;
use caso_de_uso::inserir_dois;
use dominio::{Chave, ErroArmazem};
use porta::Armazem;

fn main() -> Result<(), ErroArmazem> {
    let armazem = Memoria::default();
    inserir_dois(&armazem, ("sku-1", b"abc"), ("sku-2", b"defg"))?;

    for chave in armazem.listar() {
        let valor = armazem.obter(&chave)?;
        println!("{} = {} bytes", chave.as_str(), valor.len());
    }

    let alvo = Chave::nova("sku-1")?;
    armazem.remover(&alvo)?;
    println!("removido: {}", alvo.as_str());

    let restantes = armazem
        .listar()
        .into_iter()
        .map(|chave| chave.as_str().to_owned())
        .collect::<Vec<_>>();
    println!("restantes: {}", restantes.join(", "));

    Ok(())
}
