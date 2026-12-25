// TODO: evolua o contrato do `armazem` para o Módulo 02.
//
// Mantenha `Chave`, `Valor`, `ErroChave`, `ErroValor` e a trait `Armazem` do
// Módulo 01. Neste passo:
// 1. Acrescente `Configuracao(String)` e `Sobrecarga` a `ErroArmazem` e
//    atualize o `Display`.
// 2. Crie o handle `Metricas` com contadores atômicos e `MetricasSnapshot`.
// 3. Exponha `nova`, os métodos `registrar_*` e `snapshot`.
// 4. Garanta que clonar `Metricas` compartilhe os contadores.

use std::sync::Arc;
use std::sync::atomic::AtomicU64;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroArmazem {
    // Chave(ErroChave),
    // Valor(ErroValor),
    // NaoEncontrado(Chave),
    // TODO: Configuracao(String)
    // TODO: Sobrecarga
    // FalhaInterna(String),
}

#[derive(Debug, Default)]
struct Contadores {
    insercoes: AtomicU64,
    leituras: AtomicU64,
    remocoes: AtomicU64,
    erros: AtomicU64,
    importados: AtomicU64,
}

#[derive(Debug, Clone, Default)]
pub struct Metricas {
    contadores: Arc<Contadores>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MetricasSnapshot {
    pub insercoes: u64,
    pub leituras: u64,
    pub remocoes: u64,
    pub erros: u64,
    pub importados: u64,
}

impl Metricas {
    pub fn nova() -> Self {
        todo!("criar contadores zerados compartilhados por Arc")
    }

    pub fn registrar_insercao(&self) {
        todo!("incrementar o contador com Ordering::Relaxed")
    }

    pub fn registrar_leitura(&self) {
        todo!("incrementar o contador com Ordering::Relaxed")
    }

    pub fn registrar_remocao(&self) {
        todo!("incrementar o contador com Ordering::Relaxed")
    }

    pub fn registrar_erro(&self) {
        todo!("incrementar o contador com Ordering::Relaxed")
    }

    pub fn registrar_importado(&self) {
        todo!("incrementar o contador com Ordering::Relaxed")
    }

    pub fn snapshot(&self) -> MetricasSnapshot {
        todo!("ler cada contador com Ordering::Relaxed")
    }
}
