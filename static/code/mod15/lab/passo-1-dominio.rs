use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ErroValidacao {
    SkuVazio,
    NomeVazio,
    PrecoInvalido,
}

impl fmt::Display for ErroValidacao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SkuVazio => write!(f, "sku não pode ser vazio"),
            Self::NomeVazio => write!(f, "nome não pode ser vazio"),
            Self::PrecoInvalido => write!(f, "preço deve ser maior que zero"),
        }
    }
}

impl std::error::Error for ErroValidacao {}

#[derive(Debug)]
struct NovoProduto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

impl NovoProduto {
    fn validar(&self) -> Result<(), Vec<ErroValidacao>> {
        // TODO: acumule todos os erros em vez de retornar no primeiro.
        if self.sku.trim().is_empty() {
            return Err(vec![ErroValidacao::SkuVazio]);
        }
        if self.nome.trim().is_empty() {
            return Err(vec![ErroValidacao::NomeVazio]);
        }
        if self.preco_centavos <= 0 {
            return Err(vec![ErroValidacao::PrecoInvalido]);
        }
        Ok(())
    }

    fn em_produto(self) -> Result<Produto, Vec<ErroValidacao>> {
        self.validar()?;
        Ok(Produto {
            sku: self.sku,
            nome: self.nome,
            preco_centavos: self.preco_centavos,
        })
    }
}

fn main() {
    let casos = vec![
        NovoProduto {
            sku: "SKU-001".to_owned(),
            nome: "Camiseta".to_owned(),
            preco_centavos: 4990,
        },
        NovoProduto {
            sku: " ".to_owned(),
            nome: " ".to_owned(),
            preco_centavos: 0,
        },
    ];

    for caso in casos {
        match caso.em_produto() {
            Ok(produto) => println!(
                "produto: {} | {} | {} centavos",
                produto.sku, produto.nome, produto.preco_centavos
            ),
            Err(erros) => {
                println!("erros: {}", erros.len());
                for erro in erros {
                    println!("- {erro}");
                }
            }
        }
    }
}
