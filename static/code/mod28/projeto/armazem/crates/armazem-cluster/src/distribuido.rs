//! Consenso Raft por nó, com mensagens explícitas e transporte abstrato.
//!
//! Diferente do `ClusterRaft` didático, que simula três nós no mesmo processo,
//! aqui cada nó tem a sua própria máquina de estados. O servidor conecta essas
//! máquinas por TCP em processos separados; os testes podem usar transporte
//! em memória. O crate `armazem-dist` fornece a constante de quórum e o teste
//! de rede simulada.

use std::collections::{BTreeMap, BTreeSet};

use armazem_dist::quorum::QUORUM_ESCRITA;

use crate::log::{Comando, Entrada, Log};
use crate::raft::{ErroRaft, Estado, NoRaft};
use crate::snapshot::{Snapshot, criar_snapshot, instalar_snapshot};

/// Mensagens do protocolo de consenso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MensagemRaft {
    RequestVote {
        termo: u64,
        candidato: usize,
        ultimo_indice: u64,
        ultimo_termo: u64,
    },
    RequestVoteResposta {
        termo: u64,
        concedido: bool,
    },
    AppendEntries {
        termo: u64,
        lider: usize,
        prev_indice: u64,
        prev_termo: u64,
        entradas: Vec<Entrada>,
        commit: u64,
    },
    AppendEntriesResposta {
        termo: u64,
        sucesso: bool,
        match_index: u64,
        conflito_indice: u64,
    },
    InstallSnapshot {
        termo: u64,
        lider: usize,
        snapshot: Snapshot,
        sufixo: Vec<Entrada>,
        commit: u64,
    },
    InstallSnapshotResposta {
        termo: u64,
        sucesso: bool,
        match_index: u64,
    },
}

/// Efeito que o nó pede para a camada de aplicação executar no armazenamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EfeitoAplicacao {
    Aplicar(Entrada),
    InstalarSnapshot(Snapshot),
}

/// Mensagens a enviar e efeitos a aplicar depois de processar um evento.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resultado {
    pub enviar: Vec<(usize, MensagemRaft)>,
    pub efeitos: Vec<EfeitoAplicacao>,
}

impl Resultado {
    fn enviar(&mut self, destino: usize, mensagem: MensagemRaft) {
        self.enviar.push((destino, mensagem));
    }

    fn estender(&mut self, outro: Resultado) {
        self.enviar.extend(outro.enviar);
        self.efeitos.extend(outro.efeitos);
    }
}

/// Máquina de consenso de um nó. Não faz I/O, não usa relógio real e pode ser
/// testada com eventos determinísticos.
#[derive(Debug, Clone)]
pub struct NoDistribuido {
    pub id: usize,
    pub total: usize,
    pub no: NoRaft,
    pub lider: Option<usize>,
    pub snapshot: Option<Snapshot>,
    pub limiar_snapshot: usize,
    pub proximo_indice: Vec<u64>,
    pub match_index: Vec<u64>,
    pub votos_recebidos: BTreeSet<usize>,
    pub ultimo_contato_ms: u64,
    pub eleicao_timeout_ms: u64,
    pub particionados: Vec<bool>,
}

impl NoDistribuido {
    #[must_use]
    pub fn novo(id: usize, total: usize) -> Self {
        Self {
            id,
            total,
            no: NoRaft::novo(id),
            lider: None,
            snapshot: None,
            limiar_snapshot: 64,
            proximo_indice: vec![1; total],
            match_index: vec![0; total],
            votos_recebidos: BTreeSet::new(),
            ultimo_contato_ms: 0,
            eleicao_timeout_ms: 300,
            particionados: vec![false; total],
        }
    }

    #[must_use]
    pub fn com_limiar_snapshot(mut self, limiar: usize) -> Self {
        self.limiar_snapshot = limiar.max(1);
        self
    }

    #[must_use]
    pub fn quorum(&self) -> usize {
        if self.total == 3 {
            QUORUM_ESCRITA
        } else {
            self.total / 2 + 1
        }
    }

    #[must_use]
    pub fn lider_id(&self) -> Option<usize> {
        if self.no.estado == Estado::Lider {
            Some(self.id)
        } else {
            self.lider
        }
    }

    #[must_use]
    pub fn termo(&self) -> u64 {
        self.no.termo
    }

