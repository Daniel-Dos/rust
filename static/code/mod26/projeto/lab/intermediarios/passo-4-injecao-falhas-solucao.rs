//! Passo 4 do laboratório do Módulo 08: injeção de falhas e cenário
//! completo com quórum, leases e fencing.
//!
//! O injetor configura partições, descarte, duplicação e atraso na rede
//! simulada; o cenário roda sempre a mesma história e devolve o mesmo
//! resultado, sem `sleep` e sem threads.
//! Rode com `rustc --edition 2024 --test passo-4-injecao-falhas-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-3-leases-fencing-solucao.rs"]
pub mod base3;

use base3::base2::base::RedeSimulada;
use base3::{ArmazemFencing, EmissorLease, ErroEscrita};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InjetorFalhas {
    pub particionar: Vec<usize>,
    pub descartar: usize,
    pub duplicar: usize,
    pub atraso_ms: u64,
}

impl InjetorFalhas {
    pub fn novo() -> Self {
        Self::default()
    }

    pub fn particionar_no(mut self, no: usize) -> Self {
        self.particionar.push(no);
        self
    }

    pub fn descartar(mut self, quantidade: usize) -> Self {
        self.descartar = quantidade;
        self
    }

    pub fn duplicar(mut self, quantidade: usize) -> Self {
        self.duplicar = quantidade;
        self
    }

    pub fn atraso(mut self, ms: u64) -> Self {
        self.atraso_ms = ms;
        self
    }

