//! Adapter em memória para a porta [`Armazem`].
//!
//! O `Mutex` protege o mapa contra acesso concorrente e o `Arc` permite clonar
//! o handle de forma barata. O lock nunca escapa de um método: quem chama
//! recebe um valor já copiado.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use armazem_core::{Armazem, Chave, ErroArmazem, Resultado, Valor};

#[derive(Clone, Default)]
pub struct Memoria {
    dados: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
}

impl Memoria {
    #[must_use]
    pub fn nova() -> Self {
        Self::default()
    }

    fn bloquear(&self) -> Resultado<MutexGuard<'_, BTreeMap<String, Vec<u8>>>> {
        self.dados
            .lock()
            .map_err(|_| ErroArmazem::FalhaInterna("mutex envenenado".to_owned()))
    }

    #[must_use]
    pub fn quantidade(&self) -> usize {
        self.bloquear().map(|dados| dados.len()).unwrap_or(0)
    }
}

impl Armazem for Memoria {
    fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        self.bloquear()?
            .insert(chave.as_str().to_owned(), valor.into_bytes());
        Ok(())
    }

    fn obter(&self, chave: &Chave) -> Resultado<Valor> {
        let bytes = self
            .bloquear()?
            .get(chave.as_str())
            .cloned()
            .ok_or_else(|| ErroArmazem::NaoEncontrado(chave.clone()))?;
        Ok(Valor::novo(bytes)?)
    }

    fn remover(&self, chave: &Chave) -> Resultado<Valor> {
        let bytes = self
            .bloquear()?
            .remove(chave.as_str())
            .ok_or_else(|| ErroArmazem::NaoEncontrado(chave.clone()))?;
        Ok(Valor::novo(bytes)?)
    }

    fn listar(&self, prefixo: &str) -> Resultado<Vec<Chave>> {
        let dados = self.bloquear()?;
        dados
            .keys()
            .filter(|chave| chave.starts_with(prefixo))
            .map(|chave| Chave::nova(chave.clone()).map_err(ErroArmazem::from))
            .collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn chave(texto: &str) -> Chave {
        Chave::nova(texto).expect("chave de teste")
    }

    fn valor(texto: &str) -> Valor {
        Valor::novo(texto.as_bytes().to_vec()).expect("valor de teste")
    }

    #[test]
    fn contrato_inserir_obter_sobrescrever() {
        let armazem = Memoria::nova();
        armazem.inserir(chave("sku-1"), valor("abc")).expect("insercao");
        assert_eq!(
            armazem.obter(&chave("sku-1")).expect("obter").as_slice(),
            b"abc"
        );

        armazem.inserir(chave("sku-1"), valor("defg")).expect("sobrescrever");
        assert_eq!(
            armazem.obter(&chave("sku-1")).expect("obter").as_slice(),
            b"defg"
        );
        assert_eq!(armazem.quantidade(), 1);
    }

    #[test]
    fn contrato_chave_ausente_e_remocao() {
        let armazem = Memoria::nova();
        let ausente = chave("sku-9");
        assert_eq!(
            armazem.obter(&ausente),
            Err(ErroArmazem::NaoEncontrado(ausente.clone()))
        );
        assert_eq!(
            armazem.remover(&ausente),
            Err(ErroArmazem::NaoEncontrado(ausente))
        );

        armazem.inserir(chave("sku-2"), valor("xyz")).expect("insercao");
        let removido = armazem.remover(&chave("sku-2")).expect("remocao");
        assert_eq!(removido.as_slice(), b"xyz");
        assert_eq!(armazem.quantidade(), 0);
    }

    #[test]
    fn contrato_listar_ordenado_e_por_prefixo() {
        let armazem = Memoria::nova();
        for (k, v) in [("sku-b", "2"), ("sku-a", "1"), ("outro", "3")] {
            armazem.inserir(chave(k), valor(v)).expect("insercao");
        }

        let lista = armazem.listar("sku-").expect("listar");
        let nomes: Vec<&str> = lista.iter().map(Chave::as_str).collect();
        assert_eq!(nomes, ["sku-a", "sku-b"]);
        assert_eq!(armazem.listar("nada").expect("listar vazio").len(), 0);
    }
}