    fn virar_seguidor(&mut self, termo: u64, lider: Option<usize>) {
        self.no.termo = termo;
        self.no.estado = Estado::Seguidor;
        self.no.votou_para = None;
        self.votos_recebidos.clear();
        self.lider = lider;
    }

    fn atualizado(&self, ultimo_termo: u64, ultimo_indice: u64) -> bool {
        let meu_termo = self.no.log.ultimo_termo();
        let meu_indice = self.no.log.ultimo_indice();
        ultimo_termo > meu_termo || (ultimo_termo == meu_termo && ultimo_indice >= meu_indice)
    }

    fn aplicar_pendentes(&mut self) -> Vec<EfeitoAplicacao> {
        let mut efeitos = Vec::new();
        while self.no.log.applied_index < self.no.log.commit_index {
            let proximo = self.no.log.applied_index + 1;
            let Some(entrada) = self.no.log.entrada(proximo).cloned() else {
                break;
            };
            self.no
                .log
                .aplicar_ate(proximo, &mut self.no.estado_maquina);
            efeitos.push(EfeitoAplicacao::Aplicar(entrada));
        }
        let pode_snapshot = self.no.log.applied_index == self.no.log.commit_index
            && self.no.log.applied_index > 0
            && self.no.log.entradas.len() >= self.limiar_snapshot;
        if pode_snapshot {
            let indice = self.no.log.applied_index;
            let ultimo_snap = self
                .snapshot
                .as_ref()
                .map(|snap| snap.ultimo_indice)
                .unwrap_or(0);
            if indice > ultimo_snap
                && let Ok(snap) = criar_snapshot(&mut self.no, indice)
            {
                self.snapshot = Some(snap);
            }
        }
        efeitos
    }

    fn enviar_append(&mut self, peer: usize) -> Option<MensagemRaft> {
        if peer == self.id || self.particionados.get(peer).copied().unwrap_or(true) {
            return None;
        }
        let termo = self.no.termo;
        let lider = self.id;
        let next = self.proximo_indice.get(peer).copied().unwrap_or(1).max(1);
        let ultimo_snap = self
            .snapshot
            .as_ref()
            .map(|snap| snap.ultimo_indice)
            .unwrap_or(0);
        if next <= ultimo_snap
            && let Some(snapshot) = self.snapshot.clone()
        {
            let sufixo: Vec<Entrada> = self
                .no
                .log
                .entradas
                .iter()
                .filter(|e| e.indice > snapshot.ultimo_indice)
                .cloned()
                .collect();
            return Some(MensagemRaft::InstallSnapshot {
                termo,
                lider,
                snapshot,
                sufixo,
                commit: self.no.log.commit_index,
            });
        }
        let prev = next - 1;
        let prev_termo = if prev == 0 {
            0
        } else if let Some(entrada) = self.no.log.entrada(prev) {
            entrada.termo
        } else {
            self.snapshot
                .as_ref()
                .filter(|snap| snap.ultimo_indice == prev)
                .map(|snap| snap.ultimo_termo)
                .unwrap_or(0)
        };
        let entradas: Vec<Entrada> = self
            .no
            .log
            .entradas
            .iter()
            .filter(|e| e.indice >= next)
            .cloned()
            .collect();
        Some(MensagemRaft::AppendEntries {
            termo,
            lider,
            prev_indice: prev,
            prev_termo,
            entradas,
            commit: self.no.log.commit_index,
        })
    }

    fn enviar_para_todos(&mut self) -> Resultado {
        let mut resultado = Resultado::default();
        for peer in 0..self.total {
            if peer == self.id {
                continue;
            }
            if let Some(mensagem) = self.enviar_append(peer) {
                resultado.enviar(peer, mensagem);
            }
        }
        resultado
    }

    fn tornar_lider(&mut self, agora_ms: u64) -> Resultado {
        self.no.estado = Estado::Lider;
        self.lider = Some(self.id);
        let ultimo = self.no.log.ultimo_indice();
        for peer in 0..self.total {
            self.proximo_indice[peer] = ultimo + 1;
            self.match_index[peer] = if peer == self.id { ultimo } else { 0 };
        }
        self.ultimo_contato_ms = agora_ms;
        self.enviar_para_todos()
    }

