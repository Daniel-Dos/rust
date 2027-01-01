//! Rede simulada determinística com partição, atraso, descarte e duplicação.

use crate::relogio::RelogioManual;
use std::collections::BTreeSet;

pub const NOS: usize = 3;
pub const CLIENTE: usize = NOS;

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
    #[must_use]
    pub fn nova() -> Self {
        Self::default()
    }

    #[must_use]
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

    #[must_use]
    pub fn esta_particionado(&self, no: usize) -> bool {
        self.particionados.contains(&no)
    }

    pub fn descartar_proximas(&mut self, quantidade: usize) {
        self.descartar_proximas = quantidade;
    }

    pub fn duplicar_proximas(&mut self, quantidade: usize) {
        self.duplicar_proximas = quantidade;
    }

    #[must_use]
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

/// Configuração declarativa de falhas para aplicar a uma `RedeSimulada`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InjetorFalhas {
    pub particionar: Vec<usize>,
    pub descartar: usize,
    pub duplicar: usize,
    pub atraso_ms: u64,
}

impl InjetorFalhas {
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn particionar_no(mut self, no: usize) -> Self {
        self.particionar.push(no);
        self
    }

    #[must_use]
    pub fn descartar(mut self, quantidade: usize) -> Self {
        self.descartar = quantidade;
        self
    }

    #[must_use]
    pub fn duplicar(mut self, quantidade: usize) -> Self {
        self.duplicar = quantidade;
        self
    }

    #[must_use]
    pub fn atraso(mut self, ms: u64) -> Self {
        self.atraso_ms = ms;
        self
    }

    pub fn aplicar(&self, rede: &mut RedeSimulada) {
        for &no in &self.particionar {
            rede.particionar(no);
        }
        rede.definir_atraso(self.atraso_ms);
        if self.descartar > 0 {
            rede.descartar_proximas(self.descartar);
        }
        if self.duplicar > 0 {
            rede.duplicar_proximas(self.duplicar);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn entrega_deterministica_com_atraso() {
        let mut rede = RedeSimulada::nova();
        rede.definir_atraso(10);
        rede.enviar(0, 1, b"a".to_vec());
        assert_eq!(rede.entregues, 0);
        rede.avancar(10);
        let entregues = rede.entregar_proximas();
        assert_eq!(entregues.len(), 1);
        assert_eq!(entregues[0].payload, b"a");
        assert_eq!(rede.entregues, 1);
    }

    #[test]
    fn particao_remove_os_dois_lados() {
        let mut rede = RedeSimulada::nova();
        rede.particionar(1);
        rede.enviar(0, 1, b"a".to_vec());
        rede.enviar(1, 0, b"b".to_vec());
        rede.enviar(0, 2, b"c".to_vec());
        assert_eq!(rede.entregar_proximas().len(), 1);
        assert_eq!(rede.descartadas, 2);
    }

    #[test]
    fn injetor_duplica_e_descarta() {
        let mut rede = RedeSimulada::nova();
        InjetorFalhas::novo()
            .descartar(1)
            .duplicar(1)
            .aplicar(&mut rede);
        rede.enviar(0, 1, b"a".to_vec());
        rede.enviar(0, 1, b"b".to_vec());
        let entregues = rede.entregar_proximas();
        assert_eq!(entregues.len(), 2);
        assert!(entregues.iter().all(|e| e.payload == b"b"));
        assert_eq!(rede.descartadas, 1);
    }
}
