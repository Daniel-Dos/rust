//! Sharding: cada shard tem o próprio `Mutex`, reduzindo contenção entre
//! chaves que caem em baldes diferentes.

use std::collections::BTreeMap;
use std::sync::Mutex;

struct ArmazemSharded {
    shards: Vec<Mutex<BTreeMap<String, Vec<u8>>>>,
}

impl ArmazemSharded {
    fn novo(shards: usize) -> Self {
        assert!(shards > 0, "precisa de ao menos um shard");
        Self {
            shards: (0..shards)
                .map(|_| Mutex::new(BTreeMap::new()))
                .collect(),
        }
    }

    fn indice(&self, chave: &str) -> usize {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in chave.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        (hash as usize) % self.shards.len()
    }

    fn inserir(&self, chave: String, valor: Vec<u8>) {
        let indice = self.indice(&chave);
        self.shards[indice]
            .lock()
            .expect("shard sem envenenamento")
            .insert(chave, valor);
    }

    fn obter(&self, chave: &str) -> Option<Vec<u8>> {
        let indice = self.indice(chave);
        self.shards[indice]
            .lock()
            .expect("shard sem envenenamento")
            .get(chave)
            .cloned()
    }

    fn remover(&self, chave: &str) -> Option<Vec<u8>> {
        let indice = self.indice(chave);
        self.shards[indice]
            .lock()
            .expect("shard sem envenenamento")
            .remove(chave)
    }

    fn contagens(&self) -> Vec<usize> {
        self.shards
            .iter()
            .map(|shard| shard.lock().expect("shard sem envenenamento").len())
            .collect()
    }
}

fn main() {
    let armazem = ArmazemSharded::novo(4);
    for i in 0..6 {
        armazem.inserir(
            format!("sku-{i}"),
            format!("valor-{i}").into_bytes(),
        );
    }
    println!("contagens={:?}", armazem.contagens());
    println!(
        "sku-1={}",
        String::from_utf8_lossy(&armazem.obter("sku-1").expect("existe"))
    );
    println!("removido={}", armazem.remover("sku-2").is_some());
    println!("contagens={:?}", armazem.contagens());
}