    /// Inicia uma eleição e devolve as mensagens `RequestVote`.
    pub fn iniciar_eleicao(&mut self, agora_ms: u64) -> Resultado {
        if self.particionados.get(self.id).copied().unwrap_or(false) {
            return Resultado::default();
        }
        self.no.termo += 1;
        self.no.estado = Estado::Candidato;
        self.no.votou_para = Some(self.id);
        self.lider = None;
        self.votos_recebidos.clear();
        self.votos_recebidos.insert(self.id);
        self.ultimo_contato_ms = agora_ms;
        let termo = self.no.termo;
        let ultimo_indice = self.no.log.ultimo_indice();
        let ultimo_termo = self.no.log.ultimo_termo();
        let mut resultado = Resultado::default();
        for peer in 0..self.total {
            if peer == self.id || self.particionados.get(peer).copied().unwrap_or(true) {
                continue;
            }
            resultado.enviar(
                peer,
                MensagemRaft::RequestVote {
                    termo,
                    candidato: self.id,
                    ultimo_indice,
                    ultimo_termo,
                },
            );
        }
        resultado
    }

    /// Processa um evento de relógio: batimento do líder ou timeout de eleição.
    pub fn tick(&mut self, agora_ms: u64) -> Resultado {
        match self.no.estado {
            Estado::Lider => self.enviar_para_todos(),
            Estado::Seguidor | Estado::Candidato => {
                if agora_ms.saturating_sub(self.ultimo_contato_ms) >= self.eleicao_timeout_ms {
                    self.iniciar_eleicao(agora_ms)
                } else {
                    Resultado::default()
                }
            }
        }
    }

    /// Propõe um comando no líder.
    ///
    /// # Errors
    ///
    /// Devolve `NaoELider` se este nó não for o líder atual.
    pub fn propor(
        &mut self,
        comando: Comando,
        agora_ms: u64,
    ) -> Result<(u64, Resultado), ErroRaft> {
        if self.no.estado != Estado::Lider {
            return Err(ErroRaft::NaoELider);
        }
        let termo = self.no.termo;
        let indice = self.no.log.anexar(comando, termo);
        self.match_index[self.id] = indice;
        self.ultimo_contato_ms = agora_ms;
        let mut resultado = self.enviar_para_todos();
        resultado.efeitos.extend(self.aplicar_pendentes());
        Ok((indice, resultado))
    }

