//! Versão e índice no mesmo `AtomicU64`: a versão muda a cada CAS e evita o
//! problema ABA no índice do slot.

use std::sync::atomic::{AtomicU64, Ordering};

fn empacotar(versao: u32, indice: u32) -> u64 {
    (u64::from(versao) << 32) | u64::from(indice)
}

fn desempacotar(valor: u64) -> (u32, u32) {
    ((valor >> 32) as u32, valor as u32)
}

/// Troca o índice e avança a versão. Devolve `(versao_nova, indice_anterior)`.
fn trocar_indice(slot: &AtomicU64, novo_indice: u32) -> Result<(u32, u32), &'static str> {
    loop {
        let atual = slot.load(Ordering::Acquire);
        let (versao, indice_anterior) = desempacotar(atual);
        if versao == u32::MAX {
            return Err("versao esgotada");
        }
        let desejado = empacotar(versao + 1, novo_indice);
        match slot.compare_exchange_weak(
            atual,
            desejado,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => return Ok((versao + 1, indice_anterior)),
            Err(_) => continue,
        }
    }
}

fn main() {
    let slot = AtomicU64::new(empacotar(0, 0));

    for (passo, indice) in [7_u32, 3, 9].into_iter().enumerate() {
        let (versao, anterior) = trocar_indice(&slot, indice).expect("versao disponivel");
        println!("troca {}: versao={versao} indice_anterior={anterior}", passo + 1);
    }

    let (versao, indice) = desempacotar(slot.load(Ordering::Acquire));
    println!("final: versao={versao} indice={indice}");
}
