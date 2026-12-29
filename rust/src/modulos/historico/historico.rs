//! Histórico das mudanças que o próprio Muralha fez, com o desfazer. Fica num JSON em
//! `~/.local/share/muralha/historico.json`, com permissão só do dono (0600).

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::modulos::mudancas::mudanca::{Mudanca, inverso_do_lote};

// #region Tipos
/// Um registro: o lote aplicado de uma vez.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registro {
    pub id: u64,
    pub quando: String,
    pub titulo: String,
    pub mudancas: Vec<Mudanca>,
    /// Origem: o id do registro que este desfez.
    pub desfaz: Option<u64>,
    /// Já foi desfeito por outro registro.
    pub desfeito: bool,
    /// Onde valeu: "simulação" ou "firewalld".
    pub origem: String,
}

impl Registro {
    // O lote que desfaz este (None se já desfeito ou sem inverso)
    pub fn desfazer(&self) -> Option<Vec<Mudanca>> {
        if self.desfeito {
            return None;
        }
        inverso_do_lote(&self.mudancas)
    }
}
// #endregion

// #region Pasta
/// Pasta trocada pelos testes (nunca a do usuário).
static PASTA: Mutex<Option<PathBuf>> = Mutex::new(None);

// Usa outra pasta para o histórico (testes, fotos)
pub fn usar_pasta(pasta: PathBuf) {
    if let Ok(mut p) = PASTA.lock() {
        *p = Some(pasta);
    }
}

// A pasta do histórico: a dos testes, ou ~/.local/share/muralha
fn pasta() -> PathBuf {
    if let Some(p) = PASTA.lock().ok().and_then(|p| p.clone()) {
        return p;
    }
    if let Some(p) = std::env::var_os("MURALHA_DADOS").map(PathBuf::from).filter(|p| p.is_absolute()) {
        return p;
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("muralha")
}

// O arquivo do histórico: o da simulação é outro, para nunca desfazer no firewall real o
// que foi feito de mentira
pub fn arquivo() -> PathBuf {
    if crate::compartilhado::conexao::simulacao_ativa() {
        pasta().join("historico-simulacao.json")
    } else {
        pasta().join("historico.json")
    }
}
// #endregion

// #region Leitura
// Todos os registros, do mais novo ao mais velho (arquivo ausente: vazio)
pub fn listar() -> Result<Vec<Registro>, String> {
    let caminho = arquivo();
    let texto = match std::fs::read_to_string(&caminho) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("Não consegui ler o histórico: {e}")),
    };
    let mut lista: Vec<Registro> = serde_json::from_str(&texto)
        .map_err(|e| format!("O histórico em {} está corrompido: {e}", caminho.display()))?;
    lista.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(lista)
}
// #endregion

// #region Escrita
// Grava a lista inteira (arquivo temporário + rename, permissão 0600)
fn gravar(lista: &[Registro]) -> Result<(), String> {
    let pasta = pasta();
    std::fs::create_dir_all(&pasta)
        .map_err(|e| format!("Não consegui criar {}: {e}", pasta.display()))?;
    let temporario = arquivo().with_extension("json.tmp");
    let texto = serde_json::to_string_pretty(lista).map_err(|e| e.to_string())?;
    std::fs::write(&temporario, texto)
        .map_err(|e| format!("Não consegui gravar o histórico: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&temporario, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(&temporario, arquivo())
        .map_err(|e| format!("Não consegui gravar o histórico: {e}"))
}

// Anota um lote aplicado; se ele desfez outro, marca o outro como desfeito
pub fn registrar(
    titulo: &str,
    mudancas: &[Mudanca],
    desfaz: Option<u64>,
    origem: &str,
) -> Result<Registro, String> {
    let mut lista = listar()?;
    let id = lista.iter().map(|r| r.id).max().unwrap_or(0) + 1;
    if let Some(alvo) = desfaz
        && let Some(r) = lista.iter_mut().find(|r| r.id == alvo)
    {
        r.desfeito = true;
    }
    let registro = Registro {
        id,
        quando: chrono::Local::now().format("%d/%m/%Y %H:%M:%S").to_string(),
        titulo: titulo.into(),
        mudancas: mudancas.to_vec(),
        desfaz,
        desfeito: false,
        origem: origem.into(),
    };
    lista.push(registro.clone());
    lista.sort_by_key(|r| r.id);
    gravar(&lista)?;
    Ok(registro)
}
// #endregion