    /// Recebe uma mensagem de outro nó e devolve o que enviar e aplicar.
    pub fn receber(&mut self, origem: usize, mensagem: MensagemRaft, agora_ms: u64) -> Resultado {
        let mut resultado = Resultado::default();
        match mensagem {
            MensagemRaft::RequestVote {
                termo,
                candidato,
                ultimo_indice,
                ultimo_termo,
            } => {
                if termo < self.no.termo {
                    resultado.enviar(
                        origem,
                        MensagemRaft::RequestVoteResposta {
                            termo: self.no.termo,
                            concedido: false,
                        },
                    );
                    return resultado;
                }
                if termo > self.no.termo {
                    self.virar_seguidor(termo, None);
                }
                let pode_votar =
                    self.no.votou_para.is_none() || self.no.votou_para == Some(candidato);
                let concedido = pode_votar && self.atualizado(ultimo_termo, ultimo_indice);
                if concedido {
                    self.no.votou_para = Some(candidato);
                    self.ultimo_contato_ms = agora_ms;
                }
                resultado.enviar(
                    origem,
                    MensagemRaft::RequestVoteResposta {
                        termo: self.no.termo,
                        concedido,
                    },
                );
            }
            MensagemRaft::RequestVoteResposta { termo, concedido } => {
                if termo > self.no.termo {
                    self.virar_seguidor(termo, None);
                    return resultado;
                }
                if self.no.estado == Estado::Candidato && termo == self.no.termo && concedido {
                    self.votos_recebidos.insert(origem);
                    if self.votos_recebidos.len() >= self.quorum() {
                        let mut eleicao = self.tornar_lider(agora_ms);
                        resultado.estender(std::mem::take(&mut eleicao));
                    }
                }
            }
            MensagemRaft::AppendEntries {
                termo,
                lider,
                prev_indice,
                prev_termo,
                entradas,
                commit,
            } => {
                if termo < self.no.termo {
                    resultado.enviar(
                        origem,
                        MensagemRaft::AppendEntriesResposta {
                            termo: self.no.termo,
                            sucesso: false,
                            match_index: 0,
                            conflito_indice: self.no.log.ultimo_indice() + 1,
                        },
                    );
                    return resultado;
                }
                if termo > self.no.termo || self.no.estado != Estado::Seguidor {
                    self.virar_seguidor(termo, Some(lider));
                } else {
                    self.lider = Some(lider);
                }
                self.ultimo_contato_ms = agora_ms;
                let prev_ok = if prev_indice == 0 {
                    true
                } else if let Some(entrada) = self.no.log.entrada(prev_indice) {
                    entrada.termo == prev_termo
                } else {
                    self.snapshot.as_ref().is_some_and(|snap| {
                        snap.ultimo_indice == prev_indice && snap.ultimo_termo == prev_termo
                    })
                };
                if !prev_ok {
                    let conflito = prev_indice.saturating_add(1);
                    resultado.enviar(
                        origem,
                        MensagemRaft::AppendEntriesResposta {
                            termo: self.no.termo,
                            sucesso: false,
                            match_index: 0,
                            conflito_indice: conflito,
                        },
                    );
                    return resultado;
                }
                for (indice, entrada) in (prev_indice + 1..).zip(entradas) {
                    if entrada.indice != indice {
                        break;
                    }
                    let conflita = self
                        .no
                        .log
                        .entrada(indice)
                        .is_some_and(|existente| existente.termo != entrada.termo);
                    if conflita {
                        self.no.log.truncar_desde(indice);
                    }
                    if self.no.log.entrada(indice).is_none() {
                        self.no.log.entradas.push(entrada);
                    }
                }
                let novo_commit = commit.min(self.no.log.ultimo_indice());
                if novo_commit > self.no.log.commit_index {
                    self.no.log.commit_index = novo_commit;
                }
                resultado.efeitos.extend(self.aplicar_pendentes());
                resultado.enviar(
                    origem,
                    MensagemRaft::AppendEntriesResposta {
                        termo: self.no.termo,
                        sucesso: true,
                        match_index: self.no.log.ultimo_indice(),
                        conflito_indice: 0,
                    },
                );
            }
            MensagemRaft::AppendEntriesResposta {
                termo,
                sucesso,
                match_index,
                conflito_indice,
            } => {
                if termo > self.no.termo {
                    self.virar_seguidor(termo, None);
                    return resultado;
                }
                if self.no.estado != Estado::Lider || termo != self.no.termo {
                    return resultado;
                }
                if sucesso {
                    self.match_index[origem] = self
                        .match_index
                        .get(origem)
                        .copied()
                        .unwrap_or(0)
                        .max(match_index);
                    self.proximo_indice[origem] = match_index + 1;
                    let mut escolhido = self.no.log.commit_index;
                    for indice in (self.no.log.commit_index + 1)..=self.no.log.ultimo_indice() {
                        let confirmacoes = self
                            .match_index
                            .iter()
                            .filter(|match_idx| **match_idx >= indice)
                            .count();
                        let termo_ok = self
                            .no
                            .log
                            .entrada(indice)
                            .is_some_and(|entrada| entrada.termo == self.no.termo);
                        if confirmacoes >= self.quorum() && termo_ok {
                            escolhido = indice;
                        }
                    }
                    if escolhido > self.no.log.commit_index {
                        self.no.log.commit_index = escolhido;
                        resultado.efeitos.extend(self.aplicar_pendentes());
                        resultado.estender(self.enviar_para_todos());
                    }
                } else {
                    let atual = self.proximo_indice.get(origem).copied().unwrap_or(1);
                    let novo = conflito_indice.max(1).min(atual.saturating_sub(1));
                    self.proximo_indice[origem] = novo.max(1);
                    if let Some(mensagem) = self.enviar_append(origem) {
                        resultado.enviar(origem, mensagem);
                    }
                }
            }
            MensagemRaft::InstallSnapshot {
                termo,
                lider,
                snapshot,
                sufixo,
                commit,
            } => {
                if termo < self.no.termo {
                    resultado.enviar(
                        origem,
                        MensagemRaft::InstallSnapshotResposta {
                            termo: self.no.termo,
                            sucesso: false,
                            match_index: 0,
                        },
                    );
                    return resultado;
                }
                self.virar_seguidor(termo, Some(lider));
                self.ultimo_contato_ms = agora_ms;
                let sucesso =
                    instalar_snapshot(&mut self.no, snapshot.clone(), sufixo, commit).is_ok();
                if sucesso {
                    let indice_snapshot = snapshot.ultimo_indice;
                    self.snapshot = Some(snapshot.clone());
                    self.no.log.commit_index = commit.min(self.no.log.ultimo_indice());
                    let sufixo_confirmado: Vec<Entrada> = self
                        .no
                        .log
                        .entradas
                        .iter()
                        .filter(|e| {
                            e.indice > indice_snapshot && e.indice <= self.no.log.commit_index
                        })
                        .cloned()
                        .collect();
                    resultado
                        .efeitos
                        .push(EfeitoAplicacao::InstalarSnapshot(snapshot));
                    for entrada in sufixo_confirmado {
                        resultado.efeitos.push(EfeitoAplicacao::Aplicar(entrada));
                    }
                }
                resultado.enviar(
                    origem,
                    MensagemRaft::InstallSnapshotResposta {
                        termo: self.no.termo,
                        sucesso,
                        match_index: self.no.log.ultimo_indice(),
                    },
                );
            }
            MensagemRaft::InstallSnapshotResposta {
                termo,
                sucesso,
                match_index,
            } => {
                if termo > self.no.termo {
                    self.virar_seguidor(termo, None);
                    return resultado;
                }
                if self.no.estado != Estado::Lider || termo != self.no.termo {
                    return resultado;
                }
                if sucesso {
                    self.match_index[origem] = self
                        .match_index
                        .get(origem)
                        .copied()
                        .unwrap_or(0)
                        .max(match_index);
                    self.proximo_indice[origem] = match_index + 1;
                } else {
                    let atual = self.proximo_indice.get(origem).copied().unwrap_or(1);
                    self.proximo_indice[origem] = atual.saturating_sub(1).max(1);
                }
            }
        }
        resultado
    }
}

