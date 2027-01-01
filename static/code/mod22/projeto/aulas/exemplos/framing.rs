//! Framing por tamanho sobre um stream simulado.
//!
//! TCP entrega bytes, não mensagens. O prefixo de 4 bytes em big-endian diz
//! quantos bytes de payload vêm depois; o decodificador só devolve um quadro
//! quando tem o cabeçalho e o payload inteiros.

const MAX_QUADRO: usize = 64;

fn codificar(payload: &[u8]) -> Vec<u8> {
    let mut quadro = Vec::with_capacity(4 + payload.len());
    quadro.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    quadro.extend_from_slice(payload);
    quadro
}

#[derive(Default)]
struct Decodificador {
    buf: Vec<u8>,
}

impl Decodificador {
    fn alimentar(&mut self, pedaco: &[u8]) -> Result<Vec<Vec<u8>>, &'static str> {
        self.buf.extend_from_slice(pedaco);
        let mut mensagens = Vec::new();
        let mut usado = 0;
        loop {
            let resto = &self.buf[usado..];
            if resto.len() < 4 {
                break;
            }
            let tamanho = u32::from_be_bytes(resto[..4].try_into().unwrap()) as usize;
            if tamanho > MAX_QUADRO {
                return Err("quadro maior que o limite");
            }
            if resto.len() < 4 + tamanho {
                break;
            }
            mensagens.push(resto[4..4 + tamanho].to_vec());
            usado += 4 + tamanho;
        }
        if usado > 0 {
            self.buf.drain(..usado);
        }
        Ok(mensagens)
    }
}

fn main() {
    // O cliente fez dois writes. O "kernel" pode entregar isso de qualquer
    // jeito: tudo junto, picado, ou com o começo do segundo quadro no mesmo
    // read do fim do primeiro.
    let mut stream = codificar(b"PUT sku-1 abc");
    stream.extend(codificar(b"GET sku-1"));

    let pedacos = [&stream[..3], &stream[3..4], &stream[4..19], &stream[19..]];

    let mut dec = Decodificador::default();
    for (i, pedaco) in pedacos.iter().enumerate() {
        println!(
            "read {i}: {} bytes -> {:?}",
            pedaco.len(),
            String::from_utf8_lossy(pedaco)
        );
        for mensagem in dec.alimentar(pedaco).unwrap() {
            println!("  quadro completo: {:?}", String::from_utf8_lossy(&mensagem));
        }
    }
    println!("bytes parciais guardados no fim: {}", dec.buf.len());

    // Sem framing, cada read seria tratado como uma mensagem inteira:
    let primeiro_read = &stream[..3];
    println!(
        "sem framing, o primeiro read viraria a mensagem {:?}",
        String::from_utf8_lossy(primeiro_read)
    );

    let mut enorme = ((MAX_QUADRO + 1) as u32).to_be_bytes().to_vec();
    enorme.extend_from_slice(&[0; 8]);
    println!("tamanho grande demais: {:?}", Decodificador::default().alimentar(&enorme));
}
