//! Cabeçalho e payload do protocolo do `armazem`, sem socket e sem runtime.
//!
//! Todo inteiro vai em big-endian (ordem de rede). O comprimento de cada
//! campo variável vem antes dos bytes, então o decodificador nunca precisa
//! adivinhar onde uma chave termina.

const MAGIC: [u8; 4] = *b"ARMZ";
const TAM_CABECALHO: usize = 16;
const MAX_QUADRO: usize = 64 * 1024;
const MAX_PAYLOAD: usize = MAX_QUADRO - TAM_CABECALHO;

const VERSAO_V1: u8 = 1;
const OP_PUT: u8 = 0x11;
const OP_ERRO: u8 = 0x83;

#[derive(Debug, PartialEq, Eq)]
struct Quadro {
    versao: u8,
    opcode: u8,
    flags: u16,
    id: u32,
    payload: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
enum Erro {
    MagicInvalido,
    GrandeDemais(usize),
    PayloadInvalido(&'static str),
}

impl Quadro {
    fn codificar(&self) -> Result<Vec<u8>, Erro> {
        if self.payload.len() > MAX_PAYLOAD {
            return Err(Erro::GrandeDemais(TAM_CABECALHO + self.payload.len()));
        }
        let mut b = Vec::with_capacity(TAM_CABECALHO + self.payload.len());
        b.extend_from_slice(&MAGIC);
        b.push(self.versao);
        b.push(self.opcode);
        b.extend_from_slice(&self.flags.to_be_bytes());
        b.extend_from_slice(&self.id.to_be_bytes());
        b.extend_from_slice(&(self.payload.len() as u32).to_be_bytes());
        b.extend_from_slice(&self.payload);
        Ok(b)
    }
}

#[derive(Default)]
struct Decodificador {
    buf: Vec<u8>,
}

impl Decodificador {
    fn alimentar(&mut self, bytes: &[u8]) -> Result<Vec<Quadro>, Erro> {
        self.buf.extend_from_slice(bytes);
        let mut saida = Vec::new();
        let mut usado = 0;
        loop {
            let resto = &self.buf[usado..];
            if resto.len() < TAM_CABECALHO {
                break;
            }
            if resto[..4] != MAGIC {
                return Err(Erro::MagicInvalido);
            }
            let tamanho = u32::from_be_bytes(resto[12..16].try_into().unwrap()) as usize;
            // Valida o limite antes de esperar (ou alocar) o payload.
            if tamanho > MAX_PAYLOAD {
                return Err(Erro::GrandeDemais(TAM_CABECALHO + tamanho));
            }
            if resto.len() < TAM_CABECALHO + tamanho {
                break;
            }
            saida.push(Quadro {
                versao: resto[4],
                opcode: resto[5],
                flags: u16::from_be_bytes(resto[6..8].try_into().unwrap()),
                id: u32::from_be_bytes(resto[8..12].try_into().unwrap()),
                payload: resto[TAM_CABECALHO..TAM_CABECALHO + tamanho].to_vec(),
            });
            usado += TAM_CABECALHO + tamanho;
        }
        if usado > 0 {
            self.buf.drain(..usado);
        }
        Ok(saida)
    }
}

/// PUT: chave_len (u16) + chave + valor_len (u32) + valor.
fn codificar_put(chave: &[u8], valor: &[u8]) -> Result<Vec<u8>, Erro> {
    if chave.len() > u16::MAX as usize {
        return Err(Erro::PayloadInvalido("chave longa demais"));
    }
    let mut p = Vec::new();
    p.extend_from_slice(&(chave.len() as u16).to_be_bytes());
    p.extend_from_slice(chave);
    p.extend_from_slice(&(valor.len() as u32).to_be_bytes());
    p.extend_from_slice(valor);
    Ok(p)
}

struct Leitor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Leitor<'a> {
    fn novos(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }
    fn u16(&mut self) -> Result<u16, Erro> {
        let b = self.bytes(2)?;
        Ok(u16::from_be_bytes(b.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, Erro> {
        let b = self.bytes(4)?;
        Ok(u32::from_be_bytes(b.try_into().unwrap()))
    }
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], Erro> {
        let fim = self.pos.checked_add(n).ok_or(Erro::PayloadInvalido("overflow"))?;
        if fim > self.bytes.len() {
            return Err(Erro::PayloadInvalido("bytes faltando"));
        }
        let fatia = &self.bytes[self.pos..fim];
        self.pos = fim;
        Ok(fatia)
    }
    fn fim(&self) -> Result<(), Erro> {
        if self.pos == self.bytes.len() {
            Ok(())
        } else {
            Err(Erro::PayloadInvalido("bytes sobrando"))
        }
    }
}

fn decodificar_put(payload: &[u8]) -> Result<(Vec<u8>, Vec<u8>), Erro> {
    let mut l = Leitor::novos(payload);
    let n = l.u16()? as usize;
    let chave = l.bytes(n)?.to_vec();
    let m = l.u32()? as usize;
    let valor = l.bytes(m)?.to_vec();
    l.fim()?;
    Ok((chave, valor))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

fn main() {
    let payload = codificar_put(b"sku-1", b"abc").unwrap();
    let quadro = Quadro {
        versao: VERSAO_V1,
        opcode: OP_PUT,
        flags: 0,
        id: 7,
        payload,
    };
    let bytes = quadro.codificar().unwrap();
    println!("bytes: {}", hex(&bytes));
    println!("cabecalho: {} bytes, payload: {} bytes", TAM_CABECALHO, bytes.len() - TAM_CABECALHO);

    // Chega em dois pedaços: o primeiro não basta para completar o quadro.
    let mut dec = Decodificador::default();
    println!("primeiro pedaco: {:?}", dec.alimentar(&bytes[..20]));
    let quadros = dec.alimentar(&bytes[20..]).unwrap();
    assert_eq!(quadros, vec![quadro]);
    println!("quadro decodificado: {:?}", quadros[0]);
    let (chave, valor) = decodificar_put(&quadros[0].payload).unwrap();
    println!(
        "PUT: chave={:?} valor={:?}",
        String::from_utf8_lossy(&chave),
        String::from_utf8_lossy(&valor)
    );

    // Bytes sobrando no payload são rejeitados, não ignorados.
    let mut sobrando = codificar_put(b"k", b"v").unwrap();
    sobrando.push(0);
    println!("payload com byte sobrando: {:?}", decodificar_put(&sobrando));

    // Magic errado e tamanho acima do limite são pegos no cabeçalho.
    let mut ruim = bytes.clone();
    ruim[0] = b'X';
    println!("magic errado: {:?}", Decodificador::default().alimentar(&ruim));

    let mut enorme = bytes[..TAM_CABECALHO].to_vec();
    enorme[12..16].copy_from_slice(&((MAX_PAYLOAD + 1) as u32).to_be_bytes());
    println!("tamanho grande demais: {:?}", Decodificador::default().alimentar(&enorme));

    // Erro é só mais um opcode com payload próprio: código (u16) + mensagem.
    let mut erro = Vec::new();
    erro.extend_from_slice(&7u16.to_be_bytes());
    erro.extend_from_slice(b"limite invalido");
    let quadro_erro = Quadro {
        versao: VERSAO_V1,
        opcode: OP_ERRO,
        flags: 0,
        id: 7,
        payload: erro,
    };
    println!("tamanho de um ERRO: {} bytes", quadro_erro.codificar().unwrap().len());
}
