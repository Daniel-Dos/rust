// TODO: implemente o índice compacto em layout SoA.
//
// Tarefas:
// 1. Mantenha as chaves e os valores em duas arenas `Vec<u8>` e, em vetores
//    paralelos, inicio e tamanho de cada chave/valor (u32).
// 2. Em `novo`, ordene por chave, mantenha o último valor para chaves
//    repetidas e copie os bytes uma única vez para as arenas.
// 3. `chave(i)` e `valor(i)` devolvem slices sem alocar.
// 4. `obter` faz busca binária manual comparando slices e devolve `&[u8]`.
// 5. `memoria_aproximada` soma bytes das arenas e arrays de metadados.
// 6. Teste equivalência com BTreeMap, chave repetida, índice vazio e limites
//    da busca binária.

#![allow(dead_code, unused_variables)]

#[path = "passo-2-parsing-zero-copy-inicial.rs"]
pub mod base2;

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
    pub fn novo(pares: Vec<(Vec<u8>, Vec<u8>)>) -> Self {
        todo!("ordenar, deduplicar mantendo o último valor e preencher as arenas")
    }

    pub fn len(&self) -> usize {
        todo!("devolver a quantidade de chaves")
    }

    pub fn is_empty(&self) -> bool {
        todo!("devolver se não há chaves")
    }

    pub fn chave(&self, indice: usize) -> &[u8] {
        todo!("recortar a chave na arena usando inicio e tamanho")
    }

    pub fn valor(&self, indice: usize) -> &[u8] {
        todo!("recortar o valor na arena usando inicio e tamanho")
    }

    pub fn obter(&self, procurada: &[u8]) -> Option<&[u8]> {
        todo!("busca binária sobre as chaves ordenadas")
    }

    pub fn memoria_aproximada(&self) -> usize {
        todo!("somar bytes das arenas e metadados")
    }
}
