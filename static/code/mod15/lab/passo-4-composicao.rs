use std::fmt;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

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
        let mut erros = Vec::new();
        if self.sku.trim().is_empty() {
            erros.push(ErroValidacao::SkuVazio);
        }
        if self.nome.trim().is_empty() {
            erros.push(ErroValidacao::NomeVazio);
        }
        if self.preco_centavos <= 0 {
            erros.push(ErroValidacao::PrecoInvalido);
        }
        if erros.is_empty() { Ok(()) } else { Err(erros) }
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

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NovoProdutoDto {
    sku: String,
    nome: String,
    #[serde(alias = "preco_centavos")]
    preco_centavos: i64,
}

impl NovoProdutoDto {
    fn para_dominio(self) -> Result<Produto, Vec<ErroValidacao>> {
        NovoProduto {
            sku: self.sku,
            nome: self.nome,
            preco_centavos: self.preco_centavos,
        }
        .em_produto()
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProdutoResposta {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

impl From<Produto> for ProdutoResposta {
    fn from(produto: Produto) -> Self {
        Self {
            sku: produto.sku,
            nome: produto.nome,
            preco_centavos: produto.preco_centavos,
        }
    }
}

#[derive(Debug, Serialize)]
struct ErroResposta {
    status: u16,
    mensagem: String,
}

#[derive(Debug)]
enum ErroRepositorio {
    Duplicado(String),
    Indisponivel,
}

impl fmt::Display for ErroRepositorio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicado(sku) => write!(f, "sku duplicado: {sku}"),
            Self::Indisponivel => write!(f, "repositório indisponível"),
        }
    }
}

impl std::error::Error for ErroRepositorio {}

trait ProdutoRepository: Send + Sync {
    fn listar(&self) -> Result<Vec<Produto>, ErroRepositorio>;
    fn inserir(&self, produto: Produto) -> Result<(), ErroRepositorio>;
}

#[derive(Default)]
struct RepositorioMemoria {
    produtos: Mutex<Vec<Produto>>,
}

impl RepositorioMemoria {
    fn new() -> Self {
        Self::default()
    }
}

impl ProdutoRepository for RepositorioMemoria {
    fn listar(&self) -> Result<Vec<Produto>, ErroRepositorio> {
        let guard = self
            .produtos
            .lock()
            .map_err(|_| ErroRepositorio::Indisponivel)?;
        Ok(guard.clone())
    }

    fn inserir(&self, produto: Produto) -> Result<(), ErroRepositorio> {
        let mut guard = self
            .produtos
            .lock()
            .map_err(|_| ErroRepositorio::Indisponivel)?;
        if guard.iter().any(|item| item.sku == produto.sku) {
            return Err(ErroRepositorio::Duplicado(produto.sku));
        }
        guard.push(produto);
        Ok(())
    }
}

#[derive(Debug)]
enum ErroAplicacao {
    Validacao(Vec<ErroValidacao>),
    Conflito,
    Infraestrutura,
}

struct ServicoProdutos {
    repo: Arc<dyn ProdutoRepository>,
}

impl ServicoProdutos {
    // TODO: receba `Arc<dyn ProdutoRepository>` em vez de criar um novo.
    fn new() -> Self {
        Self {
            repo: Arc::new(RepositorioMemoria::new()),
        }
    }

    fn cadastrar(&self, dto: NovoProdutoDto) -> Result<Produto, ErroAplicacao> {
        let produto = dto
            .para_dominio()
            .map_err(ErroAplicacao::Validacao)?;
        self.repo
            .inserir(produto.clone())
            .map_err(|erro| match erro {
                ErroRepositorio::Duplicado(_) => ErroAplicacao::Conflito,
                ErroRepositorio::Indisponivel => ErroAplicacao::Infraestrutura,
            })?;
        Ok(produto)
    }

    fn listar(&self) -> Result<Vec<Produto>, ErroAplicacao> {
        self.repo.listar().map_err(|erro| match erro {
            ErroRepositorio::Duplicado(_) | ErroRepositorio::Indisponivel => {
                ErroAplicacao::Infraestrutura
            }
        })
    }
}

#[derive(Clone)]
struct AppState {
    servico: Arc<ServicoProdutos>,
}

fn resposta_erro(status: u16, mensagem: String) -> (u16, String) {
    let corpo = ErroResposta { status, mensagem };
    let texto = serde_json::to_string(&corpo).unwrap_or_else(|_| "{}".to_owned());
    (status, texto)
}

fn criar_produto(_state: &AppState, corpo: &str) -> (u16, String) {
    // TODO: use o serviço compartilhado em `_state`, não crie outro aqui.
    let servico = ServicoProdutos::new();
    let dto: NovoProdutoDto = match serde_json::from_str(corpo) {
        Ok(dto) => dto,
        Err(erro) => return resposta_erro(400, erro.to_string()),
    };
    match servico.cadastrar(dto) {
        Ok(produto) => {
            let resposta = ProdutoResposta::from(produto);
            match serde_json::to_string(&resposta) {
                Ok(texto) => (201, texto),
                Err(_) => resposta_erro(500, "erro interno".to_owned()),
            }
        }
        Err(ErroAplicacao::Validacao(erros)) => {
            let mensagens: Vec<String> = erros.iter().map(ToString::to_string).collect();
            resposta_erro(422, mensagens.join("; "))
        }
        Err(ErroAplicacao::Conflito) => {
            resposta_erro(409, "sku ja cadastrado".to_owned())
        }
        Err(ErroAplicacao::Infraestrutura) => {
            resposta_erro(500, "erro interno".to_owned())
        }
    }
}

#[derive(Debug)]
struct ConfiguracaoApp {
    porta: u16,
    pool_max: u32,
}

fn montar_app() -> (ConfiguracaoApp, AppState) {
    let config = ConfiguracaoApp {
        porta: 3000,
        pool_max: 5,
    };
    // TODO: crie o repositório aqui e injete no serviço.
    let servico = Arc::new(ServicoProdutos::new());
    (config, AppState { servico })
}

fn imprimir(rotulo: &str, (status, corpo): (u16, String)) {
    println!("{rotulo}: {status} {corpo}");
}

fn main() {
    let (config, state) = montar_app();
    println!("config: porta={} pool_max={}", config.porta, config.pool_max);

    imprimir(
        "criar SKU-001",
        criar_produto(
            &state,
            r#"{"sku":"SKU-001","nome":"Camiseta","precoCentavos":4990}"#,
        ),
    );
    imprimir(
        "criar inválido",
        criar_produto(
            &state,
            r#"{"sku":" ","nome":" ","precoCentavos":0}"#,
        ),
    );
    imprimir(
        "criar duplicado",
        criar_produto(
            &state,
            r#"{"sku":"SKU-001","nome":"Outra","precoCentavos":1000}"#,
        ),
    );
    imprimir(
        "criar SKU-002",
        criar_produto(
            &state,
            r#"{"sku":"SKU-002","nome":"Caneca","preco_centavos":2590}"#,
        ),
    );

    match state.servico.listar() {
        Ok(produtos) => {
            let skus: Vec<&str> = produtos.iter().map(|p| p.sku.as_str()).collect();
            println!("lista: {}", skus.join(", "));
        }
        Err(_) => println!("lista: erro"),
    }
}
