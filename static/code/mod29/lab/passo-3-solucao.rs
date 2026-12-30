use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::Semaphore;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Estado {
    Fechado,
    Aberto,
    MeioAberto,
}

struct Controle {
    estado: Estado,
    aberto_ate: Instant,
}

struct CircuitBreaker {
    controle: Mutex<Controle>,
    falhas: AtomicUsize,
    limite_falhas: usize,
    espera: Duration,
}

#[derive(Debug)]
enum Falha<E> {
    CircuitoAberto,
    Operacao(E),
}

impl CircuitBreaker {
    fn novo(limite_falhas: usize, espera: Duration) -> Self {
        Self {
            controle: Mutex::new(Controle {
                estado: Estado::Fechado,
                aberto_ate: Instant::now(),
            }),
            falhas: AtomicUsize::new(0),
            limite_falhas,
            espera,
        }
    }

    fn estado(&self) -> Estado {
        self.controle.lock().expect("controle").estado
    }

    fn permitir(&self) -> Option<bool> {
        let mut controle = self.controle.lock().expect("controle");
        match controle.estado {
            Estado::Fechado => Some(false),
            Estado::Aberto => {
                if Instant::now() >= controle.aberto_ate {
                    controle.estado = Estado::MeioAberto;
                    Some(true)
                } else {
                    None
                }
            }
            Estado::MeioAberto => None,
        }
    }

    fn abrir(&self) {
        let mut controle = self.controle.lock().expect("controle");
        controle.estado = Estado::Aberto;
        controle.aberto_ate = Instant::now() + self.espera;
    }

    async fn executar<F, Fut, T, E>(&self, operacao: F) -> Result<T, Falha<E>>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        let meio_aberto = match self.permitir() {
            Some(flag) => flag,
            None => return Err(Falha::CircuitoAberto),
        };
        match operacao().await {
            Ok(valor) => {
                self.falhas.store(0, Ordering::SeqCst);
                self.controle.lock().expect("controle").estado = Estado::Fechado;
                Ok(valor)
            }
            Err(erro) => {
                if meio_aberto {
                    self.abrir();
                } else {
                    let total = self.falhas.fetch_add(1, Ordering::SeqCst) + 1;
                    if total >= self.limite_falhas {
                        self.falhas.store(0, Ordering::SeqCst);
                        self.abrir();
                    }
                }
                Err(Falha::Operacao(erro))
            }
        }
    }
}

struct CacheInstavel {
    falhas_restantes: AtomicUsize,
}

impl CacheInstavel {
    fn new(falhas: usize) -> Self {
        Self {
            falhas_restantes: AtomicUsize::new(falhas),
        }
    }

    async fn get(&self) -> Result<i64, &'static str> {
        if self.falhas_restantes.load(Ordering::SeqCst) > 0 {
            self.falhas_restantes.fetch_sub(1, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(5)).await;
            return Err("timeout");
        }
        Ok(12990)
    }
}

struct Banco {
    consultas: usize,
}

impl Banco {
    fn preco(&mut self, _sku: &str) -> i64 {
        self.consultas += 1;
        12990
    }
}

#[tokio::main]
async fn main() {
    println!("passo 3: resiliencia");
    let breaker = CircuitBreaker::novo(2, Duration::from_millis(40));
    let cache = CacheInstavel::new(2);
    let mut banco = Banco { consultas: 0 };

    for chamada in 1..=2 {
        let resultado = breaker
            .executar(|| async {
                tokio::time::timeout(Duration::from_millis(20), cache.get())
                    .await
                    .map_err(|_| "timeout")
                    .and_then(|r| r)
            })
            .await;
        match resultado {
            Err(Falha::Operacao(motivo)) => {
                let preco = banco.preco("SKU-010");
                println!(
                    "chamada {chamada}: erro no cache ({motivo}) -> fallback banco preco={preco} db={}",
                    banco.consultas
                );
            }
            _ => unreachable!(),
        }
    }

    let terceira = breaker
        .executar(|| async { cache.get().await })
        .await;
    match terceira {
        Err(Falha::CircuitoAberto) => {
            let preco = banco.preco("SKU-010");
            println!(
                "chamada 3: circuito aberto -> fallback banco preco={preco} db={}",
                banco.consultas
            );
        }
        _ => unreachable!(),
    }

    tokio::time::sleep(Duration::from_millis(50)).await;
    let quarta = breaker
        .executar(|| async { cache.get().await })
        .await;
    println!("chamada 4: meio aberto, cache ok preco={:?}", quarta.ok());
    println!("circuito final: {:?}", breaker.estado());

    let semaforo = Arc::new(Semaphore::new(2));
    let _v1 = semaforo.clone().acquire_owned().await.expect("vaga 1");
    let _v2 = semaforo.clone().acquire_owned().await.expect("vaga 2");
    let terceira_vaga = semaforo.clone().try_acquire_owned();
    println!(
        "bulkhead: 2 chamadas simultaneas permitidas, terceira={}",
        terceira_vaga.is_ok()
    );
}
