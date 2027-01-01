//! Injeção de falhas determinística: relógio manual, rede simulada com
//! atraso/partição/perda/duplicacão e cenário de quórum + fencing.
//!
//! O objetivo é mostrar que falhas de rede e tempo podem ser reproduzidas
//! sem `sleep`, com ordem estável e resultado sempre igual.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Instante(u64);

impl Instante {
    fn ms(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Default)]
struct RelogioManual {
    agora_ms: u64,
}

impl RelogioManual {
    fn agora(&self) -> Instante {
        Instante(self.agora_ms)
    }

    fn avancar(&mut self, ms: u64) {
        self.agora_ms += ms;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Envelope {
    seq: u64,
    de: usize,
    para: usize,
    payload: String,
    entrega_em_ms: u64,
}

#[derive(Debug, Default)]
struct RedeSimulada {
    seq: u64,
    fila: Vec<Envelope>,
    particionados: BTreeSet<usize>,
    atraso_padrao_ms: u64,
    descartar_proximas: usize,
    duplicar_proximas: usize,
    descartadas: usize,
    entregues: usize,
}

impl RedeSimulada {
    fn particionar(&mut self, no: usize) {
        self.particionados.insert(no);
    }

    fn curar(&mut self, no: usize) {
        self.particionados.remove(&no);
    }

    fn descartar_proximas(&mut self, quantidade: usize) {
        self.descartar_proximas = quantidade;
    }

    fn duplicar_proximas(&mut self, quantidade: usize) {
        self.duplicar_proximas = quantidade;
    }

    fn enviar(&mut self, de: usize, para: usize, payload: &str, agora_ms: u64) {
        if self.particionados.contains(&de) || self.particionados.contains(&para) {
            self.descartadas += 1;
            return;
        }
        if self.descartar_proximas > 0 {
            self.descartar_proximas -= 1;
            self.descartadas += 1;
            return;
        }
        let entrega_em_ms = agora_ms + self.atraso_padrao_ms;
        self.seq += 1;
        self.fila.push(Envelope {
            seq: self.seq,
            de,
            para,
            payload: payload.to_owned(),
            entrega_em_ms,
        });
        if self.duplicar_proximas > 0 {
            self.duplicar_proximas -= 1;
            self.seq += 1;
            self.fila.push(Envelope {
                seq: self.seq,
                de,
                para,
                payload: payload.to_owned(),
                entrega_em_ms,
            });
        }
    }

    fn entregar_proximas(&mut self, agora_ms: u64) -> Vec<Envelope> {
        let mut prontos: Vec<Envelope> = self
            .fila
            .iter()
            .filter(|e| e.entrega_em_ms <= agora_ms)
            .cloned()
            .collect();
        self.fila.retain(|e| e.entrega_em_ms > agora_ms);
        prontos.sort_by_key(|e| (e.entrega_em_ms, e.seq));
        self.entregues += prontos.len();
        prontos
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NoArmazenamento {
    valores: BTreeMap<String, (u64, String)>,
    ultimo_token: BTreeMap<String, u64>,
    idempotentes: BTreeMap<String, u64>,
}

impl NoArmazenamento {
    fn novo() -> Self {
        Self {
            valores: BTreeMap::new(),
            ultimo_token: BTreeMap::new(),
            idempotentes: BTreeMap::new(),
        }
    }

    fn aplicar(
        &mut self,
        token: u64,
        idem: &str,
        chave: &str,
        valor: &str,
        versao: u64,
    ) -> Result<u64, String> {
        if let Some(&versao) = self.idempotentes.get(idem) {
            return Ok(versao);
        }
        let atual = self.ultimo_token.get(chave).copied().unwrap_or(0);
        if token < atual {
            return Err(format!(
                "token obsoleto: recebido={token} atual={atual}"
            ));
        }
        self.ultimo_token.insert(chave.to_owned(), token);
        self.valores.insert(chave.to_owned(), (versao, valor.to_owned()));
        self.idempotentes.insert(idem.to_owned(), versao);
        Ok(versao)
    }
}

fn cenario() -> Vec<String> {
    let mut saida = Vec::new();
    let mut relogio = RelogioManual::default();
    let mut rede = RedeSimulada::default();
    let mut nos = [NoArmazenamento::novo(), NoArmazenamento::novo(), NoArmazenamento::novo()];

    // Partição do nó 2: ainda restam dois nós, quórum suficiente.
    rede.particionar(2);
    for no in 0..3 {
        rede.enviar(9, no, "PUT|sku-1|abc|idem-1|1|1", relogio.agora().ms());
    }
    let mut acks = Vec::new();
    for envelope in rede.entregar_proximas(relogio.agora().ms()) {
        if envelope.para < 3 {
            let partes: Vec<&str> = envelope.payload.split('|').collect();
            let token: u64 = partes[4].parse().expect("token");
            let versao: u64 = partes[5].parse().expect("versao");
            let resultado =
                nos[envelope.para].aplicar(token, partes[3], partes[1], partes[2], versao);
            acks.push((envelope.para, resultado));
        }
    }
    saida.push(format!("escrita na particao: acks={acks:?}"));

    // A resposta se perdeu; o cliente repete com o mesmo idem e a rede
    // duplica uma das requisições.
    rede.descartar_proximas(1);
    rede.duplicar_proximas(1);
    let mut respostas = Vec::new();
    for no in 0..3 {
        rede.enviar(9, no, "PUT|sku-1|abc|idem-1|1|1", relogio.agora().ms());
    }
    for envelope in rede.entregar_proximas(relogio.agora().ms()) {
        if envelope.para < 3 {
            let partes: Vec<&str> = envelope.payload.split('|').collect();
            let token: u64 = partes[4].parse().expect("token");
            let versao: u64 = partes[5].parse().expect("versao");
            let resultado =
                nos[envelope.para].aplicar(token, partes[3], partes[1], partes[2], versao);
            respostas.push((envelope.para, resultado));
        }
    }
    saida.push(format!(
        "retry com mesmo idem: respostas={respostas:?} versoes=({},{})",
        nos[0].valores["sku-1"].0, nos[1].valores["sku-1"].0
    ));

    // O lease antigo expira e o novo líder assume com token 2.
    relogio.avancar(100);
    rede.curar(2);
    rede.atraso_padrao_ms = 50;
    for no in 0..3 {
        rede.enviar(9, no, "PUT|sku-1|novo|idem-2|2|2", relogio.agora().ms());
    }
    for envelope in rede.entregar_proximas(relogio.agora().ms()) {
        assert!(nos[envelope.para]
            .aplicar(2, "idem-2", "sku-1", "novo", 2)
            .is_ok());
    }
    relogio.avancar(50);
    for envelope in rede.entregar_proximas(relogio.agora().ms()) {
        assert!(nos[envelope.para]
            .aplicar(2, "idem-2", "sku-1", "novo", 2)
            .is_ok());
    }
    saida.push(format!(
        "escrita nova: versao={} valor={:?}",
        nos[0].valores["sku-1"].0, nos[0].valores["sku-1"].1
    ));

    // Mensagem atrasada do líder antigo chega depois do novo líder.
    rede.atraso_padrao_ms = 0;
    for no in 0..3 {
        rede.enviar(9, no, "PUT|sku-1|velho|idem-3|1|3", relogio.agora().ms());
    }
    let mut atrasadas = Vec::new();
    for envelope in rede.entregar_proximas(relogio.agora().ms()) {
        if envelope.para < 3 {
            let resultado = nos[envelope.para].aplicar(1, "idem-3", "sku-1", "velho", 3);
            atrasadas.push((envelope.para, resultado));
        }
    }
    saida.push(format!("mensagem atrasada do lider antigo: {atrasadas:?}"));
    saida.push(format!(
        "estado final: n0={:?} n1={:?} n2={:?} descartadas={} entregues={}",
        nos[0].valores["sku-1"], nos[1].valores["sku-1"], nos[2].valores["sku-1"],
        rede.descartadas, rede.entregues
    ));
    saida
}

fn main() {
    let primeira = cenario();
    let segunda = cenario();
    for linha in &primeira {
        println!("{linha}");
    }
    println!("deterministico={}", primeira == segunda);

    // O mesmo tipo de relógio serve para prazos sem `sleep`.
    let inicio = Instante(0);
    let deadline = Duration::from_millis(300);
    let mut relogio = RelogioManual::default();
    relogio.avancar(299);
    let expirou_antes = relogio.agora().ms() - inicio.ms() >= deadline.as_millis() as u64;
    relogio.avancar(1);
    let expirou_depois = relogio.agora().ms() - inicio.ms() >= deadline.as_millis() as u64;
    println!("deadline: antes={expirou_antes} depois={expirou_depois}");
}
