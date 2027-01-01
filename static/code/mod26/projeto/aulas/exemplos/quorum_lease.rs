//! Quórum de escrita/leitura e fencing tokens para leases.
//!
//! Três nós simulados guardam pares (versão, valor). Uma escrita precisa de
//! dois acks; uma leitura consulta dois nós e escolhe a maior versão. O
//! emissor de lease gera tokens crescentes; o armazenamento rejeita tokens
//! menores que o último já vistos por chave.

use std::collections::BTreeMap;

const NOS: usize = 3;
const QUORUM_ESCRITA: usize = 2;
const QUORUM_LEITURA: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
struct ErroQuorum;

#[derive(Default)]
struct Cluster {
    nos: Vec<BTreeMap<String, (u64, String)>>,
    versoes: BTreeMap<String, u64>,
    alcanzaveis: Vec<bool>,
    ultimo_token: BTreeMap<String, u64>,
}

impl Cluster {
    fn novo() -> Self {
        Self {
            nos: (0..NOS).map(|_| BTreeMap::new()).collect(),
            versoes: BTreeMap::new(),
            alcanzaveis: vec![true; NOS],
            ultimo_token: BTreeMap::new(),
        }
    }

    fn derrubar(&mut self, no: usize) {
        self.alcanzaveis[no] = false;
    }

    fn restaurar(&mut self, no: usize) {
        self.alcanzaveis[no] = true;
    }

    fn escrever_sem_token(&mut self, chave: &str, valor: &str) -> Result<u64, ErroQuorum> {
        let versao = self.versoes.get(chave).copied().unwrap_or(0) + 1;
        let mut acks = 0;
        for no in 0..NOS {
            if self.alcanzaveis[no] {
                self.nos[no].insert(chave.to_owned(), (versao, valor.to_owned()));
                acks += 1;
            }
        }
        if acks >= QUORUM_ESCRITA {
            self.versoes.insert(chave.to_owned(), versao);
            Ok(versao)
        } else {
            Err(ErroQuorum)
        }
    }

    fn escrever_com_token(
        &mut self,
        token: u64,
        chave: &str,
        valor: &str,
    ) -> Result<u64, ErroEscrita> {
        let atual = self.ultimo_token.get(chave).copied().unwrap_or(0);
        if token < atual {
            return Err(ErroEscrita::TokenObsoleto { recebido: token, atual });
        }
        let versao = self
            .escrever_sem_token(chave, valor)
            .map_err(|_| ErroEscrita::SemQuorum)?;
        self.ultimo_token.insert(chave.to_owned(), token);
        Ok(versao)
    }

    fn ler(&self, chave: &str) -> Result<Option<(u64, String)>, ErroQuorum> {
        let mut respostas = Vec::new();
        for no in 0..NOS {
            if self.alcanzaveis[no] {
                if let Some(valor) = self.nos[no].get(chave) {
                    respostas.push(valor.clone());
                }
            }
        }
        if respostas.len() < QUORUM_LEITURA {
            return Err(ErroQuorum);
        }
        Ok(respostas.into_iter().max_by_key(|(versao, _)| *versao))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ErroEscrita {
    SemQuorum,
    TokenObsoleto { recebido: u64, atual: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Lease {
    dono: String,
    token: u64,
    expira_ms: u64,
}

impl Lease {
    fn valido(&self, agora_ms: u64) -> bool {
        agora_ms < self.expira_ms
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ErroLease {
    LeaseAtiva { dono: String, token: u64 },
    LeaseExpirada,
    TokenDesconhecido,
}

struct EmissorLease {
    proximo_token: u64,
    atual: Option<Lease>,
}

impl EmissorLease {
    fn novo() -> Self {
        Self {
            proximo_token: 1,
            atual: None,
        }
    }

    fn conceder(
        &mut self,
        dono: &str,
        agora_ms: u64,
        duracao_ms: u64,
    ) -> Result<Lease, ErroLease> {
        if let Some(atual) = &self.atual {
            if atual.valido(agora_ms) {
                return Err(ErroLease::LeaseAtiva {
                    dono: atual.dono.clone(),
                    token: atual.token,
                });
            }
        }
        let lease = Lease {
            dono: dono.to_owned(),
            token: self.proximo_token,
            expira_ms: agora_ms + duracao_ms,
        };
        self.proximo_token += 1;
        self.atual = Some(lease.clone());
        Ok(lease)
    }

    fn renovar(
        &mut self,
        token: u64,
        agora_ms: u64,
        duracao_ms: u64,
    ) -> Result<Lease, ErroLease> {
        let atual = self.atual.as_mut().ok_or(ErroLease::TokenDesconhecido)?;
        if atual.token != token {
            return Err(ErroLease::TokenDesconhecido);
        }
        if !atual.valido(agora_ms) {
            return Err(ErroLease::LeaseExpirada);
        }
        atual.expira_ms = agora_ms + duracao_ms;
        Ok(atual.clone())
    }
}

fn main() {
    let mut cluster = Cluster::novo();
    let versao = cluster
        .escrever_sem_token("sku-1", "abc")
        .expect("quorum inicial");
    println!(
        "quorum escrita: versao={versao} leitura={:?}",
        cluster.ler("sku-1").expect("leitura")
    );

    cluster.derrubar(2);
    let versao = cluster
        .escrever_sem_token("sku-1", "abc-v2")
        .expect("quorum com um nó fora");
    println!(
        "com um nó fora: versao={versao} acks_esperados={QUORUM_ESCRITA}"
    );
    cluster.derrubar(1);
    println!(
        "com dois nós fora: escrita={:?}",
        cluster.escrever_sem_token("sku-1", "abc-v3")
    );
    cluster.restaurar(1);

    cluster.restaurar(2);

    let mut emissor = EmissorLease::novo();
    let lider1 = emissor.conceder("lider-1", 0, 100).expect("lease 1");
    println!("lease lider1: {:?}", lider1);

    let r1 = cluster
        .escrever_com_token(lider1.token, "sku-1", "valor-lider1")
        .expect("escrita lider1");
    println!("escrita lider1: versao={r1}");

    // O lider1 para por tempo suficiente para o lease expirar em t=100.
    let atrasada = lider1.clone();
    let lider2 = emissor.conceder("lider-2", 101, 100).expect("lease 2");
    println!("lease lider2: {:?}", lider2);

    let r2 = cluster
        .escrever_com_token(lider2.token, "sku-1", "valor-lider2")
        .expect("escrita lider2");
    println!("escrita lider2: versao={r2}");

    // A mensagem atrasada do lider1 chega com token antigo.
    let r3 = cluster.escrever_com_token(atrasada.token, "sku-1", "valor-antigo");
    println!("escrita atrasada do lider1: {r3:?}");
    println!(
        "valor final: {:?}",
        cluster.ler("sku-1").expect("leitura final")
    );

    let renovar_antigo = emissor.renovar(lider1.token, 150, 100);
    println!("renovar lease antigo: {renovar_antigo:?}");
    let renovar_expirado = emissor.renovar(lider2.token, 250, 100);
    println!("renovar lease expirado: {renovar_expirado:?}");
}
