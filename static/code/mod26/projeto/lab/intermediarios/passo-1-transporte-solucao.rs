//! Passo 1 do laboratório do Módulo 08: transporte e relógio simulados.
//!
//! Nada aqui usa `sleep` ou rede real: a fila de entrega é ordenada por
//! `(entrega_em_ms, seq)` e o tempo só anda quando `avancar` é chamado.
//! Rode com `rustc --edition 2024 --test passo-1-transporte-solucao.rs`.

use std::collections::BTreeSet;

pub const NOS: usize = 3;
pub const CLIENTE: usize = NOS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct RelogioManual {
    agora_ms: u64,
}

impl RelogioManual {
    pub fn novo() -> Self {
        Self::default()
    }

    pub fn agora_ms(&self) -> u64 {
        self.agora_ms
    }

    pub fn avancar(&mut self, ms: u64) {
        self.agora_ms += ms;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub seq: u64,
    pub de: usize,
    pub para: usize,
    pub payload: Vec<u8>,
    pub entrega_em_ms: u64,
}

#[derive(Debug, Default)]
pub struct RedeSimulada {
    relogio: RelogioManual,
    seq: u64,
    fila: Vec<Envelope>,
    particionados: BTreeSet<usize>,
    atraso_padrao_ms: u64,
    descartar_proximas: usize,
    duplicar_proximas: usize,
    pub descartadas: usize,
    pub entregues: usize,
}

impl RedeSimulada {
    pub fn nova() -> Self {
        Self::default()
    }

    pub fn agora_ms(&self) -> u64 {
        self.relogio.agora_ms()
    }

    pub fn avancar(&mut self, ms: u64) {
        self.relogio.avancar(ms);
    }

    pub fn definir_atraso(&mut self, ms: u64) {
        self.atraso_padrao_ms = ms;
    }

    pub fn particionar(&mut self, no: usize) {
        self.particionados.insert(no);
    }

    pub fn curar(&mut self, no: usize) {
        self.particionados.remove(&no);
    }

    pub fn esta_particionado(&self, no: usize) -> bool {
        self.particionados.contains(&no)
    }

    pub fn descartar_proximas(&mut self, quantidade: usize) {
        self.descartar_proximas = quantidade;
    }

    pub fn duplicar_proximas(&mut self, quantidade: usize) {
        self.duplicar_proximas = quantidade;
    }

    pub fn pendentes(&self) -> usize {
        self.fila.len()
    }

    pub fn enviar(&mut self, de: usize, para: usize, payload: Vec<u8>) {
        if self.esta_particionado(de) || self.esta_particionado(para) {
            self.descartadas += 1;
            return;
        }
        if self.descartar_proximas > 0 {
            self.descartar_proximas -= 1;
            self.descartadas += 1;
            return;
        }
        let entrega_em_ms = self.agora_ms() + self.atraso_padrao_ms;
        self.seq += 1;
        self.fila.push(Envelope {
            seq: self.seq,
            de,
            para,
            payload: payload.clone(),
            entrega_em_ms,
        });
        if self.duplicar_proximas > 0 {
            self.duplicar_proximas -= 1;
            self.seq += 1;
            self.fila.push(Envelope {
                seq: self.seq,
                de,
                para,
                payload,
                entrega_em_ms,
            });
        }
    }

    pub fn entregar_proximas(&mut self) -> Vec<Envelope> {
        let agora = self.agora_ms();
        let mut prontos: Vec<Envelope> = self
            .fila
            .iter()
            .filter(|e| e.entrega_em_ms <= agora)
            .cloned()
            .collect();
        self.fila.retain(|e| e.entrega_em_ms > agora);
        prontos.sort_by_key(|e| (e.entrega_em_ms, e.seq));
        self.entregues += prontos.len();
        prontos
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn atraso_so_entrega_depois_do_tempo() {
        let mut rede = RedeSimulada::nova();
        rede.definir_atraso(10);
        rede.enviar(0, 1, b"ping".to_vec());
        assert!(rede.entregar_proximas().is_empty());
        assert_eq!(rede.pendentes(), 1);
        rede.avancar(9);
        assert!(rede.entregar_proximas().is_empty());
        rede.avancar(1);
        let entregues = rede.entregar_proximas();
        assert_eq!(entregues.len(), 1);
        assert_eq!(entregues[0].payload, b"ping");
    }

    #[test]
    fn particao_descarta_nos_dois_sentidos() {
        let mut rede = RedeSimulada::nova();
        rede.particionar(1);
        rede.enviar(0, 1, b"a".to_vec());
        rede.enviar(1, 0, b"b".to_vec());
        rede.enviar(0, 2, b"c".to_vec());
        let entregues = rede.entregar_proximas();
        assert_eq!(entregues.len(), 1);
        assert_eq!(entregues[0].para, 2);
        assert_eq!(rede.descartadas, 2);
        assert!(rede.esta_particionado(1));
        rede.curar(1);
        rede.enviar(0, 1, b"d".to_vec());
        assert_eq!(rede.entregar_proximas().len(), 1);
    }

    #[test]
    fn descarte_e_duplicacao_sao_deterministicos() {
        let executar = || {
            let mut rede = RedeSimulada::nova();
            rede.descartar_proximas(1);
            rede.duplicar_proximas(1);
            rede.enviar(CLIENTE, 0, b"um".to_vec());
            rede.enviar(CLIENTE, 1, b"dois".to_vec());
            rede.entregar_proximas()
        };
        let primeira = executar();
        let segunda = executar();
        assert_eq!(primeira, segunda);
        assert_eq!(primeira.len(), 2);
        assert_eq!(primeira[0].para, 1);
        assert_eq!(primeira[1].para, 1);
        assert_eq!(primeira[0].payload, b"dois");
        assert_ne!(primeira[0].seq, primeira[1].seq);
    }

    #[test]
    fn ordenacao_por_tempo_e_seq() {
        let mut rede = RedeSimulada::nova();
        rede.enviar(CLIENTE, 0, b"primeiro".to_vec());
        rede.enviar(CLIENTE, 1, b"segundo".to_vec());
        rede.enviar(CLIENTE, 2, b"terceiro".to_vec());
        let entregues = rede.entregar_proximas();
        let ids: Vec<usize> = entregues.iter().map(|e| e.para).collect();
        assert_eq!(ids, vec![0, 1, 2]);
    }
}
