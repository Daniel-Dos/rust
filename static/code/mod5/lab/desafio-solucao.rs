// Desafio (solução): catálogo heterogêneo com Box<dyn Resumo>.

#![allow(dead_code)]

trait Resumo {
    fn resumo(&self) -> String;
    fn valor(&self) -> f64;
}

#[allow(dead_code)]
struct Produto {
    nome: String,
    preco: f64,
}

impl Resumo for Produto {
    fn resumo(&self) -> String {
        format!("produto {} (R$ {:.2})", self.nome, self.preco)
    }

    fn valor(&self) -> f64 {
        self.preco
    }
}

#[allow(dead_code)]
struct Servico {
    descricao: String,
    horas: f64,
    valor_hora: f64,
}

impl Resumo for Servico {
    fn resumo(&self) -> String {
        format!("serviço {} ({:.1}h)", self.descricao, self.horas)
    }

    fn valor(&self) -> f64 {
        self.horas * self.valor_hora
    }
}

struct Relatorio {
    itens: Vec<Box<dyn Resumo>>,
}

impl Relatorio {
    fn new() -> Self {
        Self { itens: Vec::new() }
    }

    fn adicionar(&mut self, item: Box<dyn Resumo>) {
        self.itens.push(item);
    }

    fn total(&self) -> f64 {
        self.itens.iter().map(|item| item.valor()).sum()
    }

    fn linhas(&self) -> Vec<String> {
        self.itens.iter().map(|item| item.resumo()).collect()
    }

    fn mais_caro(&self) -> Option<&dyn Resumo> {
        // total_cmp evita o pânico de partial_cmp com NaN.
        self.itens
            .iter()
            .max_by(|a, b| a.valor().total_cmp(&b.valor()))
            .map(|item| item.as_ref())
    }
}

fn main() {
    let mut relatorio = Relatorio::new();
    relatorio.adicionar(Box::new(Produto {
        nome: String::from("Teclado"),
        preco: 199.90,
    }));
    relatorio.adicionar(Box::new(Servico {
        descricao: String::from("Instalação"),
        horas: 1.5,
        valor_hora: 120.0,
    }));

    for linha in relatorio.linhas() {
        println!("- {linha}");
    }
    println!("total: R$ {:.2}", relatorio.total());

    if let Some(item) = relatorio.mais_caro() {
        println!("mais caro: {}", item.resumo());
    }
}
