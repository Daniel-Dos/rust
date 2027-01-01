//! Falhas, timeout, retry idempotente, jitter e circuit breaker.
//!
//! Tudo é determinístico: o tempo é um contador em milissegundos e o
//! "jitter" usa um gerador xorshift com semente fixa.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
struct ConfigRetry {
    max_tentativas: u32,
    base_ms: u64,
    limite_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ResultadoOperacao {
    Ok(String),
    Timeout,
    Rejeitada,
}

/// Backoff exponencial com jitter determinístico entre metade e o teto.
fn backoff_com_jitter(tentativa: u32, config: &ConfigRetry, semente: u64) -> u64 {
    let expoente = tentativa.saturating_sub(1).min(20);
    let teto = config
        .base_ms
        .saturating_mul(1u64 << expoente)
        .min(config.limite_ms)
        .max(1);
    let mut x = semente ^ (u64::from(tentativa).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    if x == 0 {
        x = 0xDEAD_BEEF_CAFE_1234;
    }
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    let r = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
    let minimo = teto / 2;
    minimo + (r % (teto - minimo + 1))
}

/// Executa uma operação com retry limitado e devolve o resultado, o número de
/// tentativas usadas e os atrasos aplicados entre elas.
fn executar_com_retry<F>(
    mut operacao: F,
    config: &ConfigRetry,
    semente: u64,
) -> (ResultadoOperacao, u32, Vec<u64>)
where
    F: FnMut(u32) -> ResultadoOperacao,
{
    let mut atrasos = Vec::new();
    for tentativa in 1..=config.max_tentativas {
        let resultado = operacao(tentativa);
        if matches!(resultado, ResultadoOperacao::Ok(_)) {
            return (resultado, tentativa, atrasos);
        }
        if tentativa < config.max_tentativas {
            let atraso = backoff_com_jitter(tentativa, config, semente);
            atrasos.push(atraso);
        }
    }
    (ResultadoOperacao::Timeout, config.max_tentativas, atrasos)
}

/// Serviço que deduplica operações pelo identificador de idempotência.
#[derive(Default)]
struct ServicoIdempotente {
    chamadas: usize,
    aplicacoes: HashMap<String, usize>,
    respostas: HashMap<String, String>,
}

impl ServicoIdempotente {
    fn processar(&mut self, idem: &str, pedido: &str) -> String {
        self.chamadas += 1;
        if let Some(resposta) = self.respostas.get(idem) {
            return format!("{resposta} (cache)");
        }
        *self.aplicacoes.entry(idem.to_owned()).or_insert(0) += 1;
        let resposta = format!("ok:{pedido}");
        self.respostas.insert(idem.to_owned(), resposta.clone());
        resposta
    }

    fn aplicacoes(&self, idem: &str) -> usize {
        self.aplicacoes.get(idem).copied().unwrap_or(0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum EstadoDisjuntor {
    Fechado,
    Aberto { reabre_em_ms: u64 },
    MeioAberto,
}

struct Disjuntor {
    limite_falhas: u32,
    espera_ms: u64,
    falhas_consecutivas: u32,
    estado: EstadoDisjuntor,
}

impl Disjuntor {
    fn novo(limite_falhas: u32, espera_ms: u64) -> Self {
        Self {
            limite_falhas,
            espera_ms,
            falhas_consecutivas: 0,
            estado: EstadoDisjuntor::Fechado,
        }
    }

    fn permitir(&mut self, agora_ms: u64) -> bool {
        match self.estado {
            EstadoDisjuntor::Fechado => true,
            EstadoDisjuntor::Aberto { reabre_em_ms } if agora_ms >= reabre_em_ms => {
                self.estado = EstadoDisjuntor::MeioAberto;
                true
            }
            EstadoDisjuntor::Aberto { .. } | EstadoDisjuntor::MeioAberto => false,
        }
    }

    fn registrar_sucesso(&mut self) {
        self.falhas_consecutivas = 0;
        self.estado = EstadoDisjuntor::Fechado;
    }

    fn registrar_falha(&mut self, agora_ms: u64) {
        self.falhas_consecutivas += 1;
        if self.falhas_consecutivas >= self.limite_falhas
            || self.estado == EstadoDisjuntor::MeioAberto
        {
            self.estado = EstadoDisjuntor::Aberto {
                reabre_em_ms: agora_ms + self.espera_ms,
            };
        }
    }

    fn estado(&self) -> &EstadoDisjuntor {
        &self.estado
    }
}

fn main() {
    let config = ConfigRetry {
        max_tentativas: 4,
        base_ms: 100,
        limite_ms: 800,
    };

    let (resultado, tentativas, atrasos) = executar_com_retry(
        |tentativa| {
            if tentativa < 3 {
                ResultadoOperacao::Timeout
            } else {
                ResultadoOperacao::Ok(format!("sku-{tentativa}"))
            }
        },
        &config,
        42,
    );
    println!("retry: resultado={resultado:?} tentativas={tentativas} atrasos_ms={atrasos:?}");

    let (resultado, tentativas, atrasos) = executar_com_retry(
        |_| ResultadoOperacao::Rejeitada,
        &config,
        42,
    );
    println!("retry esgotado: resultado={resultado:?} tentativas={tentativas} atrasos_ms={atrasos:?}");

    let mut servico = ServicoIdempotente::default();
    let primeira = servico.processar("req-77", "inserir sku-1 abc");
    let segunda = servico.processar("req-77", "inserir sku-1 abc");
    println!(
        "idempotente: primeira={primeira} segunda={segunda} chamadas={} aplicacoes={}",
        servico.chamadas,
        servico.aplicacoes("req-77")
    );

    let mut disjuntor = Disjuntor::novo(2, 500);
    let mut permitidas = Vec::new();
    for chamada in 0..5 {
        if disjuntor.permitir(0) {
            permitidas.push(chamada);
            disjuntor.registrar_falha(0);
        }
    }
    println!(
        "disjuntor apos falhas: permitidas={permitidas:?} estado={:?}",
        disjuntor.estado()
    );
    let bloqueada_durante_aberto = !disjuntor.permitir(100);
    let probe = disjuntor.permitir(500);
    println!(
        "durante aberto bloqueada={bloqueada_durante_aberto}; apos espera probe={probe} estado={:?}",
        disjuntor.estado()
    );
    disjuntor.registrar_sucesso();
    println!("apos sucesso: estado={:?}", disjuntor.estado());
}
