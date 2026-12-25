//! ClamAV sob demanda: só usa se já estiver instalado. O app nunca instala nada.

use super::modelo::{Aviso, Nivel};
use std::path::{Path, PathBuf};

// #region ClamAV
/// Como instalar (o usuário roda; o app só mostra).
pub const COMO_INSTALAR: &str = "sudo dnf install clamav clamav-update && sudo freshclam";

// Onde está o clamscan (se estiver)
pub fn instalado() -> Option<PathBuf> {
    ["/usr/bin/clamscan", "/usr/local/bin/clamscan"].iter().map(PathBuf::from).find(|p| p.is_file())
}

// Varre uma pasta com prioridade baixa; devolve os arquivos infectados
pub fn varrer(clamscan: &Path, pasta: &Path) -> Result<Vec<Aviso>, String> {
    let saida = std::process::Command::new("nice")
        .arg("-n")
        .arg("19")
        .arg(clamscan)
        .args(["-r", "--infected", "--no-summary", "--max-filesize=50M", "--max-scansize=200M", "--"])
        .arg(pasta)
        .output()
        .map_err(|e| format!("Não deu para rodar o ClamAV: {e}"))?;
    let erro = String::from_utf8_lossy(&saida.stderr);
    if erro.contains("No supported database") || erro.contains("cl_load") {
        return Err(format!("O ClamAV está instalado, mas sem a base de vírus. Rode no terminal: sudo freshclam"));
    }
    if saida.status.code() == Some(2) && saida.stdout.is_empty() {
        return Err(format!("O ClamAV deu erro: {}", erro.lines().next().unwrap_or("")));
    }
    Ok(interpretar(&String::from_utf8_lossy(&saida.stdout)))
}

// Lê as linhas "arquivo: Assinatura FOUND"
pub fn interpretar(texto: &str) -> Vec<Aviso> {
    texto
        .lines()
        .filter_map(|l| l.strip_suffix(" FOUND"))
        .filter_map(|l| l.rsplit_once(": "))
        .map(|(arquivo, assinatura)| {
            let nivel = if assinatura.starts_with("PUA.") || assinatura.contains("Heuristics") { Nivel::Medio } else { Nivel::Alto };
            Aviso::novo(nivel, "clamav", format!("O ClamAV reconheceu \"{assinatura}\""), arquivo, &format!("{arquivo}: {assinatura}"),
                "O arquivo bate com uma assinatura de programa malicioso conhecida. \"PUA\" é programa indesejado (adware, ferramenta de invasão), não necessariamente vírus.")
        })
        .collect()
}
// #endregion
