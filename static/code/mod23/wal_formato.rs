//! Formato de registro do WAL: cabeçalho, payload e CRC32C.
//!
//! Cada registro tem 20 bytes de cabeçalho seguidos do payload. O CRC32C cobre
//! os 16 primeiros bytes do cabeçalho e o payload. Um leitor que encontra o
//! arquivo cortado no fim devolve `CaudaTruncada`; um byte alterado no meio
//! devolve `Corrupcao`, porque o checksum deixa de bater.

const TAM_CABECALHO: usize = 20;
const MAX_PAYLOAD: usize = 1024 * 1024;

const TIPO_PUT: u8 = 1;
const TIPO_DELETE: u8 = 2;

// Polinômio CRC32C (Castagnoli) refletido.
const POLINOMIO: u32 = 0x82F6_3B78;

const TABELA: [u32; 256] = gerar_tabela();

const fn gerar_tabela() -> [u32; 256] {
    let mut tabela = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut valor = i as u32;
        let mut bit = 0;
        while bit < 8 {
            valor = if valor & 1 != 0 {
                POLINOMIO ^ (valor >> 1)
            } else {
                valor >> 1
            };
            bit += 1;
        }
        tabela[i] = valor;
        i += 1;
    }
    tabela
}

fn crc32c_partes(partes: &[&[u8]]) -> u32 {
    let mut crc = !0u32;
    for parte in partes {
        for &byte in *parte {
            let indice = ((crc as u8) ^ byte) as usize;
            crc = TABELA[indice] ^ (crc >> 8);
        }
    }
    !crc
}

fn crc32c(dados: &[u8]) -> u32 {
    crc32c_partes(&[dados])
}

#[derive(Debug, PartialEq, Eq)]
enum Registro {
    Put { lsn: u64, chave: Vec<u8>, valor: Vec<u8> },
    Delete { lsn: u64, chave: Vec<u8> },
}

impl Registro {
    fn lsn(&self) -> u64 {
        match self {
            Self::Put { lsn, .. } | Self::Delete { lsn, .. } => *lsn,
        }
    }
}

fn codificar_payload(registro: &Registro) -> Vec<u8> {
    let (chave, valor) = match registro {
        Registro::Put { chave, valor, .. } => (chave.as_slice(), Some(valor.as_slice())),
        Registro::Delete { chave, .. } => (chave.as_slice(), None),
    };
    let mut payload = Vec::new();
    payload.extend_from_slice(&(chave.len() as u16).to_be_bytes());
    payload.extend_from_slice(chave);
    if let Some(valor) = valor {
        payload.extend_from_slice(&(valor.len() as u32).to_be_bytes());
        payload.extend_from_slice(valor);
    }
    payload
}

fn codificar(registro: &Registro) -> Vec<u8> {
    let payload = codificar_payload(registro);
    let tipo = match registro {
        Registro::Put { .. } => TIPO_PUT,
        Registro::Delete { .. } => TIPO_DELETE,
    };
    let mut cabecalho = Vec::with_capacity(TAM_CABECALHO);
    cabecalho.extend_from_slice(&registro.lsn().to_be_bytes());
    cabecalho.push(tipo);
    cabecalho.push(0); // flags
    cabecalho.extend_from_slice(&0u16.to_be_bytes()); // reservado
    cabecalho.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    let crc = crc32c_partes(&[&cabecalho, &payload]);
    cabecalho.extend_from_slice(&crc.to_be_bytes());

    let mut bytes = cabecalho;
    bytes.extend_from_slice(&payload);
    bytes
}

#[derive(Debug, PartialEq, Eq)]
enum ErroWal {
    CaudaTruncada { pendentes: usize },
    Corrupcao { offset: usize, motivo: &'static str },
    LsnForaDeOrdem { lsn: u64, anterior: u64 },
}

fn ler_u16(bytes: &[u8], pos: &mut usize) -> Result<u16, ()> {
    let fim = pos.checked_add(2).ok_or(())?;
    let fatia = bytes.get(*pos..fim).ok_or(())?;
    *pos = fim;
    Ok(u16::from_be_bytes(fatia.try_into().unwrap()))
}

fn ler_u32(bytes: &[u8], pos: &mut usize) -> Result<u32, ()> {
    let fim = pos.checked_add(4).ok_or(())?;
    let fatia = bytes.get(*pos..fim).ok_or(())?;
    *pos = fim;
    Ok(u32::from_be_bytes(fatia.try_into().unwrap()))
}

fn decodificar_payload(lsn: u64, tipo: u8, payload: &[u8]) -> Result<Registro, &'static str> {
    let mut pos = 0;
    let tamanho_chave = ler_u16(payload, &mut pos).map_err(|_| "chave ausente")? as usize;
    let fim_chave = pos.checked_add(tamanho_chave).ok_or("tamanho estourou")?;
    let chave = payload
        .get(pos..fim_chave)
        .ok_or("chave curta")?
        .to_vec();
    pos = fim_chave;
    match tipo {
        TIPO_DELETE => {
            if pos != payload.len() {
                return Err("bytes sobrando no DELETE");
            }
            Ok(Registro::Delete { lsn, chave })
        }
        TIPO_PUT => {
            let tamanho_valor = ler_u32(payload, &mut pos).map_err(|_| "valor ausente")? as usize;
            let fim_valor = pos.checked_add(tamanho_valor).ok_or("tamanho estourou")?;
            let valor = payload
                .get(pos..fim_valor)
                .ok_or("valor curto")?
                .to_vec();
            if fim_valor != payload.len() {
                return Err("bytes sobrando no PUT");
            }
            Ok(Registro::Put { lsn, chave, valor })
        }
        _ => Err("tipo de registro desconhecido"),
    }
}

