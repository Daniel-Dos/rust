//! Máquina de estados de operação: liveness, readiness, degradação, carga e
//! encerramento gracioso.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Estado {
    Iniciando,
    Pronto,
    Drenando,
    Encerrado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Modo {
    Normal,
    Degradado,
    SomenteLeitura,
    Indisponivel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operacao {
    Leitura,
    Escrita,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Motivo {
    AindaNaoPronto,
    Indisponivel,
    SomenteLeitura,
    Sobrecarga,
    Drenando,
    Encerrado,
}

#[derive(Debug, Clone)]
struct Dependencia {
    nome: &'static str,
    obrigatoria: bool,
    saudavel: bool,
}

struct Servico {
    estado: Estado,
    dependencias: Vec<Dependencia>,
    em_voo: usize,
    capacidade: usize,
    modo: Modo,
}

impl Servico {
    fn novo(capacidade: usize) -> Self {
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

    fn recalcular_modo(&mut self) {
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

    fn iniciar(&mut self) -> bool {
        self.recalcular_modo();
        if self.modo == Modo::Indisponivel {
            false
        } else {
            self.estado = Estado::Pronto;
            true
        }
    }

    fn liveness(&self) -> bool {
        !matches!(self.estado, Estado::Encerrado)
    }

    fn readiness(&self) -> bool {
        if self.estado != Estado::Pronto {
            return false;
        }
        self.dependencias
            .iter()
            .filter(|d| d.obrigatoria)
            .all(|d| d.saudavel)
    }

    fn dependencia(&mut self, nome: &str, saudavel: bool) {
        for dep in &mut self.dependencias {
            if dep.nome == nome {
                dep.saudavel = saudavel;
            }
        }
        self.recalcular_modo();
    }

    fn degradar_para_somente_leitura(&mut self) {
        self.modo = Modo::SomenteLeitura;
    }

    fn normalizar(&mut self) {
        self.recalcular_modo();
    }

    fn definir_carga(&mut self, em_voo: usize) {
        self.em_voo = em_voo;
    }

    fn aceitar(&self, operacao: Operacao) -> Result<(), Motivo> {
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

    fn iniciar_drenagem(&mut self) {
        self.estado = Estado::Drenando;
    }

    fn finalizar(&mut self) -> bool {
        if self.estado == Estado::Drenando && self.em_voo == 0 {
            self.estado = Estado::Encerrado;
            true
        } else {
            false
        }
    }
}

fn main() {
    let mut servico = Servico::novo(10);
    println!(
        "inicial: estado={:?} liveness={} readiness={} modo={:?}",
        servico.estado,
        servico.liveness(),
        servico.readiness(),
        servico.modo
    );
    println!(
        "iniciar={} estado={:?} readiness={}",
        servico.iniciar(),
        servico.estado,
        servico.readiness()
    );

    servico.dependencia("cache", false);
    println!(
        "cache fora: modo={:?} readiness={} leitura={:?} escrita={:?}",
        servico.modo,
        servico.readiness(),
        servico.aceitar(Operacao::Leitura),
        servico.aceitar(Operacao::Escrita)
    );

    servico.dependencia("storage", false);
    println!(
        "storage fora: modo={:?} readiness={} leitura={:?} escrita={:?}",
        servico.modo,
        servico.readiness(),
        servico.aceitar(Operacao::Leitura),
        servico.aceitar(Operacao::Escrita)
    );

    servico.dependencia("storage", true);
    servico.dependencia("cache", true);
    println!(
        "recuperado: modo={:?} readiness={} escrita={:?}",
        servico.modo,
        servico.readiness(),
        servico.aceitar(Operacao::Escrita)
    );

    servico.degradar_para_somente_leitura();
    println!(
        "somente leitura: modo={:?} leitura={:?} escrita={:?}",
        servico.modo,
        servico.aceitar(Operacao::Leitura),
        servico.aceitar(Operacao::Escrita)
    );
    servico.normalizar();

    servico.definir_carga(10);
    println!(
        "carga cheia: leitura={:?} escrita={:?}",
        servico.aceitar(Operacao::Leitura),
        servico.aceitar(Operacao::Escrita)
    );
    servico.definir_carga(4);
    servico.iniciar_drenagem();
    println!(
        "drenando: estado={:?} liveness={} readiness={} pedido={:?}",
        servico.estado,
        servico.liveness(),
        servico.readiness(),
        servico.aceitar(Operacao::Leitura)
    );
    println!("finalizar com trabalho em voo={}", servico.finalizar());
    servico.definir_carga(0);
    println!(
        "finalizar apos drenar={} estado={:?} liveness={} readiness={} pedido={:?}",
        servico.finalizar(),
        servico.estado,
        servico.liveness(),
        servico.readiness(),
        servico.aceitar(Operacao::Leitura)
    );
}
