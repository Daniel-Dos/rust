//! Testes de crash determinísticos: queda entre `write` e `fsync`, cauda
//! truncada e corrupção no meio do log.
//!
//! O disco simulado separa o que está no cache do processo (`cache`) do que
//! já foi confirmado no dispositivo (`persistido`). Só `fsync` copia o cache
//! para `persistido`; ao "reiniciar", o leitor enxerga apenas `persistido`.

const TAM_CABECALHO: usize = 16;
const MAX_PAYLOAD: usize = 4096;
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
            crc = TABELA[((crc as u8) ^ byte) as usize] ^ (crc >> 8);
        }
    }
    !crc
}

fn codificar(lsn: u64, payload: &[u8]) -> Vec<u8> {
    let mut cabecalho = Vec::with_capacity(TAM_CABECALHO);
    cabecalho.extend_from_slice(&lsn.to_be_bytes());
    cabecalho.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    let crc = crc32c_partes(&[&cabecalho, payload]);
    cabecalho.extend_from_slice(&crc.to_be_bytes());
    let mut bytes = cabecalho;
    bytes.extend_from_slice(payload);
    bytes
}

#[derive(Debug, PartialEq, Eq)]
enum ErroLeitura {
    CaudaTruncada { pendentes: usize },
    Corrupcao { offset: usize, motivo: &'static str },
}

fn ler(bytes: &[u8]) -> Result<Vec<u64>, ErroLeitura> {
    let mut pos = 0;
    let mut lsns = Vec::new();
    while pos < bytes.len() {
        let inicio = pos;
        if bytes.len() - pos < TAM_CABECALHO {
            return Err(ErroLeitura::CaudaTruncada {
                pendentes: bytes.len() - pos,
            });
        }
        let cabecalho = &bytes[pos..pos + TAM_CABECALHO];
        let lsn = u64::from_be_bytes(cabecalho[0..8].try_into().unwrap());
        let tamanho = u32::from_be_bytes(cabecalho[8..12].try_into().unwrap()) as usize;
        let esperado = u32::from_be_bytes(cabecalho[12..16].try_into().unwrap());
        if tamanho > MAX_PAYLOAD {
            return Err(ErroLeitura::Corrupcao {
                offset: inicio,
                motivo: "tamanho acima do limite",
            });
        }
        let fim = inicio + TAM_CABECALHO + tamanho;
        if fim > bytes.len() {
            return Err(ErroLeitura::CaudaTruncada {
                pendentes: bytes.len() - inicio,
            });
        }
        let payload = &bytes[inicio + TAM_CABECALHO..fim];
        if crc32c_partes(&[&cabecalho[0..12], payload]) != esperado {
            return Err(ErroLeitura::Corrupcao {
                offset: inicio,
                motivo: "checksum não bate",
            });
        }
        lsns.push(lsn);
        pos = fim;
    }
    Ok(lsns)
}

struct DiscoSimulado {
    cache: Vec<u8>,
    persistido: Vec<u8>,
    escritas: usize,
    fsyncs: usize,
    falhar_apos_write: Option<usize>,
    falhar_apos_fsync: Option<usize>,
}

impl DiscoSimulado {
    fn novo() -> Self {
        Self {
            cache: Vec::new(),
            persistido: Vec::new(),
            escritas: 0,
            fsyncs: 0,
            falhar_apos_write: None,
            falhar_apos_fsync: None,
        }
    }

    fn write(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        self.cache.extend_from_slice(bytes);
        self.escritas += 1;
        if self.falhar_apos_write == Some(self.escritas) {
            return Err("queda depois do write, antes do fsync");
        }
        Ok(())
    }

    fn fsync(&mut self) -> Result<(), &'static str> {
        self.persistido = self.cache.clone();
        self.fsyncs += 1;
        if self.falhar_apos_fsync == Some(self.fsyncs) {
            return Err("queda depois do fsync");
        }
        Ok(())
    }
}

fn gravar_confirmado(disco: &mut DiscoSimulado, lsn: u64, payload: &[u8]) -> Result<(), &'static str> {
    let bytes = codificar(lsn, payload);
    disco.write(&bytes)?;
    disco.fsync()
}

fn main() {
    // Caso 1: registro 2 foi escrito no cache, mas a queda veio antes do fsync.
    let mut disco = DiscoSimulado::novo();
    disco.falhar_apos_write = Some(2);
    gravar_confirmado(&mut disco, 1, b"sku-1=abc").expect("registro 1 confirmado");
    let erro = gravar_confirmado(&mut disco, 2, b"sku-2=def").unwrap_err();
    println!("queda simulada: {erro}");
    println!(
        "visiveis apos reiniciar: {:?}",
        ler(&disco.persistido).expect("log persistido valido")
    );

    // Caso 2: o fsync do registro 2 terminou antes da queda.
    let mut disco = DiscoSimulado::novo();
    disco.falhar_apos_fsync = Some(2);
    gravar_confirmado(&mut disco, 1, b"sku-1=abc").expect("registro 1");
    let erro = gravar_confirmado(&mut disco, 2, b"sku-2=def").unwrap_err();
    println!("queda simulada: {erro}");
    println!(
        "visiveis apos reiniciar: {:?}",
        ler(&disco.persistido).expect("log persistido valido")
    );

    // Caso 3: corte em todos os pontos possíveis do último registro.
    let mut log = codificar(1, b"sku-1=abc");
    let inicio_ultimo = log.len();
    log.extend(codificar(2, b"sku-2=def"));
    let pontos_de_corte = log.len() - inicio_ultimo - 1;
    let mut detectados = 0;
    for corte in inicio_ultimo + 1..log.len() {
        match ler(&log[..corte]) {
            Err(ErroLeitura::CaudaTruncada { .. }) => detectados += 1,
            outro => panic!("corte em {corte} nao detectado: {outro:?}"),
        }
    }
    println!(
        "corte no ultimo registro: {detectados}/{pontos_de_corte} pontos detectados"
    );

    // Caso 4: um byte alterado no registro do meio não passa pelo CRC.
    let mut log = codificar(1, b"sku-1=abc");
    let inicio_segundo = log.len();
    log.extend(codificar(2, b"sku-2=def"));
    log.extend(codificar(3, b"sku-3=ghi"));
    log[inicio_segundo + TAM_CABECALHO + 2] ^= 0x01;
    println!("corrupcao no meio: {:?}", ler(&log).unwrap_err());
}
