//! Bloqueios: lê do journal do kernel as tentativas que o firewalld recusou (com LogDenied
//! ligado). Só leitura, com argumentos fixos (nenhum texto do usuário vai para o comando).

use std::process::Command;

// #region Tipos
/// Uma tentativa bloqueada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tentativa {
    pub quando: String,
    pub zona: String,
    pub acao: String,
    pub interface: String,
    pub origem: String,
    pub porta: String,
    pub protocolo: String,
}

/// Quantas linhas pedir ao journal.
pub const LIMITE: usize = 300;
// #endregion

// #region Leitura
// Roda o journalctl só do kernel, filtrando os prefixos de log do firewalld
pub fn ler() -> Result<Vec<Tentativa>, String> {
    let saida = Command::new("journalctl")
        .args([
            "--dmesg",
            // Só os últimos 7 dias: varrer o journal inteiro com --grep leva minutos
            "--since=-7d",
            "--no-pager",
            "--output=short-iso",
            "--lines",
            &LIMITE.to_string(),
            "--grep",
            "_(REJECT|DROP): ",
        ])
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| format!("Não consegui rodar o journalctl: {e}"))?;
    let texto = String::from_utf8_lossy(&saida.stdout);
    // Sem linhas, o journalctl sai com 1 ("-- No entries --"): não é erro
    if !saida.status.success() && !texto.contains("No entries") && texto.trim().is_empty() {
        let erro = String::from_utf8_lossy(&saida.stderr);
        if !erro.trim().is_empty() {
            return Err(format!("O journal recusou a leitura: {}", erro.trim()));
        }
    }
    let mut lista: Vec<Tentativa> = texto.lines().filter_map(interpretar).collect();
    lista.reverse();
    Ok(lista)
}
// #endregion

// #region Interpretação
// Uma linha do kernel: `2026-12-24T18:52:21-0300 host kernel: filter_IN_home_REJECT: IN=wlp... SRC=... DPT=22`
pub fn interpretar(linha: &str) -> Option<Tentativa> {
    let quando = linha.split_whitespace().next()?.replace('T', " ");
    let quando = quando.get(..19).unwrap_or(&quando).to_string();
    let (prefixo, resto) = linha
        .split_once(": IN=")
        .map(|(a, b)| (a, format!("IN={b}")))?;
    let marca = prefixo.rsplit(' ').next()?;
    let acao = if marca.ends_with("_REJECT") {
        "recusado"
    } else if marca.ends_with("_DROP") {
        "descartado"
    } else {
        return None;
    };
    let zona = marca
        .trim_end_matches("_REJECT")
        .trim_end_matches("_DROP")
        .split('_')
        .skip(2)
        .collect::<Vec<_>>()
        .join("_");
    let campo = |chave: &str| -> String {
        resto
            .split_whitespace()
            .find_map(|p| p.strip_prefix(chave))
            .unwrap_or("")
            .to_string()
    };
    Some(Tentativa {
        quando,
        zona,
        acao: acao.into(),
        interface: campo("IN="),
        origem: campo("SRC="),
        porta: campo("DPT="),
        protocolo: campo("PROTO=").to_lowercase(),
    })
}

// As origens que mais tentaram, com a contagem
pub fn por_origem(lista: &[Tentativa]) -> Vec<(String, usize)> {
    let mut contagem: Vec<(String, usize)> = Vec::new();
    for t in lista {
        match contagem.iter_mut().find(|(o, _)| *o == t.origem) {
            Some((_, n)) => *n += 1,
            None => contagem.push((t.origem.clone(), 1)),
        }
    }
    contagem.sort_by(|a, b| b.1.cmp(&a.1));
    contagem
}
// #endregion
