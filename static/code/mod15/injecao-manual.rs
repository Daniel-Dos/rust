use std::fmt;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

#[derive(Debug)]
enum ErroRepositorio {
    Duplicado(String),
    Falha(String),
}

impl fmt::Display for ErroRepositorio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicado(sku) => write!(f, "sku duplicado: {sku}"),
            Self::Falha(mensagem) => write!(f, "falha no repositório: {mensagem}"),
        }
    }
}

impl std::error::Error for ErroRepositorio {}

trait ProdutoRepository: Send + Sync {
    fn listar(&self) -> Result<Vec<Produto>, ErroRepositorio>;
    fn inserir(&self, produto: Produto) -> Result<(), ErroRepositorio>;
}

struct RepositorioMemoria {
    produtos: Mutex<Vec<Produto>>,
}

impl RepositorioMemoria {
    fn new(itens: Vec<Produto>) -> Self {
        Self {
            produtos: Mutex::new(itens),
        }
    }
}

impl ProdutoRepository for RepositorioMemoria {
    fn listar(&self) -> Result<Vec<Produto>, ErroRepositorio> {
        let guard = self
            .produtos
            .lock()
            .map_err(|_| ErroRepositorio::Falha("lock envenenado".to_owned()))?;
        Ok(guard.clone())
    }

    fn inserir(&self, produto: Produto) -> Result<(), ErroRepositorio> {
        let mut guard = self
            .produtos
            .lock()
            .map_err(|_| ErroRepositorio::Falha("lock envenenado".to_owned()))?;
        if guard.iter().any(|item| item.sku == produto.sku) {
            return Err(ErroRepositorio::Duplicado(produto.sku));
        }
        guard.push(produto);
        Ok(())
    }
}

struct ServicoProdutos {
    repo: Arc<dyn ProdutoRepository>,
}

impl ServicoProdutos {
    fn new(repo: Arc<dyn ProdutoRepository>) -> Self {
        Self { repo }
    }

    fn listar(&self) -> Result<Vec<Produto>, ErroRepositorio> {
        self.repo.listar()
    }

    fn cadastrar(&self, produto: Produto) -> Result<(), ErroRepositorio> {
        self.repo.inserir(produto)
    }
}

fn main() {
    // Composition root: só aqui o serviço recebe a implementação concreta.
    let repo: Arc<dyn ProdutoRepository> = Arc::new(RepositorioMemoria::new(vec![Produto {
        sku: "SKU-001".to_owned(),
        nome: "Camiseta".to_owned(),
        preco_centavos: 4990,
    }]));
    let servico = ServicoProdutos::new(repo);

    match servico.cadastrar(Produto {
        sku: "SKU-002".to_owned(),
        nome: "Caneca".to_owned(),
        preco_centavos: 2590,
    }) {
        Ok(()) => println!("cadastrado: SKU-002"),
        Err(erro) => println!("erro: {erro}"),
    }

    match servico.listar() {
        Ok(lista) => {
            println!("total: {}", lista.len());
            for produto in lista {
                println!(
                    "{} | {} | {} centavos",
                    produto.sku, produto.nome, produto.preco_centavos
                );
            }
        }
        Err(erro) => println!("erro: {erro}"),
    }

    match servico.cadastrar(Produto {
        sku: "SKU-002".to_owned(),
        nome: "Caneca repetida".to_owned(),
        preco_centavos: 2590,
    }) {
        Ok(()) => println!("cadastrado novamente"),
        Err(erro) => println!("conflito: {erro}"),
    }
}
