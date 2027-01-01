//! Negociação de versão e máquina de estados da conexão.
//!
//! A decisão de qual versão usar é uma função pura. A máquina de estados só
//! recebe o resumo de um quadro já decodificado e diz o que responder.

const VERSAO_HANDSHAKE: u8 = 0;
const OP_HELLO: u8 = 0x01;
const OP_GET: u8 = 0x10;
const OP_PUT: u8 = 0x11;

const SRV_MIN: u8 = 1;
const SRV_MAX: u8 = 2;

/// Maior versão na interseção das duas faixas, se existir.
fn negociar(cliente: (u8, u8), servidor: (u8, u8)) -> Option<u8> {
    let menor = cliente.0.max(servidor.0);
    let maior = cliente.1.min(servidor.1);
    (menor <= maior).then_some(maior)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Estado {
    AguardandoHandshake,
    Pronta { versao: u8 },
    Fechada,
}

#[derive(Debug)]
struct Entrada {
    versao: u8,
    opcode: u8,
    faixa_hello: Option<(u8, u8)>,
}

#[derive(Debug, PartialEq, Eq)]
enum Resposta {
    Welcome { versao: u8 },
    Erro { codigo: &'static str, fecha: bool },
    Ok,
}

fn receber(estado: &mut Estado, entrada: &Entrada) -> Vec<Resposta> {
    match *estado {
        Estado::Fechada => vec![Resposta::Erro { codigo: "conexao_fechada", fecha: true }],

        Estado::AguardandoHandshake => {
            let faixa = match (entrada.opcode, entrada.versao, entrada.faixa_hello) {
                (OP_HELLO, VERSAO_HANDSHAKE, Some(faixa)) => faixa,
                _ => {
                    *estado = Estado::Fechada;
                    return vec![Resposta::Erro { codigo: "handshake_obrigatorio", fecha: true }];
                }
            };
            match negociar(faixa, (SRV_MIN, SRV_MAX)) {
                Some(versao) => {
                    *estado = Estado::Pronta { versao };
                    vec![Resposta::Welcome { versao }]
                }
                None => {
                    *estado = Estado::Fechada;
                    vec![Resposta::Erro { codigo: "versao_nao_suportada", fecha: true }]
                }
            }
        }

        Estado::Pronta { versao } => {
            if entrada.opcode == OP_HELLO || entrada.versao != versao {
                *estado = Estado::Fechada;
                return vec![Resposta::Erro { codigo: "payload_invalido", fecha: true }];
            }
            match entrada.opcode {
                OP_GET | OP_PUT => vec![Resposta::Ok],
                _ => vec![Resposta::Erro { codigo: "opcode_desconhecido", fecha: false }],
            }
        }
    }
}

fn main() {
    println!("cliente 1..=2, servidor 1..=2 -> {:?}", negociar((1, 2), (SRV_MIN, SRV_MAX)));
    println!("cliente 1..=1, servidor 1..=2 -> {:?}", negociar((1, 1), (SRV_MIN, SRV_MAX)));
    println!("cliente 3..=4, servidor 1..=2 -> {:?}", negociar((3, 4), (SRV_MIN, SRV_MAX)));

    let hello = |min, max| Entrada {
        versao: VERSAO_HANDSHAKE,
        opcode: OP_HELLO,
        faixa_hello: Some((min, max)),
    };
    let get = |versao| Entrada { versao, opcode: OP_GET, faixa_hello: None };

    // 1. Handshake com sucesso e depois um GET na versão negociada.
    let mut estado = Estado::AguardandoHandshake;
    println!("1: {:?}", receber(&mut estado, &hello(1, 2)));
    println!("   estado={estado:?}");
    println!("2: {:?}", receber(&mut estado, &get(2)));
    println!("   estado={estado:?}");

    // 2. GET antes do handshake: fecha sem negociar nada.
    let mut estado = Estado::AguardandoHandshake;
    println!("3: {:?}", receber(&mut estado, &get(1)));
    println!("   estado={estado:?}");

    // 3. Faixa sem interseção: erro e fecha.
    let mut estado = Estado::AguardandoHandshake;
    println!("4: {:?}", receber(&mut estado, &hello(3, 4)));
    println!("   estado={estado:?}");

    // 4. Cliente tenta usar versão diferente da negociada: fecha.
    let mut estado = Estado::AguardandoHandshake;
    let _ = receber(&mut estado, &hello(1, 1));
    println!("5: {:?}", receber(&mut estado, &get(2)));
    println!("   estado={estado:?}");
}
