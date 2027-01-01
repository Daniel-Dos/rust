//! Verificador didático de invariantes de consenso.
//!
//! Um teste de segurança distribuído registra eventos (líderes eleitos, logs
//! dos líderes, commits e snapshots) e verifica propriedades que nunca podem
//! ser violadas. O cenário abaixo mostra um histórico válido e três violações
//! que um teste de verdade deve detectar.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entrada {
    indice: u64,
    termo: u64,
    chave: String,
    valor: String,
}

#[derive(Debug, Default)]
struct ValidadorRaft {
    lideres: BTreeMap<u64, usize>,
    comprometidas: BTreeMap<u64, Entrada>,
    aplicado: BTreeMap<usize, u64>,
}

impl ValidadorRaft {
    fn registrar_lider(&mut self, termo: u64, no: usize) -> Result<(), String> {
        if let Some(anterior) = self.lideres.get(&termo) {
            if *anterior != no {
                return Err(format!(
                    "dois lideres no termo {termo}: no {anterior} e no {no}"
                ));
            }
        }
        self.lideres.insert(termo, no);
        Ok(())
    }

    fn registrar_log_lider(
        &self,
        termo: u64,
        entradas: &[Entrada],
    ) -> Result<(), String> {
        if !self.lideres.contains_key(&termo) {
            return Err(format!("nao existe lider registrado para o termo {termo}"));
        }
        for comprometida in self.comprometidas.values() {
            let presente = entradas.iter().any(|entrada| {
                entrada.indice == comprometida.indice
                    && entrada.termo == comprometida.termo
                    && entrada.chave == comprometida.chave
                    && entrada.valor == comprometida.valor
            });
            if !presente {
                return Err(format!(
                    "lider do termo {termo} nao contem a entrada comprometida de indice {}",
                    comprometida.indice
                ));
            }
        }
        Ok(())
    }

    fn registrar_commit(&mut self, entrada: Entrada) -> Result<(), String> {
        if let Some(anterior) = self.comprometidas.get(&entrada.indice) {
            if *anterior != entrada {
                return Err(format!(
                    "entrada comprometida no indice {} foi sobrescrita",
                    entrada.indice
                ));
            }
        }
        self.comprometidas.insert(entrada.indice, entrada);
        Ok(())
    }

    fn registrar_aplicado(&mut self, no: usize, indice: u64) -> Result<(), String> {
        let maior_commit = self.comprometidas.keys().next_back().copied().unwrap_or(0);
        if indice > maior_commit {
            return Err(format!(
                "no {no} tentou aplicar indice {indice} acima do commit {maior_commit}"
            ));
        }
        self.aplicado.insert(no, indice);
        Ok(())
    }

    fn criar_snapshot(&self, no: usize, indice: u64) -> Result<(), String> {
        let aplicado = self.aplicado.get(&no).copied().unwrap_or(0);
        if indice > aplicado {
            return Err(format!(
                "snapshot indice {indice} maior que o aplicado {aplicado} no no {no}"
            ));
        }
        Ok(())
    }
}

fn entrada(indice: u64, termo: u64, chave: &str, valor: &str) -> Entrada {
    Entrada {
        indice,
        termo,
        chave: chave.to_owned(),
        valor: valor.to_owned(),
    }
}

fn main() {
    let e1 = entrada(1, 1, "a", "1");
    let e2 = entrada(2, 2, "b", "2");
    let e3 = entrada(3, 3, "c", "3");

    let mut valido = ValidadorRaft::default();
    valido.registrar_lider(1, 1).unwrap();
    valido.registrar_lider(2, 2).unwrap();
    valido.registrar_lider(3, 0).unwrap();
    valido.registrar_commit(e1.clone()).unwrap();
    valido.registrar_log_lider(1, &[e1.clone()]).unwrap();
    valido.registrar_log_lider(2, &[e1.clone(), e2.clone()]).unwrap();
    valido.registrar_commit(e2.clone()).unwrap();
    valido.registrar_aplicado(2, 2).unwrap();
    valido.registrar_log_lider(3, &[e1.clone(), e2.clone()]).unwrap();
    valido.registrar_commit(e3.clone()).unwrap();
    valido.registrar_aplicado(0, 3).unwrap();

    println!(
        "cenario valido: lideres={:?} commits={} snapshots_ok={:?}",
        valido.lideres.keys().copied().collect::<Vec<_>>(),
        valido.comprometidas.len(),
        (
            valido.criar_snapshot(2, 2).is_ok(),
            valido.criar_snapshot(0, 3).is_ok()
        )
    );

    let mut lider_duplicado = ValidadorRaft::default();
    lider_duplicado.registrar_lider(2, 2).unwrap();
    println!(
        "lider duplicado detectado: {:?}",
        lider_duplicado.registrar_lider(2, 0)
    );

    let mut log_sem_commit = ValidadorRaft::default();
    log_sem_commit.registrar_commit(e1.clone()).unwrap();
    log_sem_commit.registrar_commit(e2.clone()).unwrap();
    log_sem_commit.registrar_lider(4, 1).unwrap();
    println!(
        "log sem entrada comprometida detectado: {:?}",
        log_sem_commit.registrar_log_lider(4, &[e1.clone()])
    );

    let mut snapshot_adiantado = ValidadorRaft::default();
    snapshot_adiantado.registrar_commit(e1.clone()).unwrap();
    snapshot_adiantado.registrar_commit(e2.clone()).unwrap();
    snapshot_adiantado.registrar_aplicado(1, 1).unwrap();
    println!(
        "snapshot acima do aplicado detectado: {:?}",
        snapshot_adiantado.criar_snapshot(1, 2)
    );
}
