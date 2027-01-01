//! Raft em miniatura: termos, eleição, log matching, commit por maioria e
//! segurança com partição e candidato desatualizado.
//!
//! As mensagens são aplicadas de forma síncrona e determinística; a partição
//! apenas bloqueia a troca entre nós.

use std::collections::BTreeMap;

const NOS: usize = 3;
const QUORUM: usize = NOS / 2 + 1;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entrada {
    indice: u64,
    termo: u64,
    chave: String,
    valor: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Estado {
    Seguidor,
    Candidato,
    Lider,
}

#[derive(Debug, Clone)]
struct No {
    id: usize,
    termo: u64,
    votou_para: Option<usize>,
    estado: Estado,
    log: Vec<Entrada>,
    commit_index: u64,
    applied_index: u64,
    estado_maquina: BTreeMap<String, String>,
}

impl No {
    fn novo(id: usize) -> Self {
        Self {
            id,
            termo: 0,
            votou_para: None,
            estado: Estado::Seguidor,
            log: Vec::new(),
            commit_index: 0,
            applied_index: 0,
            estado_maquina: BTreeMap::new(),
        }
    }

    fn ultimo_indice(&self) -> u64 {
        self.log.len() as u64
    }

    fn ultimo_termo(&self) -> u64 {
        self.log.last().map(|e| e.termo).unwrap_or(0)
    }

    fn aplicar(&mut self) {
        let commit = self.commit_index.min(self.ultimo_indice());
        if commit > self.commit_index {
            self.commit_index = commit;
        }
        while self.applied_index < self.commit_index {
            self.applied_index += 1;
            if let Some(entrada) = self.log.get((self.applied_index - 1) as usize) {
                self.estado_maquina
                    .insert(entrada.chave.clone(), entrada.valor.clone());
            }
        }
    }
}

struct Cluster {
    nos: Vec<No>,
    particionados: Vec<bool>,
    lideres_eleitos: Vec<(u64, usize)>,
}

impl Cluster {
    fn novo() -> Self {
        Self {
            nos: (0..NOS).map(No::novo).collect(),
            particionados: vec![false; NOS],
            lideres_eleitos: Vec::new(),
        }
    }

    fn particionar(&mut self, id: usize) {
        self.particionados[id] = true;
    }

    fn curar(&mut self, id: usize) {
        self.particionados[id] = false;
    }

    fn request_vote(
        &mut self,
        peer: usize,
        candidato: usize,
        termo: u64,
        ultimo_indice: u64,
        ultimo_termo: u64,
    ) -> (bool, u64) {
        let no = &mut self.nos[peer];
        if termo < no.termo {
            return (false, no.termo);
        }
        if termo > no.termo {
            no.termo = termo;
            no.estado = Estado::Seguidor;
            no.votou_para = None;
        }
        let atualizado = ultimo_termo > no.ultimo_termo()
            || (ultimo_termo == no.ultimo_termo() && ultimo_indice >= no.ultimo_indice());
        let pode_votar = no.votou_para.is_none() || no.votou_para == Some(candidato);
        if pode_votar && atualizado {
            no.votou_para = Some(candidato);
            (true, no.termo)
        } else {
            (false, no.termo)
        }
    }

    fn iniciar_eleicao(&mut self, id: usize) {
        if self.particionados[id] || self.nos[id].estado == Estado::Lider {
            return;
        }
        let termo = {
            let no = &mut self.nos[id];
            no.termo += 1;
            no.estado = Estado::Candidato;
            no.votou_para = Some(id);
            no.termo
        };
        let ultimo_indice = self.nos[id].ultimo_indice();
        let ultimo_termo = self.nos[id].ultimo_termo();
        let mut votos = 1;
        let mut maior_termo = termo;
        for peer in 0..NOS {
            if peer == id || self.particionados[peer] {
                continue;
            }
            let (votou, termo_peer) =
                self.request_vote(peer, id, termo, ultimo_indice, ultimo_termo);
            maior_termo = maior_termo.max(termo_peer);
            if votou {
                votos += 1;
            }
        }
        if maior_termo > termo {
            let no = &mut self.nos[id];
            no.termo = maior_termo;
            no.estado = Estado::Seguidor;
            no.votou_para = None;
            return;
        }
        if votos >= QUORUM {
            self.nos[id].estado = Estado::Lider;
            self.lideres_eleitos.push((termo, id));
        }
    }

    /// Copia o log do líder para um seguidor alcançável.
    /// Devolve `Ok(true)` se o seguidor ficou com todo o log, `Ok(false)` se
    /// está particionado e `Err(termo)` se o seguidor tem termo maior.
    fn replicar_peer(&mut self, peer: usize, lider_id: usize) -> Result<bool, u64> {
        if self.particionados[peer] {
            return Ok(false);
        }
        let lider_termo = self.nos[lider_id].termo;
        let lider_log = self.nos[lider_id].log.clone();
        let lider_commit = self.nos[lider_id].commit_index;

        let peer_no = &mut self.nos[peer];
        if peer_no.termo > lider_termo {
            return Err(peer_no.termo);
        }
        if lider_termo > peer_no.termo {
            peer_no.termo = lider_termo;
            peer_no.estado = Estado::Seguidor;
            peer_no.votou_para = None;
        }
        if peer_no.estado == Estado::Lider {
            peer_no.estado = Estado::Seguidor;
        }
        let mut iguais = 0;
        while iguais < peer_no.log.len()
            && iguais < lider_log.len()
            && peer_no.log[iguais] == lider_log[iguais]
        {
            iguais += 1;
        }
        if iguais < peer_no.log.len() {
            peer_no.log.truncate(iguais);
        }
        if iguais < lider_log.len() {
            peer_no.log.extend_from_slice(&lider_log[iguais..]);
        }
        let commit = lider_commit.min(peer_no.ultimo_indice());
        if commit > peer_no.commit_index {
            peer_no.commit_index = commit;
        }
        peer_no.aplicar();
        Ok(peer_no.ultimo_indice() == lider_log.len() as u64)
    }

    fn replicar_para_todos(&mut self, lider_id: usize) -> usize {
        let mut replicados = 1;
        let mut termo_maior = 0;
        for peer in 0..NOS {
            if peer == lider_id {
                continue;
            }
            match self.replicar_peer(peer, lider_id) {
                Ok(true) => replicados += 1,
                Ok(false) => {}
                Err(termo) => termo_maior = termo_maior.max(termo),
            }
        }
        if termo_maior > self.nos[lider_id].termo {
            let lider = &mut self.nos[lider_id];
            lider.termo = termo_maior;
            lider.estado = Estado::Seguidor;
            lider.votou_para = None;
        }
        replicados
    }

    fn propagar_commit(&mut self, lider_id: usize) {
        let commit = self.nos[lider_id].commit_index;
        for peer in 0..NOS {
            if peer == lider_id || self.particionados[peer] {
                continue;
            }
            let peer_no = &mut self.nos[peer];
            let commit_peer = commit.min(peer_no.ultimo_indice());
            if commit_peer > peer_no.commit_index {
                peer_no.commit_index = commit_peer;
                peer_no.aplicar();
            }
        }
    }

    fn replicar(&mut self, lider_id: usize, chave: &str, valor: &str) -> Result<u64, &'static str> {
        if self.nos[lider_id].estado != Estado::Lider {
            return Err("no nao e lider");
        }
        let termo = self.nos[lider_id].termo;
        let indice = self.nos[lider_id].ultimo_indice() + 1;
        self.nos[lider_id].log.push(Entrada {
            indice,
            termo,
            chave: chave.to_owned(),
            valor: valor.to_owned(),
        });
        let replicados = self.replicar_para_todos(lider_id);
        if self.nos[lider_id].estado != Estado::Lider {
            return Err("lideranca perdida ao replicar");
        }
        if replicados < QUORUM {
            return Err("sem quorum para commit");
        }
        self.nos[lider_id].commit_index = indice;
        self.nos[lider_id].aplicar();
        self.propagar_commit(lider_id);
        Ok(indice)
    }

    fn sincronizar(&mut self, lider_id: usize) {
        if self.nos[lider_id].estado != Estado::Lider {
            return;
        }
        let replicados = self.replicar_para_todos(lider_id);
        if replicados < QUORUM {
            return;
        }
        let indice = self.nos[lider_id].ultimo_indice();
        if indice > self.nos[lider_id].commit_index {
            self.nos[lider_id].commit_index = indice;
            self.nos[lider_id].aplicar();
            self.propagar_commit(lider_id);
        }
    }

    fn lider_atual(&self) -> Option<(u64, usize)> {
        self.nos
            .iter()
            .filter(|no| no.estado == Estado::Lider)
            .map(|no| (no.termo, no.id))
            .max()
    }

    fn resumo(&self, id: usize) -> String {
        let no = &self.nos[id];
        format!(
            "no={} termo={} estado={:?} log={} commit={} applied={} estado_maquina={:?}",
            no.id,
            no.termo,
            no.estado,
            no.ultimo_indice(),
            no.commit_index,
            no.applied_index,
            no.estado_maquina
        )
    }
}