fn ler_tudo(bytes: &[u8]) -> Result<Vec<Registro>, ErroWal> {
    let mut pos = 0;
    let mut ultimo_lsn = 0u64;
    let mut registros = Vec::new();

    while pos < bytes.len() {
        let inicio = pos;
        if bytes.len() - pos < TAM_CABECALHO {
            return Err(ErroWal::CaudaTruncada {
                pendentes: bytes.len() - pos,
            });
        }
        let cabecalho = &bytes[pos..pos + TAM_CABECALHO];
        let lsn = u64::from_be_bytes(cabecalho[0..8].try_into().unwrap());
        let tipo = cabecalho[8];
        let flags = cabecalho[9];
        let reservado = u16::from_be_bytes(cabecalho[10..12].try_into().unwrap());
        let tamanho = u32::from_be_bytes(cabecalho[12..16].try_into().unwrap()) as usize;
        let esperado = u32::from_be_bytes(cabecalho[16..20].try_into().unwrap());

        if flags != 0 || reservado != 0 {
            return Err(ErroWal::Corrupcao {
                offset: inicio,
                motivo: "flags ou reservado diferentes de zero",
            });
        }
        if tamanho > MAX_PAYLOAD {
            return Err(ErroWal::Corrupcao {
                offset: inicio,
                motivo: "tamanho acima do limite",
            });
        }
        let fim = inicio
            .checked_add(TAM_CABECALHO)
            .and_then(|valor| valor.checked_add(tamanho))
            .ok_or(ErroWal::Corrupcao {
                offset: inicio,
                motivo: "tamanho estourou o usize",
            })?;
        if fim > bytes.len() {
            return Err(ErroWal::CaudaTruncada {
                pendentes: bytes.len() - inicio,
            });
        }

        let payload = &bytes[inicio + TAM_CABECALHO..fim];
        let calculado = crc32c_partes(&[&cabecalho[..16], payload]);
        if calculado != esperado {
            return Err(ErroWal::Corrupcao {
                offset: inicio,
                motivo: "checksum não bate",
            });
        }
        if lsn <= ultimo_lsn {
            return Err(ErroWal::LsnForaDeOrdem {
                lsn,
                anterior: ultimo_lsn,
            });
        }
        let registro = decodificar_payload(lsn, tipo, payload).map_err(|motivo| {
            ErroWal::Corrupcao {
                offset: inicio,
                motivo,
            }
        })?;
        registros.push(registro);
        ultimo_lsn = lsn;
        pos = fim;
    }
    Ok(registros)
}

fn main() {
    // Vetor de teste conhecido do CRC32C.
    println!("crc32c(\"123456789\") = {:#010X}", crc32c(b"123456789"));

    let put = Registro::Put {
        lsn: 1,
        chave: b"sku-1".to_vec(),
        valor: b"abc".to_vec(),
    };
    let delete = Registro::Delete {
        lsn: 2,
        chave: b"sku-1".to_vec(),
    };
    let mut wal = codificar(&put);
    wal.extend(codificar(&delete));
    println!("registro PUT: {} bytes", codificar(&put).len());
    println!("registro DELETE: {} bytes", codificar(&delete).len());
    println!("WAL valido: {} registros", ler_tudo(&wal).unwrap().len());

    // Cortar o último registro em qualquer ponto vira cauda truncada.
    let corte = wal.len() - 5;
    println!(
        "corte no ultimo registro: {:?}",
        ler_tudo(&wal[..corte]).unwrap_err()
    );

    // Um byte alterado no payload quebra o CRC.
    let mut corrompido = wal.clone();
    corrompido[56] ^= 0x01; // payload do segundo registro
    println!(
        "byte alterado no payload: {:?}",
        ler_tudo(&corrompido).unwrap_err()
    );

    // LSN repetido ou fora de ordem indica log inconsistente.
    let mut fora_de_ordem = codificar(&put);
    fora_de_ordem.extend(codificar(&Registro::Delete {
        lsn: 1,
        chave: b"sku-1".to_vec(),
    }));
    println!(
        "lsn repetido: {:?}",
        ler_tudo(&fora_de_ordem).unwrap_err()
    );
}
