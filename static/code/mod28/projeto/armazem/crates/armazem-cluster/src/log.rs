//! Log replicado: entradas ordenadas por índice e termo, commit_index e
//! applied_index.

use std::collections::BTreeMap;

pub const NOS: usize = 3;
pub const QUORUM: usize = NOS / 2 + 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comando {
    Inserir { chave: String, valor: String },
    Remover { chave: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    pub indice: u64,
    pub termo: u64,
    pub comando: Comando,
}

#[derive(Debug, Clone)]
pub struct Log {
    pub entradas: Vec<Entrada>,
    pub commit_index: u64,
    pub applied_index: u64,
    pub primeiro_indice: u64,
}

impl Default for Log {
    fn default() -> Self {
        Self {
            entradas: Vec::new(),
            commit_index: 0,
            applied_index: 0,
            primeiro_indice: 1,
        }
    }
}

impl Log {
    #[must_use]
    pub fn ultimo_indice(&self) -> u64 {
        self.entradas
            .last()
            .map(|e| e.indice)
            .unwrap_or(self.primeiro_indice - 1)
    }

    #[must_use]
    pub fn ultimo_termo(&self) -> u64 {
        self.entradas.last().map(|e| e.termo).unwrap_or(0)
    }

    pub fn anexar(&mut self, comando: Comando, termo: u64) -> u64 {
        let indice = self.ultimo_indice() + 1;
        self.entradas.push(Entrada {
            indice,
            termo,
            comando,
        });
        indice
    }

    #[must_use]
    pub fn entrada(&self, indice: u64) -> Option<&Entrada> {
        if indice < self.primeiro_indice {
            return None;
        }
        self.entradas
            .get((indice - self.primeiro_indice) as usize)
            .filter(|e| e.indice == indice)
    }

    pub fn truncar_desde(&mut self, indice: u64) {
        self.entradas.retain(|e| e.indice < indice);
        self.commit_index = self.commit_index.min(self.ultimo_indice());
        self.applied_index = self.applied_index.min(self.commit_index);
    }

    pub fn aplicar_ate(&mut self, commit: u64, estado: &mut BTreeMap<String, String>) -> usize {
        let commit = commit.min(self.ultimo_indice());
        if commit > self.commit_index {
            self.commit_index = commit;
        }
        let mut aplicadas = 0;
        while self.applied_index < self.commit_index {
            self.applied_index += 1;
            if let Some(entrada) = self.entrada(self.applied_index).cloned() {
                match entrada.comando {
                    Comando::Inserir { chave, valor } => {
                        estado.insert(chave, valor);
                    }
                    Comando::Remover { chave } => {
                        estado.remove(&chave);
                    }
                }
                aplicadas += 1;
            }
        }
        aplicadas
    }
}
