//! Snapshot, compactação do log e recuperação de um nó replicado.
//!
//! O snapshot guarda o estado da máquina de estados até um índice e permite
//! descartar as entradas antigas do log. Um seguidor que ficou muito atrás
//! recebe o snapshot e depois só as entradas posteriores.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Snapshot {
    ultimo_indice: u64,
    ultimo_termo: u64,
    estado: BTreeMap<String, String>,
    checksum: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entrada {
    indice: u64,
    termo: u64,
    chave: String,
    valor: String,
}

#[derive(Debug, Clone, Default)]
struct No {
    primeiro_indice: u64,
    log: Vec<Entrada>,
    commit_index: u64,
    applied_index: u64,
    estado_maquina: BTreeMap<String, String>,
    snapshot: Option<Snapshot>,
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn checksum_snapshot(snapshot: &Snapshot) -> u64 {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&snapshot.ultimo_indice.to_be_bytes());
    bytes.extend_from_slice(&snapshot.ultimo_termo.to_be_bytes());
    for (chave, valor) in &snapshot.estado {
        bytes.extend_from_slice(chave.as_bytes());
        bytes.push(b'=');
        bytes.extend_from_slice(valor.as_bytes());
        bytes.push(b';');
    }
    fnv1a(&bytes)
}

impl No {
    fn novo() -> Self {
        Self {
            primeiro_indice: 1,
            ..Self::default()
        }
    }

    fn ultimo_indice(&self) -> u64 {
        self.log
            .last()
            .map(|e| e.indice)
            .unwrap_or(self.primeiro_indice - 1)
    }

    fn entrada(&self, indice: u64) -> Option<&Entrada> {
        if indice < self.primeiro_indice {
            return None;
        }
        self.log.get((indice - self.primeiro_indice) as usize)
    }

    fn anexar(&mut self, termo: u64, chave: &str, valor: &str) -> u64 {
        let indice = self.ultimo_indice() + 1;
        self.log.push(Entrada {
            indice,
            termo,
            chave: chave.to_owned(),
            valor: valor.to_owned(),
        });
        indice
    }

    fn aplicar_ate(&mut self, commit: u64) {
        let commit = commit.min(self.ultimo_indice());
        if commit > self.commit_index {
            self.commit_index = commit;
        }
        while self.applied_index < self.commit_index {
            self.applied_index += 1;
            if let Some(entrada) = self.entrada(self.applied_index).cloned() {
                self.estado_maquina
                    .insert(entrada.chave, entrada.valor);
            }
        }
    }

    fn criar_snapshot(&mut self, indice: u64) -> Snapshot {
        assert!(
            indice == self.applied_index,
            "snapshot precisa ser do indice aplicado"
        );
        let snap = Snapshot {
            ultimo_indice: indice,
            ultimo_termo: self
                .entrada(indice)
                .map(|e| e.termo)
                .or_else(|| self.snapshot.as_ref().map(|s| s.ultimo_termo))
                .unwrap_or(0),
            estado: self.estado_maquina.clone(),
            checksum: 0,
        };
        let checksum = checksum_snapshot(&snap);
        let snap = Snapshot { checksum, ..snap };
        self.snapshot = Some(snap.clone());
        self.log.retain(|e| e.indice > indice);
        self.primeiro_indice = indice + 1;
        snap
    }

    fn recuperar(&mut self) -> Result<(), &'static str> {
        let Some(snap) = self.snapshot.clone() else {
            return Err("sem snapshot");
        };
        if snap.checksum != checksum_snapshot(&snap) {
            return Err("checksum invalido");
        }
        self.estado_maquina = snap.estado;
        self.applied_index = snap.ultimo_indice;
        self.commit_index = self.commit_index.max(snap.ultimo_indice);
        self.primeiro_indice = snap.ultimo_indice + 1;
        self.log.retain(|e| e.indice > snap.ultimo_indice);
        self.aplicar_ate(self.commit_index);
        Ok(())
    }

    fn instalar_snapshot(&mut self, snap: Snapshot, sufixo: Vec<Entrada>, commit: u64) {
        self.estado_maquina = snap.estado.clone();
        self.applied_index = snap.ultimo_indice;
        self.primeiro_indice = snap.ultimo_indice + 1;
        self.snapshot = Some(snap);
        self.log = sufixo;
        self.commit_index = commit;
        self.aplicar_ate(commit);
    }
}

fn main() {
    let mut lider = No::novo();
    for i in 1..=6u64 {
        lider.anexar(i, &format!("k{i}"), &format!("v{i}"));
    }
    lider.aplicar_ate(4);
    let snap = lider.criar_snapshot(4);
    println!(
        "antes de aplicar o sufixo: snapshot_indice={} chaves_no_snapshot={} log_restante={}",
        snap.ultimo_indice,
        snap.estado.len(),
        lider.log.len()
    );
    lider.aplicar_ate(6);
    println!(
        "apos aplicar 5 e 6: commit={} applied={} primeiro_indice={} entradas_no_log={}",
        lider.commit_index,
        lider.applied_index,
        lider.primeiro_indice,
        lider.log.len()
    );
    println!(
        "checksum_valido={} estado_chaves={}",
        snap.checksum == checksum_snapshot(&snap),
        lider.estado_maquina.len()
    );

    let sufixo = lider.log.clone();
    let mut recuperado = No::novo();
    recuperado.snapshot = Some(snap.clone());
    recuperado.primeiro_indice = snap.ultimo_indice + 1;
    recuperado.log = sufixo.clone();
    recuperado.commit_index = 6;
    let resultado = recuperado.recuperar();
    println!(
        "recuperacao: ok={:?} applied={} snapshot={} estado_igual={}",
        resultado,
        recuperado.applied_index,
        recuperado.snapshot.as_ref().map(|s| s.ultimo_indice).unwrap_or(0),
        recuperado.estado_maquina == lider.estado_maquina
    );

    let mut atrasado = No::novo();
    atrasado.anexar(1, "k1", "v1");
    atrasado.anexar(2, "k2", "v2");
    atrasado.aplicar_ate(2);
    println!(
        "seguidor atrasado antes: ultimo_indice={} applied={} snapshot={}",
        atrasado.ultimo_indice(),
        atrasado.applied_index,
        atrasado.snapshot.as_ref().map(|s| s.ultimo_indice).unwrap_or(0)
    );
    atrasado.instalar_snapshot(snap.clone(), sufixo, 6);
    println!(
        "seguidor atrasado depois: ultimo_indice={} applied={} snapshot={} estado_igual={}",
        atrasado.ultimo_indice(),
        atrasado.applied_index,
        atrasado.snapshot.as_ref().map(|s| s.ultimo_indice).unwrap_or(0),
        atrasado.estado_maquina == lider.estado_maquina
    );
}
