//! Segmentos rotativos, snapshot e replay idempotente.
//!
//! O disco é simulado em memória para o exemplo ser determinístico: cada
//! segmento é um vetor de registros. A regra é a mesma de um disco real:
//! carregue o snapshot, faça replay dos segmentos na ordem e aplique só
//! registros com LSN maior que o último LSN do snapshot.

use std::collections::BTreeMap;

const LIMITE_SEGMENTO: usize = 50;
const MAGIC_SNAPSHOT: &[u8; 4] = b"ARMS";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Operacao {
    Put { chave: Vec<u8>, valor: Vec<u8> },
    Delete { chave: Vec<u8> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Registro {
    lsn: u64,
    operacao: Operacao,
}

type Mapa = BTreeMap<Vec<u8>, Vec<u8>>;

fn codificar_registro(registro: &Registro) -> Vec<u8> {
    let (chave, valor) = match &registro.operacao {
        Operacao::Put { chave, valor } => (chave.as_slice(), Some(valor.as_slice())),
        Operacao::Delete { chave } => (chave.as_slice(), None),
    };
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&registro.lsn.to_be_bytes());
    bytes.push(if valor.is_some() { 1 } else { 2 });
    bytes.extend_from_slice(&(chave.len() as u16).to_be_bytes());
    bytes.extend_from_slice(chave);
    if let Some(valor) = valor {
        bytes.extend_from_slice(&(valor.len() as u32).to_be_bytes());
        bytes.extend_from_slice(valor);
    }
    bytes
}

fn ler_u16(bytes: &[u8], pos: &mut usize) -> Option<u16> {
    let fim = pos.checked_add(2)?;
    let fatia = bytes.get(*pos..fim)?;
    *pos = fim;
    Some(u16::from_be_bytes(fatia.try_into().ok()?))
}

fn ler_u32(bytes: &[u8], pos: &mut usize) -> Option<u32> {
    let fim = pos.checked_add(4)?;
    let fatia = bytes.get(*pos..fim)?;
    *pos = fim;
    Some(u32::from_be_bytes(fatia.try_into().ok()?))
}

/// Lê um registro. `Err(())` significa registro incompleto no fim do segmento.
fn decodificar_registro(bytes: &[u8], pos: &mut usize) -> Result<Registro, ()> {
    if bytes.len() - *pos < 11 {
        return Err(());
    }
    let lsn = u64::from_be_bytes(bytes[*pos..*pos + 8].try_into().unwrap());
    let tipo = bytes[*pos + 8];
    *pos += 9;
    let tamanho_chave = ler_u16(bytes, pos).ok_or(())? as usize;
    let fim_chave = pos.checked_add(tamanho_chave).ok_or(())?;
    let chave = bytes.get(*pos..fim_chave).ok_or(())?.to_vec();
    *pos = fim_chave;
    let operacao = match tipo {
        1 => {
            let tamanho_valor = ler_u32(bytes, pos).ok_or(())? as usize;
            let fim_valor = pos.checked_add(tamanho_valor).ok_or(())?;
            let valor = bytes.get(*pos..fim_valor).ok_or(())?.to_vec();
            *pos = fim_valor;
            Operacao::Put { chave, valor }
        }
        2 => Operacao::Delete { chave },
        _ => return Err(()),
    };
    Ok(Registro { lsn, operacao })
}

fn codificar_snapshot(ultimo_lsn: u64, mapa: &Mapa) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(MAGIC_SNAPSHOT);
    bytes.extend_from_slice(&ultimo_lsn.to_be_bytes());
    bytes.extend_from_slice(&(mapa.len() as u32).to_be_bytes());
    for (chave, valor) in mapa {
        bytes.extend_from_slice(&(chave.len() as u16).to_be_bytes());
        bytes.extend_from_slice(chave);
        bytes.extend_from_slice(&(valor.len() as u32).to_be_bytes());
        bytes.extend_from_slice(valor);
    }
    bytes
}

fn decodificar_snapshot(bytes: &[u8]) -> Result<(u64, Mapa), String> {
    if bytes.get(..4) != Some(MAGIC_SNAPSHOT) {
        return Err("magic do snapshot invalido".to_owned());
    }
    let mut pos = 4;
    let ultimo_lsn = {
        let fim = pos + 8;
        let fatia = bytes.get(pos..fim).ok_or("snapshot curto")?;
        pos = fim;
        u64::from_be_bytes(fatia.try_into().unwrap())
    };
    let quantidade = ler_u32(bytes, &mut pos).ok_or("snapshot curto")?;
    let mut mapa = Mapa::new();
    for _ in 0..quantidade {
        let tamanho_chave = ler_u16(bytes, &mut pos).ok_or("snapshot curto")? as usize;
        let fim_chave = pos.checked_add(tamanho_chave).ok_or("snapshot curto")?;
        let chave = bytes.get(pos..fim_chave).ok_or("snapshot curto")?.to_vec();
        pos = fim_chave;
        let tamanho_valor = ler_u32(bytes, &mut pos).ok_or("snapshot curto")? as usize;
        let fim_valor = pos.checked_add(tamanho_valor).ok_or("snapshot curto")?;
        let valor = bytes.get(pos..fim_valor).ok_or("snapshot curto")?.to_vec();
        pos = fim_valor;
        mapa.insert(chave, valor);
    }
    if pos != bytes.len() {
        return Err("bytes sobrando no snapshot".to_owned());
    }
    Ok((ultimo_lsn, mapa))
}

fn aplicar(mapa: &mut Mapa, operacao: &Operacao) {
    match operacao {
        Operacao::Put { chave, valor } => {
            mapa.insert(chave.clone(), valor.clone());
        }
        Operacao::Delete { chave } => {
            mapa.remove(chave);
        }
    }
}

