//! Consistência: verificador de linearizabilidade para um registro e
//! exemplo de convergência eventual.
//!
//! A história é pequena e verificada por busca em profundidade: escolhe uma
//! ordem sequencial das operações compatível com o tempo real e confere se
//! cada leitura viu o último valor escrito antes dela.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operacao {
    Escrever { inicio: u64, fim: u64, valor: u32 },
    Ler { inicio: u64, fim: u64, retorno: Option<u32> },
}

impl Operacao {
    fn inicio(&self) -> u64 {
        match self {
            Self::Escrever { inicio, .. } | Self::Ler { inicio, .. } => *inicio,
        }
    }

    fn fim(&self) -> u64 {
        match self {
            Self::Escrever { fim, .. } | Self::Ler { fim, .. } => *fim,
        }
    }
}

/// Uma ordem respeita o tempo real se toda operação que terminou antes de
/// outra começar vier antes dela. Operações sobrepostas podem ser ordenadas
/// de qualquer jeito.
fn respeita_tempo_real(historia: &[Operacao], ordem: &[usize]) -> bool {
    for (i, &antes) in ordem.iter().enumerate() {
        for &depois in ordem.iter().skip(i + 1) {
            let a = &historia[antes];
            let b = &historia[depois];
            if b.fim() < a.inicio() {
                return false;
            }
        }
    }
    true
}

fn linearizavel(historia: &[Operacao], inicial: Option<u32>) -> bool {
    let n = historia.len();
    fn buscar(
        historia: &[Operacao],
        usadas: &mut Vec<bool>,
        ordem: &mut Vec<usize>,
        estado: Option<u32>,
        inicial: Option<u32>,
    ) -> bool {
        if ordem.len() == historia.len() {
            return respeita_tempo_real(historia, ordem);
        }
        for indice in 0..historia.len() {
            if usadas[indice] {
                continue;
            }
            let proximo_estado = match historia[indice] {
                Operacao::Escrever { valor, .. } => Some(valor),
                Operacao::Ler { retorno, .. } => {
                    if retorno != estado {
                        continue;
                    }
                    estado
                }
            };
            usadas[indice] = true;
            ordem.push(indice);
            if buscar(historia, usadas, ordem, proximo_estado, inicial) {
                return true;
            }
            ordem.pop();
            usadas[indice] = false;
        }
        false
    }
    let mut usadas = vec![false; n];
    let mut ordem = Vec::with_capacity(n);
    buscar(historia, &mut usadas, &mut ordem, inicial, inicial)
}

/// Réplica eventual com escrita por timestamp e merge por "última escrita
/// vence": os nós podem divergir durante a rede instável, mas convergem
/// quando as mensagens chegam e o valor é propagado.
#[derive(Debug, Clone, Default)]
struct Replica {
    valor: Option<(u64, u32)>,
}

impl Replica {
    fn aplicar(&mut self, escrita: (u64, u32)) {
        if self.valor.is_none_or(|atual| escrita.0 > atual.0) {
            self.valor = Some(escrita);
        }
    }

    fn ler(&self) -> Option<u32> {
        self.valor.map(|(_, valor)| valor)
    }
}

fn main() {
    let linear_historia = vec![
        Operacao::Escrever {
            inicio: 0,
            fim: 2,
            valor: 1,
        },
        Operacao::Ler {
            inicio: 3,
            fim: 4,
            retorno: Some(1),
        },
    ];
    println!(
        "historia linearizavel: {}",
        linearizavel(&linear_historia, Some(0))
    );

    let leitura_antiga = vec![
        Operacao::Escrever {
            inicio: 0,
            fim: 2,
            valor: 1,
        },
        Operacao::Escrever {
            inicio: 3,
            fim: 5,
            valor: 2,
        },
        Operacao::Ler {
            inicio: 6,
            fim: 7,
            retorno: Some(1),
        },
    ];
    println!(
        "leitura apos escrita concluida (stale) e linearizavel: {}",
        linearizavel(&leitura_antiga, Some(0))
    );

    let leitura_recente = vec![
        Operacao::Escrever {
            inicio: 0,
            fim: 2,
            valor: 1,
        },
        Operacao::Escrever {
            inicio: 3,
            fim: 5,
            valor: 2,
        },
        Operacao::Ler {
            inicio: 6,
            fim: 7,
            retorno: Some(2),
        },
    ];
    println!(
        "leitura correta e linearizavel: {}",
        linearizavel(&leitura_recente, Some(0))
    );

    // Duas réplicas recebem escritas fora de ordem e convergem no merge.
    let mut r1 = Replica::default();
    let mut r2 = Replica::default();
    r1.aplicar((2, 20));
    r2.aplicar((1, 10));
    println!("antes do merge: r1={:?} r2={:?}", r1.ler(), r2.ler());
    let escrita_antiga = r1.valor.expect("escrita");
    let escrita_nova = r2.valor.expect("escrita");
    r2.aplicar(escrita_antiga.max(escrita_nova));
    r1.aplicar(escrita_antiga.max(escrita_nova));
    println!(
        "depois do merge: r1={:?} r2={:?} convergiu={}",
        r1.ler(),
        r2.ler(),
        r1.ler() == r2.ler()
    );
}
