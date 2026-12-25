//! Preferências e arquivos do Vigia (em ~/.local/share/muralha, só do dono).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

// #region Preferências
/// O que o usuário escolheu.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    /// Pastas vigiadas (cada repositório git dentro delas).
    pub pastas: Vec<String>,
    /// Consultas na internet (OSV e checksum do Gradle). Desligado até o usuário ligar.
    #[serde(default)]
    pub consultas_internet: bool,
    /// Intervalo da varredura automática, em minutos (0 = só quando pedir).
    #[serde(default = "intervalo_padrao")]
    pub intervalo_min: u32,
}

// 30 minutos entre varreduras automáticas
fn intervalo_padrao() -> u32 {
    30
}

impl Default for Config {
    // Padrão: ~/Documentos/GitHub, sem internet
    fn default() -> Self {
        Config { pastas: vec!["~/Documentos/GitHub".into()], consultas_internet: false, intervalo_min: intervalo_padrao() }
    }
}

// Troca "~" pela pasta pessoal
pub fn expandir(caminho: &str) -> PathBuf {
    match (caminho.strip_prefix("~"), std::env::var_os("HOME")) {
        (Some(resto), Some(h)) => PathBuf::from(h).join(resto.trim_start_matches('/')),
        _ => PathBuf::from(caminho),
    }
}

// Lê as preferências (ou o padrão)
pub fn ler() -> Config {
    std::fs::read_to_string(arquivo("vigia-config.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

// Grava as preferências
pub fn gravar(c: &Config) -> Result<(), String> {
    gravar_json(&arquivo("vigia-config.json"), c)
}
// #endregion

// #region Arquivos
// A pasta de dados: a dos testes (MURALHA_DADOS), ou ~/.local/share/muralha
pub fn pasta() -> PathBuf {
    if let Some(p) = std::env::var_os("MURALHA_DADOS").map(PathBuf::from).filter(|p| p.is_absolute()) {
        return p;
    }
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir)
        .join("muralha")
}

// Um arquivo do Vigia; na simulação, um nome separado para nunca misturar com o real
pub fn arquivo(nome: &str) -> PathBuf {
    let nome = if crate::compartilhado::conexao::simulacao_ativa() { nome.replace(".json", "-simulacao.json") } else { nome.to_string() };
    pasta().join(nome)
}

// Grava JSON com permissão só do dono (0600), trocando o arquivo de uma vez
pub fn gravar_json<T: Serialize>(caminho: &Path, valor: &T) -> Result<(), String> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    if let Some(p) = caminho.parent() {
        std::fs::create_dir_all(p).map_err(|e| format!("Não deu para criar {}: {e}", p.display()))?;
    }
    let texto = serde_json::to_string(valor).map_err(|e| e.to_string())?;
    let tmp = caminho.with_extension("tmp");
    let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp).map_err(|e| format!("Não deu para gravar: {e}"))?;
    f.write_all(texto.as_bytes()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, caminho).map_err(|e| e.to_string())
}
// #endregion
