//! Passo 3 do laboratório do Módulo 07: índice compacto em layout SoA.
//!
//! As chaves e os valores ficam em duas arenas de bytes; offsets e tamanhos
//! ficam em vetores paralelos. A busca binária devolve fatias sem alocar.
//! Rode a partir desta pasta com
//! `rustc --edition 2024 --test passo-3-indice-soa-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-2-parsing-zero-copy-solucao.rs"]
pub mod base2;

use std::cmp::Ordering;

#[derive(Debug, Clone, Default)]
pub struct IndiceCompacto {
    chaves: Vec<u8>,
    valores: Vec<u8>,
    chave_inicio: Vec<u32>,
    chave_tam: Vec<u32>,
    valor_inicio: Vec<u32>,
    valor_tam: Vec<u32>,
}

impl IndiceCompacto {
    /// Ordena por chave, mantém o último valor em caso de repetição e copia os
    /// bytes uma única vez para as arenas.
    pub fn novo(mut pares: Vec<(Vec<u8>, Vec<u8>)>) -> Self {
        pares.sort_by(|a, b| a.0.cmp(&b.0));
        let mut ordenados: Vec<(Vec<u8>, Vec<u8>)> = Vec::with_capacity(pares.len());
        for (chave, valor) in pares {
            match ordenados.last_mut() {
                Some((ultima, ultimo_valor)) if *ultima == chave => *ultimo_valor = valor,
                _ => ordenados.push((chave, valor)),
            }
        }

        let mut indice = Self::default();
        for (chave, valor) in ordenados {
            let inicio_chave = indice.chaves.len() as u32;
            let tamanho_chave = chave.len() as u32;
            indice.chaves.extend_from_slice(&chave);
            let inicio_valor = indice.valores.len() as u32;
            let tamanho_valor = valor.len() as u32;
            indice.valores.extend_from_slice(&valor);

            indice.chave_inicio.push(inicio_chave);
            indice.chave_tam.push(tamanho_chave);
            indice.valor_inicio.push(inicio_valor);
            indice.valor_tam.push(tamanho_valor);
        }
        indice
    }

    pub fn len(&self) -> usize {
        self.chave_inicio.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chave_inicio.is_empty()
    }

    pub fn chave(&self, indice: usize) -> &[u8] {
        let inicio = self.chave_inicio[indice] as usize;
        let fim = inicio + self.chave_tam[indice] as usize;
        &self.chaves[inicio..fim]
    }

    pub fn valor(&self, indice: usize) -> &[u8] {
        let inicio = self.valor_inicio[indice] as usize;
        let fim = inicio + self.valor_tam[indice] as usize;
        &self.valores[inicio..fim]
    }

    pub fn obter(&self, procurada: &[u8]) -> Option<&[u8]> {
        let mut esquerda = 0usize;
        let mut direita = self.len();
        while esquerda < direita {
            let meio = esquerda + (direita - esquerda) / 2;
            match self.chave(meio).cmp(procurada) {
                Ordering::Less => esquerda = meio + 1,
                Ordering::Greater => direita = meio,
                Ordering::Equal => return Some(self.valor(meio)),
            }
        }
        None
    }

    pub fn memoria_aproximada(&self) -> usize {
        self.chaves.len()
            + self.valores.len()
            + (self.chave_inicio.len()
                + self.chave_tam.len()
                + self.valor_inicio.len()
                + self.valor_tam.len())
                * std::mem::size_of::<u32>()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn indice_soa_bate_com_btreemap() {
        let mut pares = Vec::new();
        let mut mapa = BTreeMap::new();
        for i in 0..1_000u32 {
            let chave = format!("chave-{:05}", (i * 37) % 1_000).into_bytes();
            let valor = format!("valor-{i:04}").into_bytes();
            pares.push((chave.clone(), valor.clone()));
            mapa.insert(chave, valor);
        }
        pares.push((b"chave-00000".to_vec(), b"ultimo".to_vec()));
        mapa.insert(b"chave-00000".to_vec(), b"ultimo".to_vec());

        let indice = IndiceCompacto::novo(pares);
        assert_eq!(indice.len(), mapa.len());
        for (chave, valor) in &mapa {
            assert_eq!(indice.obter(chave), Some(valor.as_slice()));
        }
        assert_eq!(indice.obter(b"nao-existe"), None);
    }

    #[test]
    fn indice_vazio_e_limites_da_busca() {
        let vazio = IndiceCompacto::novo(Vec::new());
        assert!(vazio.is_empty());
        assert_eq!(vazio.obter(b"a"), None);

        let indice = IndiceCompacto::novo(vec![
            (b"a".to_vec(), b"1".to_vec()),
            (b"b".to_vec(), b"2".to_vec()),
            (b"c".to_vec(), b"3".to_vec()),
        ]);
        assert_eq!(indice.obter(b"a"), Some(b"1".as_slice()));
        assert_eq!(indice.obter(b"b"), Some(b"2".as_slice()));
        assert_eq!(indice.obter(b"c"), Some(b"3".as_slice()));
        assert_eq!(indice.obter(b""), None);
        assert_eq!(indice.obter(b"d"), None);
        assert!(indice.memoria_aproximada() > 0);
    }
}
