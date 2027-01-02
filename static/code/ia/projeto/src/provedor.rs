mod cliente;
mod configuracao;
mod deepseek;
mod gemini;
mod ollama;
mod openai;

use rig::{DynModel, operation::Completion};

pub use cliente::criar;
pub use configuracao::{Provedor, de_ambiente};

/// Modelo de completação com o provider concreto apagado pelo Rig.
pub type Modelo = DynModel<Completion>;
