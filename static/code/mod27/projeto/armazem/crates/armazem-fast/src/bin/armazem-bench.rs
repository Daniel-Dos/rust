//! Benchmark reprodutível do `armazem`: compara o caminho de referência do
//! `armazem-wal` com o caminho rápido do `armazem-fast`.
//!
//! Rode em release para números representativos:
//! `cargo run --release -p armazem-fast --bin armazem-bench`

use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::{Duration, Instant};

use armazem_fast::{IndiceCompacto, crc32c, ler_segmento_ref, para_registro};
use armazem_wal::{Lsn, Registro, codificar, crc32c as crc32c_wal, ler_tudo};

fn mediana_ms<F: FnMut() -> usize>(mut funcao: F, amostras: usize) -> f64 {
    // Aquecimento: elimina o custo inicial de páginas e caches frias.
    black_box(funcao());
    let mut tempos = Vec::with_capacity(amostras);
    for _ in 0..amostras {
        let inicio = Instant::now();
        let resultado = funcao();
        let duracao: Duration = inicio.elapsed();
        black_box(resultado);
        tempos.push(duracao);
    }
    tempos.sort();
    tempos[tempos.len() / 2].as_secs_f64() * 1000.0
}

fn gerar_log(quantidade: usize) -> (Vec<u8>, Vec<Registro>) {
    let valor_base: Vec<u8> = (0..64).map(|i| b'a' + (i % 26) as u8).collect();
    let mut bytes = Vec::new();
    let mut registros = Vec::with_capacity(quantidade);
    for i in 0..quantidade {
        let chave = format!("sku-{:08}", i).into_bytes();
        let valor = if i % 7 == 0 {
            format!("v-{i:06}").into_bytes()
        } else {
            valor_base.clone()
        };
        let registro = if i % 11 == 0 {
            Registro::Delete {
                lsn: Lsn::novo((i + 1) as u64),
                chave,
            }
        } else {
            Registro::Put {
                lsn: Lsn::novo((i + 1) as u64),
                chave,
                valor,
            }
        };
        bytes.extend(codificar(&registro));
        registros.push(registro);
    }
    (bytes, registros)
}

fn main() {
    let (log, _registros) = gerar_log(8_000);

    let crc_base = crc32c_wal(&log);
    let crc_rapido = crc32c(&log);
    assert_eq!(crc_base, crc_rapido, "CRC rapido divergiu do baseline");

    let base_lido = ler_tudo(&log).expect("log baseline valido");
    let rapido_lido = ler_segmento_ref(&log).expect("log rapido valido");
    let rapido_dono: Vec<Registro> = rapido_lido
        .registros
        .iter()
        .copied()
        .map(para_registro)
        .collect();
    assert_eq!(
        base_lido, rapido_dono,
        "parsing rapido divergiu do baseline"
    );
    assert!(!rapido_lido.cauda_truncada);

    let crc_base_ms = mediana_ms(|| crc32c_wal(black_box(&log)) as usize, 15);
    let crc_rapido_ms = mediana_ms(|| crc32c(black_box(&log)) as usize, 15);
    let parse_base_ms = mediana_ms(|| ler_tudo(black_box(&log)).expect("valido").len(), 15);
    let parse_rapido_ms = mediana_ms(
        || {
            ler_segmento_ref(black_box(&log))
                .expect("valido")
                .registros
                .len()
        },
        15,
    );

    let mut pares = Vec::new();
    let mut mapa = BTreeMap::new();
    for i in 0..20_000u32 {
        let chave = format!("chave-{:06}", (i * 7919) % 20_000).into_bytes();
        let valor = format!("valor-{i:06}").into_bytes();
        pares.push((chave.clone(), valor.clone()));
        mapa.insert(chave, valor);
    }
    let indice = IndiceCompacto::novo(pares);
    assert_eq!(indice.len(), mapa.len());

    let mut consultas = Vec::with_capacity(20_000);
    for i in 0..20_000u32 {
        consultas.push(format!("chave-{:06}", (i * 104_729) % 20_000).into_bytes());
    }
    let indice_ms = mediana_ms(
        || {
            let mut total = 0usize;
            for consulta in &consultas {
                if let Some(valor) = indice.obter(black_box(consulta)) {
                    total = total.wrapping_add(valor.len());
                }
            }
            total
        },
        15,
    );
    let mapa_ms = mediana_ms(
        || {
            let mut total = 0usize;
            for consulta in &consultas {
                if let Some(valor) = mapa.get(black_box(consulta.as_slice())) {
                    total = total.wrapping_add(valor.len());
                }
            }
            total
        },
        15,
    );

    println!("registros={} bytes={}", base_lido.len(), log.len());
    println!("crc_baseline_ms={crc_base_ms:.3} crc_rapido_ms={crc_rapido_ms:.3}");
    println!("parse_baseline_ms={parse_base_ms:.3} parse_rapido_ms={parse_rapido_ms:.3}");
    println!("indice_btree_ms={mapa_ms:.3} indice_soa_ms={indice_ms:.3}");
    println!(
        "memoria_indice_soa_bytes={} indice_entradas={}",
        indice.memoria_aproximada(),
        indice.len()
    );
    println!(
        "resultado_crc={crc_rapido} registros_conferidos={}",
        base_lido.len()
    );
}
