//! Replicação líder-seguidor: log indexado, commit por maioria e
//! `applied_index` na máquina de estados.
//!
//! A rede é simulada por estado de partição e entrega imediata para o exemplo
//! ficar determinístico.

use std::collections::BTreeMap;

const NOS: usize = 3;
const QUORUM: usize = NOS / 2 + 1;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Comando {
    Inserir { chave: String, valor: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entrada {
    indice: u64,
    termo: u64,
    comando: Comando,
}

#[derive(Debug, Clone, Default)]
struct Log {
    entradas: Vec<Entrada>,
    commit_index: u64,
    applied_index: u64,
}

impl Log {
    fn ultimo_indice(&self) -> u64 {
        self.entradas.last().map(|e| e.indice).unwrap_or(0)
    }

    fn ultimo_termo(&self) -> u64 {
        self.entradas.last().map(|e| e.termo).unwrap_or(0)
    }

    fn anexar(&mut self, comando: Comando, termo: u64) -> u64 {
        let indice = self.ultimo_indice() + 1;
        self.entradas.push(Entrada {
            indice,
            termo,
            comando,
        });
        indice
    }

    fn aplicar_ate(&mut self, commit: u64, estado: &mut BTreeMap<String, String>) -> usize {
        let commit = commit.min(self.ultimo_indice());
        if commit > self.commit_index {
            self.commit_index = commit;
        }
        let mut aplicadas = 0;
        while self.applied_index < self.commit_index {
            self.applied_index += 1;
            if let Some(entrada) = self
                .entradas
                .iter()
                .find(|e| e.indice == self.applied_index)
            {
                match &entrada.comando {
                    Comando::Inserir { chave, valor } => {
                        estado.insert(chave.clone(), valor.clone());
                    }
                }
                aplicadas += 1;
            }
        }
        aplicadas
    }
}

#[derive(Debug, Default)]
struct Seguidor {
    log: Log,
    estado: BTreeMap<String, String>,
    match_index: u64,
}

struct Cluster {
    termo: u64,
    lider: Log,
    estado_lider: BTreeMap<String, String>,
    seguidores: Vec<Seguidor>,
    particionados: Vec<bool>,
}

impl Cluster {
    fn novo() -> Self {
        Self {
            termo: 1,
            lider: Log::default(),
            estado_lider: BTreeMap::new(),
            seguidores: (0..NOS - 1).map(|_| Seguidor::default()).collect(),
            particionados: vec![false; NOS],
        }
    }

    fn particionar(&mut self, no: usize) {
        self.particionados[no] = true;
    }

    fn curar(&mut self, no: usize) {
        self.particionados[no] = false;
    }

    fn enviar_para(&mut self, seg: usize) {
        if self.particionados[seg + 1] {
            return;
        }
        let inicio = self.seguidores[seg].match_index + 1;
        let pendentes: Vec<Entrada> = self
            .lider
            .entradas
            .iter()
            .filter(|e| e.indice >= inicio)
            .cloned()
            .collect();
        if !pendentes.is_empty() {
            let seguidor = &mut self.seguidores[seg];
            seguidor.log.entradas.extend(pendentes);
            seguidor.match_index = seguidor.log.ultimo_indice();
        }
        let commit = self.lider.commit_index;
        let Seguidor { log, estado, .. } = &mut self.seguidores[seg];
        log.aplicar_ate(commit, estado);
    }

    fn aplicar_e_propagar(&mut self) {
        self.lider
            .aplicar_ate(self.lider.commit_index, &mut self.estado_lider);
        for seg in 0..self.seguidores.len() {
            self.enviar_para(seg);
        }
    }

    fn acks_para(&self, indice: u64) -> usize {
        let mut acks = 1;
        for seg in 0..self.seguidores.len() {
            if !self.particionados[seg + 1] && self.seguidores[seg].match_index >= indice {
                acks += 1;
            }
        }
        acks
    }

    fn propor(&mut self, chave: &str, valor: &str) -> Result<u64, &'static str> {
        let indice = self.lider.anexar(
            Comando::Inserir {
                chave: chave.to_owned(),
                valor: valor.to_owned(),
            },
            self.termo,
        );
        for seg in 0..self.seguidores.len() {
            self.enviar_para(seg);
        }
        if self.acks_para(indice) >= QUORUM {
            self.lider.commit_index = indice;
            self.aplicar_e_propagar();
            Ok(indice)
        } else {
            Err("sem quorum: entrada ficou sem commit")
        }
    }

    fn sincronizar(&mut self) {
        for seg in 0..self.seguidores.len() {
            self.enviar_para(seg);
        }
        let ultimo = self.lider.ultimo_indice();
        if ultimo > self.lider.commit_index && self.acks_para(ultimo) >= QUORUM {
            self.lider.commit_index = ultimo;
            self.aplicar_e_propagar();
        }
    }

    fn resumo(&self) -> String {
        let seg1 = &self.seguidores[0];
        let seg2 = &self.seguidores[1];
        format!(
            "lider(indice={}, commit={}, applied={}, estado={:?}) seg1(indice={}, applied={}) seg2(indice={}, applied={})",
            self.lider.ultimo_indice(),
            self.lider.commit_index,
            self.lider.applied_index,
            self.estado_lider,
            seg1.log.ultimo_indice(),
            seg1.log.applied_index,
            seg2.log.ultimo_indice(),
            seg2.log.applied_index,
        )
    }
}

fn main() {
    let mut cluster = Cluster::novo();

    let i1 = cluster.propor("a", "1").expect("primeira escrita");
    println!("escrita 1 commitada em indice={i1}: {}", cluster.resumo());

    cluster.particionar(2);
    let i2 = cluster.propor("b", "2").expect("maioria com no 2 fora");
    println!("escrita 2 com no 2 particionado, indice={i2}: {}", cluster.resumo());

    cluster.curar(2);
    cluster.sincronizar();
    println!("no 2 curado e sincronizado: {}", cluster.resumo());

    cluster.particionar(1);
    cluster.particionar(2);
    let falha = cluster.propor("c", "3");
    println!("escrita 3 sem maioria: {falha:?}");
    println!("lider manteve entrada sem commit: {}", cluster.resumo());

    cluster.curar(1);
    cluster.curar(2);
    cluster.sincronizar();
    println!("maioria voltou e entrada pendente commitou: {}", cluster.resumo());
    println!(
        "ultimo_termo_do_lider={} e seguidores_aplicaram={}",
        cluster.lider.ultimo_termo(),
        cluster.seguidores.iter().filter(|s| s.log.applied_index == 3).count()
    );
}
