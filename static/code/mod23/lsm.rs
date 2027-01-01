//! Memtable, SSTable, índice esparso, tombstone e compactação.
//!
//! O exemplo guarda as SSTables em memória, mas mantém a estrutura de um LSM:
//! a memtable ordenada recebe escritas; no flush vira uma tabela imutável com
//! blocos ordenados e um índice esparso; a leitura consulta da tabela mais
//! nova para a mais antiga e para no primeiro tombstone.

use std::collections::{BTreeMap, VecDeque};

type Valor = Option<Vec<u8>>; // None é tombstone (DELETE)

const ITENS_POR_BLOCO: usize = 2;

#[derive(Debug)]
struct SSTable {
    blocos: Vec<Vec<(String, Valor)>>,
    indice: Vec<(String, usize)>,
}

impl SSTable {
    fn de_entradas(entradas: Vec<(String, Valor)>) -> Option<Self> {
        if entradas.is_empty() {
            return None;
        }
        let mut blocos = Vec::new();
        let mut indice = Vec::new();
        let mut restante = entradas;
        while !restante.is_empty() {
            let bloco: Vec<_> = restante
                .drain(..restante.len().min(ITENS_POR_BLOCO))
                .collect();
            let primeira_chave = bloco[0].0.clone();
            let numero = blocos.len();
            indice.push((primeira_chave, numero));
            blocos.push(bloco);
        }
        Some(Self { blocos, indice })
    }

    fn de_memtable(memtable: &BTreeMap<String, Valor>) -> Option<Self> {
        Self::de_entradas(
            memtable
                .iter()
                .map(|(chave, valor)| (chave.clone(), valor.clone()))
                .collect(),
        )
    }

    /// Devolve `Some(Some(v))` para valor, `Some(None)` para tombstone e
    /// `None` quando a chave não está nesta tabela.
    fn buscar(&self, chave: &str) -> Option<Valor> {
        // Última entrada do índice cuja chave é menor ou igual à procurada.
        let posicao = self
            .indice
            .partition_point(|(inicio, _)| inicio.as_str() <= chave);
        let (_, bloco_id) = self.indice.get(posicao.checked_sub(1)?)?;
        let bloco = &self.blocos[*bloco_id];
        let pos = bloco
            .binary_search_by(|(existente, _)| existente.as_str().cmp(chave))
            .ok()?;
        Some(bloco[pos].1.clone())
    }

    fn total(&self) -> usize {
        self.blocos.iter().map(Vec::len).sum()
    }
}

struct Lsm {
    memtable: BTreeMap<String, Valor>,
    tabelas: VecDeque<SSTable>, // frente = mais nova
}

impl Lsm {
    fn novo() -> Self {
        Self {
            memtable: BTreeMap::new(),
            tabelas: VecDeque::new(),
        }
    }

    fn put(&mut self, chave: &str, valor: &str) {
        self.memtable
            .insert(chave.to_owned(), Some(valor.as_bytes().to_vec()));
    }

    fn delete(&mut self, chave: &str) {
        self.memtable.insert(chave.to_owned(), None);
    }

    fn flush(&mut self) -> Option<&SSTable> {
        let tabela = SSTable::de_memtable(&self.memtable)?;
        self.memtable.clear();
        self.tabelas.push_front(tabela);
        self.tabelas.front()
    }

    fn get(&self, chave: &str) -> Option<Vec<u8>> {
        if let Some(valor) = self.memtable.get(chave) {
            return valor.clone();
        }
        for tabela in &self.tabelas {
            match tabela.buscar(chave) {
                Some(valor) => return valor,
                None => continue,
            }
        }
        None
    }

    /// Junta todas as SSTables em uma só, da mais antiga para a mais nova para
    /// que a versão mais recente vença. Como não sobra tabela antiga embaixo,
    /// tombstones podem ser descartados.
    fn compactar(&mut self) {
        let mut juntas: BTreeMap<String, Valor> = BTreeMap::new();
        for tabela in self.tabelas.iter().rev() {
            for bloco in &tabela.blocos {
                for (chave, valor) in bloco {
                    juntas.insert(chave.clone(), valor.clone());
                }
            }
        }
        let vivas: Vec<_> = juntas
            .into_iter()
            .filter(|(_, valor)| valor.is_some())
            .collect();
        self.tabelas.clear();
        if let Some(tabela) = SSTable::de_entradas(vivas) {
            self.tabelas.push_back(tabela);
        }
    }
}

fn texto(valor: Option<Vec<u8>>) -> String {
    match valor {
        Some(bytes) => format!("{:?}", String::from_utf8_lossy(&bytes)),
        None => "ausente/tombstone".to_owned(),
    }
}

fn main() {
    let mut lsm = Lsm::novo();
    lsm.put("a", "1");
    lsm.put("b", "2");
    lsm.put("c", "3");
    lsm.put("d", "4");
    lsm.flush();
    println!(
        "flush 1: {} entradas, indice={:?}",
        lsm.tabelas[0].total(),
        lsm.tabelas[0].indice.iter().map(|(k, _)| k).collect::<Vec<_>>()
    );

    // Novas escritas ficam na memtable; `c` vira tombstone.
    lsm.put("b", "20");
    lsm.delete("c");
    lsm.put("e", "5");
    lsm.flush();
    println!(
        "flush 2: {} entradas, indice={:?}",
        lsm.tabelas[0].total(),
        lsm.tabelas[0].indice.iter().map(|(k, _)| k).collect::<Vec<_>>()
    );

    println!("get(a) = {}", texto(lsm.get("a")));
    println!("get(b) = {}", texto(lsm.get("b")));
    println!("get(c) = {}", texto(lsm.get("c"))); // tombstone no topo
    println!("get(e) = {}", texto(lsm.get("e")));

    let antes: usize = lsm.tabelas.iter().map(SSTable::total).sum();
    lsm.compactar();
    let depois: usize = lsm.tabelas.iter().map(SSTable::total).sum();
    println!("compactacao: {antes} entradas em 2 tabelas -> {depois} em 1");
    println!("get(b) depois = {}", texto(lsm.get("b")));
    println!("get(c) depois = {}", texto(lsm.get("c")));
}
