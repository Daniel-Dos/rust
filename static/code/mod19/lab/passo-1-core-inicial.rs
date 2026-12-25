// TODO: conclua o dominio e a porta do armazem.
//
// Tarefas:
// 1. `Chave::nova` deve rejeitar texto vazio (sem contar espacos) e acima de 32 bytes.
// 2. `Valor::novo` deve rejeitar valores acima de 4096 bytes.
// 3. `Armazem` precisa dos metodos inserir, obter, remover e listar.
// 4. `ErroArmazem` deve implementar `Display` e `std::error::Error`.

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chave(String);

impl Chave {
    pub fn nova(texto: impl Into<String>) -> Result<Self, ErroArmazem> {
        let _ = texto.into();
        todo!("validar chave vazia e tamanho maximo")
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Valor(Vec<u8>);

impl Valor {
    pub fn novo(bytes: impl Into<Vec<u8>>) -> Result<Self, ErroArmazem> {
        let _ = bytes.into();
        todo!("validar tamanho maximo do valor")
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroArmazem {
    ChaveInvalida(String),
    ValorInvalido(String),
    NaoEncontrado(Chave),
    FalhaInterna(String),
}

pub type Resultado<T> = Result<T, ErroArmazem>;

pub trait Armazem: Send + Sync {
    fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()>;
    fn obter(&self, chave: &Chave) -> Resultado<Valor>;
    fn remover(&self, chave: &Chave) -> Resultado<Valor>;
    fn listar(&self, prefixo: &str) -> Resultado<Vec<Chave>>;
}
