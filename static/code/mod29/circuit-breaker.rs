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

    // Devolve Some(meio_aberto) quando a chamada pode seguir, ou None quando
    // o circuito esta aberto e ainda nao venceu o tempo de espera.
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

#[tokio::main]
async fn main() {
    let breaker = CircuitBreaker::novo(2, Duration::from_millis(40));

    for chamada in 1..=2 {
        let resultado = breaker
            .executar(|| async { Err::<&str, &str>("timeout") })
            .await;
        match resultado {
            Err(Falha::Operacao(motivo)) => {
                println!("chamada {chamada}: falhou ({motivo}) -> fallback banco");
            }
            _ => unreachable!(),
        }
    }
    println!("circuito apos 2 falhas: {:?}", breaker.estado());

    let terceira = breaker
        .executar(|| async { Ok::<&str, &str>("cache ok") })
        .await;
    match terceira {
        Err(Falha::CircuitoAberto) => {
            println!("chamada 3: circuito aberto -> fallback banco");
        }
        _ => unreachable!(),
    }

    tokio::time::sleep(Duration::from_millis(50)).await;
    let quarta = breaker
        .executar(|| async { Ok::<&str, &str>("cache ok") })
        .await;
    println!("chamada 4 (meio aberto): {:?}", quarta.ok());
    println!("circuito apos sucesso: {:?}", breaker.estado());

    // Bulkhead: limita chamadas simultaneas a dependencia.
    let semaforo = Arc::new(Semaphore::new(2));
    let _vaga1 = semaforo.clone().acquire_owned().await.expect("vaga 1");
    let _vaga2 = semaforo.clone().acquire_owned().await.expect("vaga 2");
    let terceira_vaga = semaforo.clone().try_acquire_owned();
    println!(
        "bulkhead: 2 vagas ocupadas, terceira permitida={}",
        terceira_vaga.is_ok()
    );
}
