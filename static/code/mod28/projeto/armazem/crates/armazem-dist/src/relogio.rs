//! Relógios para simulação determinística e ordenação lógica.
//!
//! `RelogioManual` substitui `Instant` nos testes; `Lamport` e `Hlc` são os
//! relógios lógicos usados para ordenar eventos e detectar causalidade.

/// Relógio monotônico controlado manualmente. Nenhum teste precisa de
/// `sleep` ou do relógio real.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct RelogioManual {
    agora_ms: u64,
}

impl RelogioManual {
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn agora_ms(&self) -> u64 {
        self.agora_ms
    }

    pub fn avancar(&mut self, ms: u64) {
        self.agora_ms = self.agora_ms.saturating_add(ms);
    }
}

/// Relógio de Lamport: preserva causa e efeito; eventos concorrentes podem
/// receber contadores iguais e são desempatados pelo id do nó.
#[derive(Debug, Clone)]
pub struct Lamport {
    no: u8,
    contador: u64,
}

impl Lamport {
    #[must_use]
    pub fn novo(no: u8) -> Self {
        Self { no, contador: 0 }
    }

    pub fn evento(&mut self) -> u64 {
        self.contador += 1;
        self.contador
    }

    pub fn enviar(&mut self) -> (u64, u8) {
        (self.evento(), self.no)
    }

    pub fn receber(&mut self, remoto: u64) -> u64 {
        self.contador = self.contador.max(remoto) + 1;
        self.contador
    }
}

/// Hybrid Logical Clock: par `(fisico_ms, logico)` que acompanha o relógio de
/// parede sem retroceder quando recebe uma mensagem de outro nó.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hlc {
    pub fisico_ms: u64,
    pub logico: u32,
}

impl Hlc {
    #[must_use]
    pub fn novo(fisico_ms: u64) -> Self {
        Self {
            fisico_ms,
            logico: 0,
        }
    }

    pub fn local(&mut self, agora_ms: u64) -> Self {
        let anterior = self.fisico_ms;
        self.fisico_ms = self.fisico_ms.max(agora_ms);
        if self.fisico_ms == anterior {
            self.logico = self.logico.saturating_add(1);
        } else {
            self.logico = 0;
        }
        *self
    }

    pub fn receber(&mut self, remoto: Self, agora_ms: u64) -> Self {
        let local_anterior = self.fisico_ms;
        self.fisico_ms = self.fisico_ms.max(remoto.fisico_ms).max(agora_ms);
        if self.fisico_ms == local_anterior && self.fisico_ms == remoto.fisico_ms {
            self.logico = self.logico.max(remoto.logico) + 1;
        } else if self.fisico_ms == local_anterior {
            self.logico += 1;
        } else if self.fisico_ms == remoto.fisico_ms {
            self.logico = remoto.logico + 1;
        } else {
            self.logico = 0;
        }
        *self
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn relogio_manual_avanca_sem_sleep() {
        let mut relogio = RelogioManual::novo();
        assert_eq!(relogio.agora_ms(), 0);
        relogio.avancar(25);
        relogio.avancar(10);
        assert_eq!(relogio.agora_ms(), 35);
    }

    #[test]
    fn lamport_preserva_causalidade_e_desempata_por_no() {
        let mut a = Lamport::novo(0);
        let mut b = Lamport::novo(1);
        let a1 = a.evento();
        let (enviado, de) = a.enviar();
        let recebido = b.receber(enviado);
        assert_eq!(a1, 1);
        assert_eq!(enviado, 2);
        assert_eq!(de, 0);
        assert_eq!(recebido, 3);
        assert!(recebido > enviado);
    }

    #[test]
    fn hlc_nao_retrocede_com_parede_atrasada() {
        let mut a = Hlc::novo(1000);
        let mut b = Hlc::novo(900);
        let ta = a.local(1000);
        let tb_recebe = b.receber(ta, 950);
        let atrasado = b.local(850);
        assert_eq!(tb_recebe.fisico_ms, 1000);
        assert_eq!(atrasado.fisico_ms, 1000);
        assert!(tb_recebe < atrasado);
    }
}