    pub fn aplicar(&self, rede: &mut RedeSimulada) {
        for &no in &self.particionar {
            rede.particionar(no);
        }
        rede.definir_atraso(self.atraso_ms);
        if self.descartar > 0 {
            rede.descartar_proximas(self.descartar);
        }
        if self.duplicar > 0 {
            rede.duplicar_proximas(self.duplicar);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoCenario {
    pub linhas: Vec<String>,
    pub valor_final: Option<(u64, String)>,
    pub aplicacoes: usize,
    pub rejeitou_antigo: bool,
    pub rejeitou_sem_quorum: bool,
    pub tokens: Vec<u64>,
}

pub fn executar_cenario() -> Result<ResultadoCenario, String> {
    let mut linhas = Vec::new();
    let mut rede = RedeSimulada::nova();
    let mut emissor = EmissorLease::novo();
    let mut armazem = ArmazemFencing::novo();

    // 1. Líder 1 obtém token 1 e escreve com o nó 2 particionado.
    let lider1 = emissor
        .conceder("lider-1", rede.agora_ms(), 100)
        .map_err(|e| format!("{e:?}"))?;
    InjetorFalhas::novo().particionar_no(2).aplicar(&mut rede);
    let v1 = armazem
        .escrever(&mut rede, lider1.token, "sku-1", "v1", "idem-1")
        .map_err(|e| format!("{e:?}"))?;
    linhas.push(format!(
        "lider1 token={} versao={} acks={}",
        lider1.token, v1, armazem.quorum().acks_escrita
    ));
    rede.curar(2);

    // 2. A rede duplica uma requisição; o nó precisa ser idempotente.
    let antes = armazem.quorum().aplicacoes;
    InjetorFalhas::novo().duplicar(1).aplicar(&mut rede);
    let v_dup = armazem
        .escrever(&mut rede, lider1.token, "sku-2", "x", "idem-2")
        .map_err(|e| format!("{e:?}"))?;
    let novas = armazem.quorum().aplicacoes - antes;
    linhas.push(format!(
        "duplicacao: versao={v_dup} aplicacoes_novas={novas}"
    ));

    // 3. O lease do líder 1 expira; líder 2 recebe token 2.
    rede.avancar(100);
    let lider2 = emissor
        .conceder("lider-2", rede.agora_ms(), 100)
        .map_err(|e| format!("{e:?}"))?;
    let v2 = armazem
        .escrever(&mut rede, lider2.token, "sku-1", "v2", "idem-3")
        .map_err(|e| format!("{e:?}"))?;
    linhas.push(format!(
        "lider2 token={} versao={v2}",
        lider2.token
    ));

    // 4. A escrita atrasada do líder antigo é rejeitada pelo fencing.
    let rejeitou_antigo = matches!(
        armazem.escrever(&mut rede, lider1.token, "sku-1", "antigo", "idem-4"),
        Err(ErroEscrita::TokenObsoleto { .. })
    );
    linhas.push(format!("lider antigo rejeitado={rejeitou_antigo}"));

    // 5. Dois nós fora: escrita é recusada sem consumir versão.
    InjetorFalhas::novo()
        .particionar_no(1)
        .particionar_no(2)
        .aplicar(&mut rede);
    let erro_quorum = armazem.escrever(&mut rede, lider2.token, "sku-3", "y", "idem-5");
    let rejeitou_sem_quorum = matches!(erro_quorum, Err(ErroEscrita::SemQuorum));
    linhas.push(format!("dois nos fora rejeitou={rejeitou_sem_quorum}"));
    rede.curar(1);
    rede.curar(2);

    // 6. Repetição depois de curar a rede: o mesmo idem conclui uma vez só.
    let v3 = armazem
        .escrever(&mut rede, lider2.token, "sku-3", "y", "idem-5")
        .map_err(|e| format!("{e:?}"))?;
    linhas.push(format!("retry apos curar: versao={v3}"));

    // 7. O lease do líder 2 expira e um terceiro líder recebe token 3.
    rede.avancar(100);
    let lider3 = emissor
        .conceder("lider-3", rede.agora_ms(), 100)
        .map_err(|e| format!("{e:?}"))?;
    linhas.push(format!(
        "lider3 token={} proximo_token={}",
        lider3.token,
        emissor.proximo_token()
    ));

    let valor_final = armazem
        .ler(&mut rede, "sku-1")
        .map_err(|e| format!("{e:?}"))?;
    linhas.push(format!("valor final={valor_final:?}"));

    Ok(ResultadoCenario {
        linhas,
        valor_final,
        aplicacoes: armazem.quorum().aplicacoes,
        rejeitou_antigo,
        rejeitou_sem_quorum,
        tokens: vec![lider1.token, lider2.token, lider3.token],
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use base3::base2::{ErroQuorum, QUORUM_ESCRITA};

    #[test]
    fn cenario_completo_e_deterministico() {
        let a = executar_cenario().unwrap();
        let b = executar_cenario().unwrap();
        assert_eq!(a, b);
        assert_eq!(a.valor_final, Some((3, "v2".to_owned())));
        assert!(a.rejeitou_antigo);
        assert!(a.rejeitou_sem_quorum);
        assert_eq!(a.tokens, vec![1, 2, 3]);
        assert!(a.aplicacoes >= 3 * 3);
        assert!(a.linhas.iter().any(|l| l.contains("lider antigo rejeitado=true")));
    }

    #[test]
    fn injetor_configura_particao_descarte_duplicacao_e_atraso() {
        let mut rede = RedeSimulada::nova();
        InjetorFalhas::novo()
            .particionar_no(2)
            .descartar(1)
            .duplicar(1)
            .atraso(5)
            .aplicar(&mut rede);
        rede.enviar(0, 1, b"a".to_vec());
        assert_eq!(rede.pendentes(), 0);
        assert_eq!(rede.descartadas, 1);
        rede.enviar(0, 1, b"b".to_vec());
        assert_eq!(rede.pendentes(), 2);
        assert!(rede.entregar_proximas().is_empty());
        rede.avancar(5);
        let entregues = rede.entregar_proximas();
        assert_eq!(entregues.len(), 2);
        assert_eq!(entregues[0].payload, b"b");
        rede.enviar(0, 2, b"c".to_vec());
        assert!(rede.entregar_proximas().is_empty());
        assert_eq!(rede.descartadas, 2);
    }

    #[test]
    fn falha_temporaria_e_retry_idempotente_nao_duplica_versao() {
        let mut rede = RedeSimulada::nova();
        let mut emissor = EmissorLease::novo();
        let mut armazem = ArmazemFencing::novo();
        let lease = emissor.conceder("lider", 0, 100).unwrap();

        InjetorFalhas::novo()
            .particionar_no(1)
            .particionar_no(2)
            .aplicar(&mut rede);
        assert_eq!(
            armazem.escrever(&mut rede, lease.token, "sku-1", "v1", "idem-1"),
            Err(ErroEscrita::SemQuorum)
        );
        rede.curar(1);
        rede.curar(2);

        let v = armazem
            .escrever(&mut rede, lease.token, "sku-1", "v1", "idem-1")
            .unwrap();
        let aplicacoes = armazem.quorum().aplicacoes;
        assert_eq!(v, 1);
        assert_eq!(aplicacoes, 3);
        let repetida = armazem
            .escrever(&mut rede, lease.token, "sku-1", "v1", "idem-1")
            .unwrap();
        assert_eq!(repetida, v);
        assert_eq!(armazem.quorum().aplicacoes, aplicacoes);
    }

    #[test]
    fn quorum_exige_maioria_e_aceita_um_no_fora() {
        assert_eq!(QUORUM_ESCRITA, 2);
        let mut rede = RedeSimulada::nova();
        let mut armazem = ArmazemFencing::novo();
        InjetorFalhas::novo().particionar_no(2).aplicar(&mut rede);
        assert_eq!(
            armazem.escrever(&mut rede, 1, "k", "v", "idem-1").unwrap(),
            1
        );
        assert_eq!(armazem.quorum().acks_escrita, 2);
        assert_eq!(
            armazem.ler(&mut rede, "k").unwrap(),
            Some((1, "v".to_owned()))
        );
        rede.particionar(1);
        assert_eq!(
            armazem.ler(&mut rede, "k"),
            Err(ErroQuorum::Indisponivel)
        );
    }
}