// --- Serialização binária ---------------------------------------------------

fn escrever_u64(out: &mut Vec<u8>, valor: u64) {
    out.extend_from_slice(&valor.to_be_bytes());
}

fn escrever_texto(out: &mut Vec<u8>, texto: &str) {
    escrever_u64(out, texto.len() as u64);
    out.extend_from_slice(texto.as_bytes());
}

fn ler_u64(bytes: &[u8], pos: &mut usize) -> Result<u64, String> {
    let fim = pos
        .checked_add(8)
        .ok_or_else(|| "posicao estourou".to_owned())?;
    let fatia = bytes
        .get(*pos..fim)
        .ok_or_else(|| "bytes insuficientes".to_owned())?;
    *pos = fim;
    Ok(u64::from_be_bytes(fatia.try_into().expect("8 bytes")))
}

fn ler_texto(bytes: &[u8], pos: &mut usize) -> Result<String, String> {
    let tamanho = ler_u64(bytes, pos)? as usize;
    let fim = pos
        .checked_add(tamanho)
        .ok_or_else(|| "tamanho do texto estourou".to_owned())?;
    let fatia = bytes
        .get(*pos..fim)
        .ok_or_else(|| "texto truncado".to_owned())?;
    *pos = fim;
    String::from_utf8(fatia.to_vec()).map_err(|_| "texto nao e UTF-8".to_owned())
}

fn escrever_comando(out: &mut Vec<u8>, comando: &Comando) {
    match comando {
        Comando::Inserir { chave, valor } => {
            out.push(1);
            escrever_texto(out, chave);
            escrever_texto(out, valor);
        }
        Comando::Remover { chave } => {
            out.push(2);
            escrever_texto(out, chave);
        }
    }
}

fn ler_comando(bytes: &[u8], pos: &mut usize) -> Result<Comando, String> {
    let tipo = *bytes
        .get(*pos)
        .ok_or_else(|| "comando truncado".to_owned())?;
    *pos += 1;
    match tipo {
        1 => {
            let chave = ler_texto(bytes, pos)?;
            let valor = ler_texto(bytes, pos)?;
            Ok(Comando::Inserir { chave, valor })
        }
        2 => Ok(Comando::Remover {
            chave: ler_texto(bytes, pos)?,
        }),
        _ => Err("tipo de comando desconhecido".to_owned()),
    }
}

/// Codifica um comando para uso no diário do Raft.
#[must_use]
pub fn codificar_comando(comando: &Comando) -> Vec<u8> {
    let mut out = Vec::new();
    escrever_comando(&mut out, comando);
    out
}

