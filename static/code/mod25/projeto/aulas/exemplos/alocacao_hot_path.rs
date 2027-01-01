//! Alocação no caminho quente: `Cow`, `SmallVec`, `Bytes` e uma arena simples.
//!
//! Depende de `bytes` e `smallvec`; rode pelo workspace do módulo:
//! `cd static/code/mod25/projeto && cargo run -p mod25-aulas --bin aula-alocacao-hot-path`.

use std::borrow::Cow;

use bytes::Bytes;
use smallvec::SmallVec;

/// Devolve a chave sem espaços nas pontas. Se não houver nada a cortar,
/// empresta os bytes originais sem alocar.
fn chave_normalizada(chave: &[u8]) -> Cow<'_, [u8]> {
    let inicio = chave.iter().position(|b| !b.is_ascii_whitespace());
    let fim = chave.iter().rposition(|b| !b.is_ascii_whitespace());
    match (inicio, fim) {
        (Some(inicio), Some(fim)) if inicio == 0 && fim + 1 == chave.len() => {
            Cow::Borrowed(chave)
        }
        (Some(inicio), Some(fim)) => Cow::Owned(chave[inicio..=fim].to_vec()),
        _ => Cow::Borrowed(&[]),
    }
}

/// Chave curta cabe no buffer inline do `SmallVec`; só transborda para o heap
/// quando passa da capacidade fixa.
type ChaveCurta = SmallVec<[u8; 16]>;

/// Arena append-only: um único `Vec<u8>` guarda todas as chaves e cada
/// referência é um par `(inicio, tamanho)`.
struct Arena {
    dados: Vec<u8>,
    posicoes: Vec<(u32, u32)>,
}

impl Arena {
    fn nova() -> Self {
        Self {
            dados: Vec::new(),
            posicoes: Vec::new(),
        }
    }

    fn internar(&mut self, bytes: &[u8]) -> usize {
        let inicio = self.dados.len() as u32;
        self.dados.extend_from_slice(bytes);
        self.posicoes.push((inicio, bytes.len() as u32));
        self.posicoes.len() - 1
    }

    fn obter(&self, id: usize) -> &[u8] {
        let (inicio, tamanho) = self.posicoes[id];
        let inicio = inicio as usize;
        &self.dados[inicio..inicio + tamanho as usize]
    }
}

fn main() {
    let curta = b"sku-1";
    let com_espacos = b"  sku-2  ";

    let a = chave_normalizada(curta);
    let b = chave_normalizada(com_espacos);
    println!("normalizada curta: {:?} (emprestada={})", a, matches!(a, Cow::Borrowed(_)));
    println!("normalizada com espaços: {:?} (emprestada={})", b, matches!(b, Cow::Borrowed(_)));
    assert_eq!(a.as_ref(), b"sku-1");
    assert_eq!(b.as_ref(), b"sku-2");
    assert!(matches!(a, Cow::Borrowed(_)));
    assert!(matches!(b, Cow::Owned(_)));

    let inline: ChaveCurta = SmallVec::from_slice(b"sku-1");
    let mut grande: ChaveCurta = SmallVec::from_slice(b"sk");
    grande.extend_from_slice(b"u-123456789012345678");
    println!(
        "SmallVec inline={} (spilled={}), grande={} (spilled={})",
        inline.len(),
        inline.spilled(),
        grande.len(),
        grande.spilled()
    );
    assert!(!inline.spilled());
    assert!(grande.spilled());

    let base = Bytes::from_static(b"armazem-persistente");
    let fatia = base.slice(0..7);
    println!("Bytes fatia zero-copy: {:?}", fatia);
    assert_eq!(&fatia[..], b"armazem");

    let mut arena = Arena::nova();
    let id1 = arena.internar(b"sku-1");
    let id2 = arena.internar(b"sku-2");
    println!(
        "arena: {} bytes, chaves={:?}, {:?}",
        arena.dados.len(),
        std::str::from_utf8(arena.obter(id1)).unwrap(),
        std::str::from_utf8(arena.obter(id2)).unwrap()
    );
    assert_eq!(arena.obter(id1), b"sku-1");
    assert_eq!(arena.obter(id2), b"sku-2");
}