fn main() {
    let mut cluster = Cluster::novo();

    cluster.iniciar_eleicao(1);
    println!("eleicao inicial: {:?}", cluster.lider_atual());
    let i1 = cluster.replicar(1, "a", "1").expect("replicar a");
    println!("replicado a em indice={i1}: {}", cluster.resumo(1));

    cluster.particionar(1);
    cluster.iniciar_eleicao(2);
    println!(
        "particao do lider 1: novo lider={:?}",
        cluster.lider_atual()
    );
    let i2 = cluster.replicar(2, "b", "2").expect("replicar b");
    println!("replicado b em indice={i2}: {}", cluster.resumo(2));
    println!("no 1 isolado: {}", cluster.resumo(1));

    cluster.curar(1);
    cluster.iniciar_eleicao(1);
    println!(
        "candidato desatualizado no 1: lider_atual={:?} log_no1={}",
        cluster.lider_atual(),
        cluster.nos[1].ultimo_indice()
    );

    cluster.iniciar_eleicao(0);
    println!("novo termo no no 0: {:?}", cluster.lider_atual());
    cluster.sincronizar(0);
    println!("no 1 reaproveitado: {}", cluster.resumo(1));

    let mut termos = std::collections::BTreeSet::new();
    let lider_unico_por_termo = cluster
        .lideres_eleitos
        .iter()
        .all(|(termo, _)| termos.insert(*termo));
    let estado_igual = cluster
        .nos
        .iter()
        .all(|no| no.estado_maquina == cluster.nos[0].estado_maquina);
    println!(
        "seguranca: lider_unico_por_termo={} estado_convergido={} eleitos={:?}",
        lider_unico_por_termo, estado_igual, cluster.lideres_eleitos
    );
}