/// Decodifica um comando do diário do Raft.
///
/// # Errors
///
/// Devolve erro para bytes truncados ou tipo desconhecido.
pub fn decodificar_comando(bytes: &[u8]) -> Result<Comando, String> {
    let mut pos = 0usize;
    let comando = ler_comando(bytes, &mut pos)?;
    if pos != bytes.len() {
        return Err("bytes sobrando no comando".to_owned());
    }
    Ok(comando)
}

fn escrever_entrada(out: &mut Vec<u8>, entrada: &Entrada) {
    escrever_u64(out, entrada.indice);
    escrever_u64(out, entrada.termo);
    escrever_comando(out, &entrada.comando);
}

fn ler_entrada(bytes: &[u8], pos: &mut usize) -> Result<Entrada, String> {
    let indice = ler_u64(bytes, pos)?;
    let termo = ler_u64(bytes, pos)?;
    let comando = ler_comando(bytes, pos)?;
    Ok(Entrada {
        indice,
        termo,
        comando,
    })
}

/// Codifica um snapshot em formato binário big-endian.
#[must_use]
pub fn codificar_snapshot(snapshot: &Snapshot) -> Vec<u8> {
    let mut out = Vec::new();
    escrever_u64(&mut out, snapshot.ultimo_indice);
    escrever_u64(&mut out, snapshot.ultimo_termo);
    escrever_u64(&mut out, snapshot.checksum);
    escrever_u64(&mut out, snapshot.estado.len() as u64);
    for (chave, valor) in &snapshot.estado {
        escrever_texto(&mut out, chave);
        escrever_texto(&mut out, valor);
    }
    out
}

/// Decodifica um snapshot binário.
///
/// # Errors
///
/// Devolve erro para bytes truncados ou contagem inválida.
pub fn decodificar_snapshot(bytes: &[u8]) -> Result<Snapshot, String> {
    let mut pos = 0usize;
    let ultimo_indice = ler_u64(bytes, &mut pos)?;
    let ultimo_termo = ler_u64(bytes, &mut pos)?;
    let checksum = ler_u64(bytes, &mut pos)?;
    let quantidade = ler_u64(bytes, &mut pos)? as usize;
    let mut estado = BTreeMap::new();
    for _ in 0..quantidade {
        estado.insert(ler_texto(bytes, &mut pos)?, ler_texto(bytes, &mut pos)?);
    }
    if pos != bytes.len() {
        return Err("bytes sobrando no snapshot".to_owned());
    }
    Ok(Snapshot {
        ultimo_indice,
        ultimo_termo,
        estado,
        checksum,
    })
}

/// Codifica uma mensagem de consenso.
#[must_use]
pub fn codificar_mensagem(mensagem: &MensagemRaft) -> Vec<u8> {
    let mut out = Vec::new();
    match mensagem {
        MensagemRaft::RequestVote {
            termo,
            candidato,
            ultimo_indice,
            ultimo_termo,
        } => {
            out.push(1);
            escrever_u64(&mut out, *termo);
            escrever_u64(&mut out, *candidato as u64);
            escrever_u64(&mut out, *ultimo_indice);
            escrever_u64(&mut out, *ultimo_termo);
        }
        MensagemRaft::RequestVoteResposta { termo, concedido } => {
            out.push(2);
            escrever_u64(&mut out, *termo);
            out.push(u8::from(*concedido));
        }
        MensagemRaft::AppendEntries {
            termo,
            lider,
            prev_indice,
            prev_termo,
            entradas,
            commit,
        } => {
            out.push(3);
            escrever_u64(&mut out, *termo);
            escrever_u64(&mut out, *lider as u64);
            escrever_u64(&mut out, *prev_indice);
            escrever_u64(&mut out, *prev_termo);
            escrever_u64(&mut out, *commit);
            escrever_u64(&mut out, entradas.len() as u64);
            for entrada in entradas {
                escrever_entrada(&mut out, entrada);
            }
        }
        MensagemRaft::AppendEntriesResposta {
            termo,
            sucesso,
            match_index,
            conflito_indice,
        } => {
            out.push(4);
            escrever_u64(&mut out, *termo);
            out.push(u8::from(*sucesso));
            escrever_u64(&mut out, *match_index);
            escrever_u64(&mut out, *conflito_indice);
        }
        MensagemRaft::InstallSnapshot {
            termo,
            lider,
            snapshot,
            sufixo,
            commit,
        } => {
            out.push(5);
            escrever_u64(&mut out, *termo);
            escrever_u64(&mut out, *lider as u64);
            escrever_u64(&mut out, *commit);
            let snap = codificar_snapshot(snapshot);
            escrever_u64(&mut out, snap.len() as u64);
            out.extend_from_slice(&snap);
            escrever_u64(&mut out, sufixo.len() as u64);
            for entrada in sufixo {
                escrever_entrada(&mut out, entrada);
            }
        }
        MensagemRaft::InstallSnapshotResposta {
            termo,
            sucesso,
            match_index,
        } => {
            out.push(6);
            escrever_u64(&mut out, *termo);
            out.push(u8::from(*sucesso));
            escrever_u64(&mut out, *match_index);
        }
    }
    out
}

