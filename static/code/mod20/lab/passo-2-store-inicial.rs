// TODO: substitua o `Mutex` único do Módulo 01 por shards.
//
// Tarefas:
// 1. Crie `ArmazemSharded` com `Arc<Vec<Mutex<BTreeMap<...>>>>` e `Metricas`.
// 2. Valide `novo(shards)` em `1..=MAX_SHARDS`, devolvendo `Configuracao`.
// 3. Use hash FNV-1a estável para escolher o shard da chave.
// 4. Converta lock envenenado em `ErroArmazem::FalhaInterna`.
// 5. Atualize `Metricas` em inserir, obter, remover e nos erros.
// 6. Em `listar`, recolha as chaves de todos os shards e ordene o resultado.
// 7. Mantenha os testes de contrato do Módulo 01 passando.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use armazem_core::{Armazem, Chave, ErroArmazem, Metricas, Resultado, Valor};

pub const MAX_SHARDS: usize = 64;

#[derive(Clone)]
pub struct ArmazemSharded {
    shards: Arc<Vec<Mutex<BTreeMap<String, Vec<u8>>>>>,
    metricas: Metricas,
}

impl ArmazemSharded {
    pub fn novo(_shards: usize) -> Resultado<Self> {
        todo!("validar shards e criar um Mutex por balde")
    }
}

impl Armazem for ArmazemSharded {
    fn inserir(&self, _chave: Chave, _valor: Valor) -> Resultado<()> {
        todo!("calcular o shard, travar só ele e atualizar a métrica")
    }

    fn obter(&self, _chave: &Chave) -> Resultado<Valor> {
        todo!("calcular o shard, clonar o valor e contar leitura/erro")
    }

    fn remover(&self, _chave: &Chave) -> Resultado<Valor> {
        todo!("remover do shard correto e devolver o valor removido")
    }

    fn listar(&self, _prefixo: &str) -> Resultado<Vec<Chave>> {
        todo!("recolher um shard por vez, filtrar, ordenar e reconstruir Chave")
    }
}
