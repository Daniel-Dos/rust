use std::fmt;

use serde::Serialize;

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

impl ErroValidacao {
    fn campo(&self) -> &'static str {
        match self {
            Self::SkuVazio => "sku",
            Self::NomeVazio => "nome",
            Self::PrecoInvalido => "precoCentavos",
        }
    }
}

#[derive(Debug)]
enum ErroServico {
    Validacao(Vec<ErroValidacao>),
    NaoEncontrado(String),
    Conflito(String),
    Infraestrutura(String),
}

impl fmt::Display for ErroServico {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Validacao(erros) => write!(f, "validação falhou ({} erros)", erros.len()),
            Self::NaoEncontrado(sku) => write!(f, "produto {sku} não encontrado"),
            Self::Conflito(motivo) => write!(f, "conflito: {motivo}"),
            Self::Infraestrutura(mensagem) => write!(f, "infraestrutura: {mensagem}"),
        }
    }
}

impl std::error::Error for ErroServico {}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProblemDetails {
    #[serde(rename = "type")]
    tipo: &'static str,
    title: &'static str,
    status: u16,
    detail: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    erros: Vec<CampoInvalido>,
}

#[derive(Debug, Serialize)]
struct CampoInvalido {
    campo: &'static str,
    mensagem: String,
}

fn para_http(erro: &ErroServico) -> (u16, ProblemDetails) {
    match erro {
        ErroServico::Validacao(erros) => (
            422,
            ProblemDetails {
                tipo: "https://lets-rust.dev/problems/validacao",
                title: "Dados inválidos",
                status: 422,
                detail: "um ou mais campos são inválidos".to_owned(),
                erros: erros
                    .iter()
                    .map(|erro| CampoInvalido {
                        campo: erro.campo(),
                        mensagem: erro.to_string(),
                    })
                    .collect(),
            },
        ),
        ErroServico::NaoEncontrado(sku) => (
            404,
            ProblemDetails {
                tipo: "https://lets-rust.dev/problems/nao-encontrado",
                title: "Não encontrado",
                status: 404,
                detail: format!("produto {sku} não existe"),
                erros: Vec::new(),
            },
        ),
        ErroServico::Conflito(motivo) => (
            409,
            ProblemDetails {
                tipo: "https://lets-rust.dev/problems/conflito",
                title: "Conflito",
                status: 409,
                detail: motivo.clone(),
                erros: Vec::new(),
            },
        ),
        ErroServico::Infraestrutura(_) => (
            500,
            ProblemDetails {
                tipo: "https://lets-rust.dev/problems/interno",
                title: "Erro interno",
                status: 500,
                detail: "erro interno".to_owned(),
                erros: Vec::new(),
            },
        ),
    }
}

fn main() {
    let casos = vec![
        ErroServico::Validacao(vec![
            ErroValidacao::SkuVazio,
            ErroValidacao::NomeVazio,
            ErroValidacao::PrecoInvalido,
        ]),
        ErroServico::NaoEncontrado("SKU-999".to_owned()),
        ErroServico::Conflito("sku já cadastrado".to_owned()),
        ErroServico::Infraestrutura("conexão recusada".to_owned()),
    ];

    for erro in &casos {
        let (status, problema) = para_http(erro);
        let corpo = serde_json::to_string(&problema).unwrap();
        println!("{status} {corpo}");
    }
}
