//! Máquina de estados de saúde, prontidão, degradação e carga.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    Iniciando,
    Pronto,
    Drenando,
    Encerrado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    Normal,
    Degradado,
    SomenteLeitura,
    Indisponivel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operacao {
    Leitura,
    Escrita,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    AindaNaoPronto,
    Indisponivel,
    SomenteLeitura,
    Sobrecarga,
    Drenando,
    Encerrado,
}

#[derive(Debug, Clone)]
pub struct Dependencia {
    pub nome: &'static str,
    pub obrigatoria: bool,
    pub saudavel: bool,
}

pub struct Servico {
    pub estado: Estado,
    pub dependencias: Vec<Dependencia>,
    pub em_voo: usize,
    pub capacidade: usize,
    pub modo: Modo,
}

impl Servico {
    #[must_use]
    pub fn novo(capacidade: usize) -> Self {
        Self {
            estado: Estado::Iniciando,
            dependencias: vec![
                Dependencia {
                    nome: "storage",
                    obrigatoria: true,
                    saudavel: true,
                },
                Dependencia {
                    nome: "cache",
                    obrigatoria: false,
                    saudavel: true,
                },
            ],
            em_voo: 0,
            capacidade: capacidade.max(1),
            modo: Modo::Normal,
        }
    }

    pub fn recalcular_modo(&mut self) {
        let storage_ok = self
            .dependencias
            .iter()
            .filter(|d| d.obrigatoria)
            .all(|d| d.saudavel);
        let cache_ok = self
            .dependencias
            .iter()
            .filter(|d| !d.obrigatoria)
            .all(|d| d.saudavel);
        self.modo = if !storage_ok {
            Modo::Indisponivel
        } else if !cache_ok {
            Modo::Degradado
        } else {
            Modo::Normal
        };
    }

    pub fn iniciar(&mut self) -> bool {
        self.recalcular_modo();
        if self.modo == Modo::Indisponivel {
            false
        } else {
            self.estado = Estado::Pronto;
            true
        }
    }

    #[must_use]
    pub fn liveness(&self) -> bool {
        !matches!(self.estado, Estado::Encerrado)
    }

    #[must_use]
    pub fn readiness(&self) -> bool {
        if self.estado != Estado::Pronto {
            return false;
        }
        self.dependencias
            .iter()
            .filter(|d| d.obrigatoria)
            .all(|d| d.saudavel)
    }

    pub fn dependencia(&mut self, nome: &str, saudavel: bool) {
        for dep in &mut self.dependencias {
            if dep.nome == nome {
                dep.saudavel = saudavel;
            }
        }
        self.recalcular_modo();
    }

    pub fn degradar_para_somente_leitura(&mut self) {
        self.modo = Modo::SomenteLeitura;
    }

    pub fn normalizar(&mut self) {
        self.recalcular_modo();
    }

    pub fn definir_carga(&mut self, em_voo: usize) {
        self.em_voo = em_voo;
    }

    /// # Errors
    /// Devolve o motivo de recusa conforme estado, carga e modo.
    pub fn aceitar(&self, operacao: Operacao) -> Result<(), Motivo> {
        if self.estado == Estado::Encerrado {
            return Err(Motivo::Encerrado);
        }
        if self.estado == Estado::Drenando {
            return Err(Motivo::Drenando);
        }
        if self.estado != Estado::Pronto {
            return Err(Motivo::AindaNaoPronto);
        }
        if self.em_voo >= self.capacidade {
            return Err(Motivo::Sobrecarga);
        }
        match (self.modo, operacao) {
            (Modo::Indisponivel, _) => Err(Motivo::Indisponivel),
            (Modo::SomenteLeitura, Operacao::Escrita) => Err(Motivo::SomenteLeitura),
            _ => Ok(()),
        }
    }

    pub fn iniciar_drenagem(&mut self) {
        self.estado = Estado::Drenando;
    }

    pub fn finalizar(&mut self) -> bool {
        if self.estado == Estado::Drenando && self.em_voo == 0 {
            self.estado = Estado::Encerrado;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ciclo_de_vida() {
        let mut servico = Servico::novo(10);
        assert!(!servico.readiness());
        assert!(servico.liveness());
        assert!(servico.iniciar());
        assert!(servico.readiness());
        servico.iniciar_drenagem();
        assert_eq!(servico.aceitar(Operacao::Leitura), Err(Motivo::Drenando));
        servico.definir_carga(1);
        assert!(!servico.finalizar());
        servico.definir_carga(0);
        assert!(servico.finalizar());
        assert!(!servico.liveness());
        assert_eq!(servico.aceitar(Operacao::Leitura), Err(Motivo::Encerrado));
    }

    #[test]
    fn dependencia_opcional_degrada_sem_derrubar_readiness() {
        let mut servico = Servico::novo(10);
        servico.iniciar();
        servico.dependencia("cache", false);
        assert_eq!(servico.modo, Modo::Degradado);
        assert!(servico.readiness());
        servico.dependencia("storage", false);
        assert_eq!(servico.modo, Modo::Indisponivel);
        assert!(!servico.readiness());
        assert_eq!(
            servico.aceitar(Operacao::Leitura),
            Err(Motivo::Indisponivel)
        );
        servico.dependencia("storage", true);
        servico.dependencia("cache", true);
        assert_eq!(servico.modo, Modo::Normal);
    }

    #[test]
    fn somente_leitura_rejeita_escrita() {
        let mut servico = Servico::novo(10);
        servico.iniciar();
        servico.degradar_para_somente_leitura();
        assert_eq!(servico.aceitar(Operacao::Leitura), Ok(()));
        assert_eq!(
            servico.aceitar(Operacao::Escrita),
            Err(Motivo::SomenteLeitura)
        );
        servico.normalizar();
        assert_eq!(servico.aceitar(Operacao::Escrita), Ok(()));
    }

    #[test]
    fn carga_cheia_gera_sobrecarga() {
        let mut servico = Servico::novo(2);
        servico.iniciar();
        servico.definir_carga(1);
        assert_eq!(servico.aceitar(Operacao::Leitura), Ok(()));
        servico.definir_carga(2);
        assert_eq!(servico.aceitar(Operacao::Leitura), Err(Motivo::Sobrecarga));
    }
}
