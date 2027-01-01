//! Relógios lógicos: Lamport e HLC (Hybrid Logical Clock).
//!
//! O tempo físico é simulado em milissegundos para o exemplo ser
//! determinístico; o algoritmo é o mesmo usado com `SystemTime` em produção.

/// Relógio de Lamport: preserva a relação de causa e efeito, mas não diz
/// quais eventos são concorrentes.
#[derive(Debug, Clone)]
struct Lamport {
    no: u8,
    contador: u64,
}

impl Lamport {
    fn novo(no: u8) -> Self {
        Self { no, contador: 0 }
    }

    fn evento(&mut self) -> u64 {
        self.contador += 1;
        self.contador
    }

    fn enviar(&mut self) -> (u64, u8) {
        (self.evento(), self.no)
    }

    fn receber(&mut self, remoto: u64) -> u64 {
        self.contador = self.contador.max(remoto) + 1;
        self.contador
    }
}

/// HLC: par (tempo físico, contador lógico). Fica perto do relógio de parede
/// e, ao mesmo tempo, nunca volta atrás quando recebe uma mensagem de outro nó.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Hlc {
    fisico_ms: u64,
    logico: u32,
}

impl Hlc {
    fn novo(fisico_ms: u64) -> Self {
        Self {
            fisico_ms,
            logico: 0,
        }
    }

    /// Evento local: usa o relógio de parede, mas garante monotonicidade.
    fn local(&mut self, agora_ms: u64) -> Hlc {
        let anterior = self.fisico_ms;
        self.fisico_ms = self.fisico_ms.max(agora_ms);
        if self.fisico_ms == anterior {
            self.logico = self.logico.saturating_add(1);
        } else {
            self.logico = 0;
        }
        *self
    }

    /// Recebe um timestamp remoto e atualiza o relógio conforme o algoritmo HLC.
    fn receber(&mut self, remoto: Hlc, agora_ms: u64) -> Hlc {
        let local_anterior = self.fisico_ms;
        self.fisico_ms = self.fisico_ms.max(remoto.fisico_ms).max(agora_ms);
        if self.fisico_ms == local_anterior && self.fisico_ms == remoto.fisico_ms {
            self.logico = self.logico.max(remoto.logico) + 1;
        } else if self.fisico_ms == local_anterior {
            self.logico += 1;
        } else if self.fisico_ms == remoto.fisico_ms {
            self.logico = remoto.logico + 1;
        } else {
            self.logico = 0;
        }
        *self
    }
}

fn main() {
    let mut a = Lamport::novo(0);
    let mut b = Lamport::novo(1);

    let a1 = a.evento();
    let a2 = a.evento();
    let b1 = b.evento();
    let (mensagem, de) = a.enviar();
    let b_recebe = b.receber(mensagem);
    println!("lamport: A1={a1} A2={a2} B1={b1} mensagem={mensagem}(de={de}) recebe_em_B={b_recebe}");

    // A1 e B1 não têm relação causal. O desempate total usa o id do nó.
    println!(
        "lamport concorrente: A1={a1} B1={b1}; ordem total = ({a1}, no=0) < ({b1}, no=1)"
    );

    let mut a_hlc = Hlc::novo(1000);
    let mut b_hlc = Hlc::novo(900);
    let ta = a_hlc.local(1000);
    let tb = b_hlc.local(900);
    let tb_recebe = b_hlc.receber(ta, 950);
    // O relógio de parede de B atrasa, mas o HLC não retrocede.
    let tb_atrasado = b_hlc.local(850);
    let ta2 = a_hlc.local(1000);
    let ta_recebe = a_hlc.receber(tb_atrasado, 1000);
    println!("hlc A local(1000)={ta:?}");
    println!("hlc B local(900)={tb:?}");
    println!("hlc B recebe A -> {tb_recebe:?}");
    println!("hlc B local com parede atrasada(850) -> {tb_atrasado:?}");
    println!("hlc A local(1000)={ta2:?}");
    println!("hlc A recebe B -> {ta_recebe:?}");
    let monotono = ta <= tb_recebe && tb_recebe <= tb_atrasado && tb_atrasado <= ta_recebe;
    println!("hlc monotono: {monotono}");
}