/// Decodifica uma mensagem de consenso.
///
/// # Errors
///
/// Devolve erro para tipo desconhecido, bytes truncados ou sobra.
pub fn decodificar_mensagem(bytes: &[u8]) -> Result<MensagemRaft, String> {
    let mut pos = 0usize;
    let tipo = *bytes.first().ok_or_else(|| "mensagem vazia".to_owned())?;
    pos += 1;
    let mensagem = match tipo {
        1 => MensagemRaft::RequestVote {
            termo: ler_u64(bytes, &mut pos)?,
            candidato: ler_u64(bytes, &mut pos)? as usize,
            ultimo_indice: ler_u64(bytes, &mut pos)?,
            ultimo_termo: ler_u64(bytes, &mut pos)?,
        },
        2 => {
            let termo = ler_u64(bytes, &mut pos)?;
            let concedido = *bytes
                .get(pos)
                .ok_or_else(|| "resposta truncada".to_owned())?
                != 0;
            pos += 1;
            MensagemRaft::RequestVoteResposta { termo, concedido }
        }
        3 => {
            let termo = ler_u64(bytes, &mut pos)?;
            let lider = ler_u64(bytes, &mut pos)? as usize;
            let prev_indice = ler_u64(bytes, &mut pos)?;
            let prev_termo = ler_u64(bytes, &mut pos)?;
            let commit = ler_u64(bytes, &mut pos)?;
            let quantidade = ler_u64(bytes, &mut pos)? as usize;
            let mut entradas = Vec::with_capacity(quantidade.min(4096));
            for _ in 0..quantidade {
                entradas.push(ler_entrada(bytes, &mut pos)?);
            }
            MensagemRaft::AppendEntries {
                termo,
                lider,
                prev_indice,
                prev_termo,
                entradas,
                commit,
            }
        }
        4 => {
            let termo = ler_u64(bytes, &mut pos)?;
            let sucesso = bytes.get(pos).copied().unwrap_or(0) != 0;
            pos += 1;
            let match_index = ler_u64(bytes, &mut pos)?;
            let conflito_indice = ler_u64(bytes, &mut pos)?;
            MensagemRaft::AppendEntriesResposta {
                termo,
                sucesso,
                match_index,
                conflito_indice,
            }
        }
        5 => {
            let termo = ler_u64(bytes, &mut pos)?;
            let lider = ler_u64(bytes, &mut pos)? as usize;
            let commit = ler_u64(bytes, &mut pos)?;
            let tam_snap = ler_u64(bytes, &mut pos)? as usize;
            let fim_snap = pos
                .checked_add(tam_snap)
                .ok_or_else(|| "snapshot estourou".to_owned())?;
            let snap_bytes = bytes
                .get(pos..fim_snap)
                .ok_or_else(|| "snapshot truncado".to_owned())?;
            pos = fim_snap;
            let snapshot = decodificar_snapshot(snap_bytes)?;
            let quantidade = ler_u64(bytes, &mut pos)? as usize;
            let mut sufixo = Vec::with_capacity(quantidade.min(4096));
            for _ in 0..quantidade {
                sufixo.push(ler_entrada(bytes, &mut pos)?);
            }
            MensagemRaft::InstallSnapshot {
                termo,
                lider,
                snapshot,
                sufixo,
                commit,
            }
        }
        6 => {
            let termo = ler_u64(bytes, &mut pos)?;
            let sucesso = bytes.get(pos).copied().unwrap_or(0) != 0;
            pos += 1;
            let match_index = ler_u64(bytes, &mut pos)?;
            MensagemRaft::InstallSnapshotResposta {
                termo,
                sucesso,
                match_index,
            }
        }
        _ => return Err("tipo de mensagem desconhecido".to_owned()),
    };
    if pos != bytes.len() {
        return Err("bytes sobrando na mensagem".to_owned());
    }
    Ok(mensagem)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::VecDeque;

    fn despachar(
        nos: &mut [NoDistribuido],
        fila: &mut VecDeque<(usize, usize, MensagemRaft)>,
        agora: u64,
    ) {
        while let Some((origem, destino, msg)) = fila.pop_front() {
            let resultado = nos[destino].receber(origem, msg, agora);
            for (para, resposta) in resultado.enviar {
                fila.push_back((destino, para, resposta));
            }
        }
    }

    fn eleger(nos: &mut [NoDistribuido], agora: u64) -> usize {
        let mut fila = VecDeque::new();
        let resultado = nos[0].iniciar_eleicao(agora);
        for (destino, msg) in resultado.enviar {
            fila.push_back((0, destino, msg));
        }
        despachar(nos, &mut fila, agora);
        nos.iter()
            .position(|no| no.no.estado == Estado::Lider)
            .expect("lider")
    }

    #[test]
    fn consenso_por_no_elege_lider_e_replica() {
        let mut nos: Vec<NoDistribuido> = (0..3).map(|id| NoDistribuido::novo(id, 3)).collect();
        let lider = eleger(&mut nos, 1);

        let (indice, resultado) = nos[lider]
            .propor(
                Comando::Inserir {
                    chave: "sku-1".to_owned(),
                    valor: "abc".to_owned(),
                },
                2,
            )
            .unwrap();
        assert_eq!(indice, 1);
        let mut fila: VecDeque<_> = resultado
            .enviar
            .into_iter()
            .map(|(d, m)| (lider, d, m))
            .collect();
        despachar(&mut nos, &mut fila, 2);
        // O líder confirma quando recebe as respostas; o laço acima já fez isso.
        assert!(nos[lider].no.log.commit_index >= 1);
        for no in &nos {
            assert_eq!(
                no.no.estado_maquina.get("sku-1").map(String::as_str),
                Some("abc")
            );
        }
        // Um novo comando de remoção percorre o mesmo caminho.
        let (_, resultado) = nos[lider]
            .propor(
                Comando::Remover {
                    chave: "sku-1".to_owned(),
                },
                3,
            )
            .unwrap();
        let mut fila: VecDeque<_> = resultado
            .enviar
            .into_iter()
            .map(|(d, m)| (lider, d, m))
            .collect();
        despachar(&mut nos, &mut fila, 3);
        for no in &nos {
            assert!(!no.no.estado_maquina.contains_key("sku-1"));
        }
    }

    #[test]
    fn rede_simulada_do_dist_transporta_votos() {
        use armazem_dist::rede::RedeSimulada;

        let mut nos = [NoDistribuido::novo(0, 2), NoDistribuido::novo(1, 2)];
        let mut rede = RedeSimulada::nova();
        let resultado = nos[0].iniciar_eleicao(1);
        for (destino, msg) in resultado.enviar {
            rede.enviar(0, destino, codificar_mensagem(&msg));
        }
        rede.avancar(10);
        let envelopes = rede.entregar_proximas();
        assert_eq!(envelopes.len(), 1);
        let envelope = &envelopes[0];
        let msg = decodificar_mensagem(&envelope.payload).unwrap();
        let resposta = nos[envelope.para].receber(envelope.de, msg, 11);
        for (destino, reply) in resposta.enviar {
            rede.enviar(envelope.para, destino, codificar_mensagem(&reply));
        }
        rede.avancar(10);
        for envelope in rede.entregar_proximas() {
            let reply = decodificar_mensagem(&envelope.payload).unwrap();
            let _ = nos[envelope.para].receber(envelope.de, reply, 21);
        }
        assert_eq!(nos[0].no.estado, Estado::Lider);
    }

    #[test]
    fn mensagem_ida_e_volta() {
        let msg = MensagemRaft::AppendEntries {
            termo: 2,
            lider: 1,
            prev_indice: 3,
            prev_termo: 1,
            entradas: vec![Entrada {
                indice: 4,
                termo: 2,
                comando: Comando::Remover {
                    chave: "sku-1".to_owned(),
                },
            }],
            commit: 3,
        };
        let bytes = codificar_mensagem(&msg);
        assert_eq!(decodificar_mensagem(&bytes).unwrap(), msg);
    }
}