#[derive(Default)]
struct Disco {
    segmentos: BTreeMap<u64, Vec<u8>>,
    ativo: u64,
    snapshot: Option<Vec<u8>>,
    maior_lsn_segmento: BTreeMap<u64, u64>,
}

impl Disco {
    fn novo() -> Self {
        Self {
            ativo: 1,
            ..Self::default()
        }
    }

    fn escrever(&mut self, registro: &Registro) {
        let bytes = codificar_registro(registro);
        let atual = self.segmentos.entry(self.ativo).or_default();
        if !atual.is_empty() && atual.len() + bytes.len() > LIMITE_SEGMENTO {
            self.ativo += 1;
        }
        self.segmentos.entry(self.ativo).or_default().extend(bytes);
        self.maior_lsn_segmento.insert(self.ativo, registro.lsn);
    }

    fn records(&self, id: u64) -> Vec<Registro> {
        let bytes = self.segmentos.get(&id).expect("segmento existe");
        let mut pos = 0;
        let mut saida = Vec::new();
        while pos < bytes.len() {
            match decodificar_registro(bytes, &mut pos) {
                Ok(registro) => saida.push(registro),
                Err(()) => break, // cauda truncada: o que veio antes vale
            }
        }
        saida
    }

    fn recuperar(&self) -> (Mapa, u64, usize) {
        let (mut ultimo_lsn, mut mapa) = match &self.snapshot {
            Some(bytes) => {
                let (ultimo_lsn, mapa) = decodificar_snapshot(bytes).expect("snapshot valido");
                (ultimo_lsn, mapa)
            }
            None => (0, Mapa::new()),
        };
        let mut aplicados = 0;
        for id in self.segmentos.keys() {
            for registro in self.records(*id) {
                if registro.lsn > ultimo_lsn {
                    aplicar(&mut mapa, &registro.operacao);
                    ultimo_lsn = registro.lsn;
                    aplicados += 1;
                }
            }
        }
        (mapa, ultimo_lsn, aplicados)
    }

    fn tirar_snapshot(&mut self, ultimo_lsn: u64, mapa: &Mapa) {
        self.snapshot = Some(codificar_snapshot(ultimo_lsn, mapa));
        // Novos registros vão para um segmento novo; segmentos cobertos pelo
        // snapshot podem ser apagados com segurança.
        self.ativo += 1;
        let cobertos: Vec<u64> = self
            .maior_lsn_segmento
            .iter()
            .filter_map(|(id, maior)| (*maior <= ultimo_lsn).then_some(*id))
            .collect();
        for id in &cobertos {
            self.segmentos.remove(id);
            self.maior_lsn_segmento.remove(id);
        }
        println!("segmentos descartados: {cobertos:?}");
    }
}

fn main() {
    let mut disco = Disco::novo();
    let mut mapa = Mapa::new();
    let mut lsn = 0u64;

    let operacoes = [
        Operacao::Put { chave: b"a".to_vec(), valor: b"1".to_vec() },
        Operacao::Put { chave: b"b".to_vec(), valor: b"2".to_vec() },
        Operacao::Put { chave: b"c".to_vec(), valor: b"3".to_vec() },
        Operacao::Put { chave: b"d".to_vec(), valor: b"4".to_vec() },
    ];
    for operacao in operacoes {
        lsn += 1;
        let registro = Registro { lsn, operacao };
        aplicar(&mut mapa, &registro.operacao);
        disco.escrever(&registro);
    }

    let segmentos_antes: Vec<u64> = disco.segmentos.keys().copied().collect();
    println!("segmentos antes do snapshot: {segmentos_antes:?}");

    disco.tirar_snapshot(lsn, &mapa);
    println!("snapshot: lsn={lsn}, chaves={}", mapa.len());

    // Depois do snapshot, uma escrita nova cai no segmento ativo.
    lsn += 1;
    let novo = Registro {
        lsn,
        operacao: Operacao::Put { chave: b"e".to_vec(), valor: b"5".to_vec() },
    };
    disco.escrever(&novo);
    println!("segmento ativo: {}", disco.ativo);

    let (recuperado, ultimo_lsn, aplicados) = disco.recuperar();
    let resumo: Vec<String> = recuperado
        .iter()
        .map(|(chave, valor)| {
            format!(
                "{}={}",
                String::from_utf8_lossy(chave),
                String::from_utf8_lossy(valor)
            )
        })
        .collect();
    println!("replay aplicou {aplicados} registro(s), ultimo_lsn={ultimo_lsn}");
    println!("estado recuperado: {}", resumo.join(" "));

    // Simula uma queda antes de apagar os segmentos antigos: o replay ignora
    // tudo que o snapshot já cobre, então repetir registros antigos é seguro.
    let mut disco_com_sobra = Disco::novo();
    let mut mapa_antigo = Mapa::new();
    for (indice, (chave, valor)) in [(b"a", b"1"), (b"b", b"2"), (b"c", b"3"), (b"d", b"4")]
        .into_iter()
        .enumerate()
    {
        let registro = Registro {
            lsn: indice as u64 + 1,
            operacao: Operacao::Put {
                chave: chave.to_vec(),
                valor: valor.to_vec(),
            },
        };
        aplicar(&mut mapa_antigo, &registro.operacao);
        disco_com_sobra.escrever(&registro);
    }
    disco_com_sobra.snapshot = Some(codificar_snapshot(4, &mapa_antigo));
    disco_com_sobra.escrever(&Registro {
        lsn: 5,
        operacao: Operacao::Put { chave: b"e".to_vec(), valor: b"5".to_vec() },
    });
    let (_, _, aplicados) = disco_com_sobra.recuperar();
    println!("replay com segmentos antigos: {aplicados} registro(s) novo(s)");
}
