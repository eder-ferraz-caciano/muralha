//! Desativar um item que roda sozinho, sempre com desfazer. O real só mexe em arquivos do usuário
//! ou pede ao systemd pelo D-Bus (o polkit pede a senha); o que exige administrador em arquivo
//! vira um comando para o usuário rodar. O falso (simulação e testes) só anota.

use super::autoexec::{Categoria, Item};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

// #region Tipos
/// Como desfazer o que foi feito.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Desfazer {
    /// Renomear de volta.
    Renomear { de: String, para: String },
    /// Religar uma unit (usuario = sessão; senão, sistema).
    Unit { nome: String, usuario: bool },
    /// Tirar o comentário das linhas marcadas pelo Muralha.
    Descomentar { arquivo: String },
    /// Devolver a permissão.
    Permissao { arquivo: String, modo: u32 },
    /// Feito na simulação: nada a desfazer no PC.
    Simulado,
}

/// Um item desativado, para a lista "Desativados" com o botão Reativar.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Desativado {
    pub chave: String,
    pub item: Item,
    pub desfazer: Desfazer,
    pub quando: String,
}

/// Marca posta no começo das linhas comentadas.
pub const MARCA: &str = "# desativado pelo Muralha: ";

/// Quem desativa: o real ou o falso.
pub trait Desativador: Send + Sync {
    // Desativa e devolve como desfazer
    fn desativar(&self, item: &Item, linhas: &[String]) -> Result<Desfazer, String>;
    // Desfaz
    fn reativar(&self, d: &Desfazer) -> Result<(), String>;
}
// #endregion

// #region Falso
/// O falso: anota o que pediram, não toca no PC.
#[derive(Default)]
pub struct DesativadorFalso {
    pub feitos: Mutex<Vec<String>>,
}

impl Desativador for DesativadorFalso {
    // Só anota
    fn desativar(&self, item: &Item, _linhas: &[String]) -> Result<Desfazer, String> {
        if let Ok(mut f) = self.feitos.lock() {
            f.push(format!("desativar {}", item.caminho));
        }
        Ok(Desfazer::Simulado)
    }

    // Só anota
    fn reativar(&self, d: &Desfazer) -> Result<(), String> {
        if let Ok(mut f) = self.feitos.lock() {
            f.push(format!("reativar {d:?}"));
        }
        Ok(())
    }
}
// #endregion

// #region Real
/// O real: arquivos do usuário e systemd pelo D-Bus.
pub struct DesativadorReal;

// Build de desenvolvimento não escreve no PC de verdade
fn conferir_escrita() -> Result<(), String> {
    let var = crate::modulos::firewall::dbus::PERMITIR_ESCRITA;
    if cfg!(debug_assertions) && std::env::var(var).as_deref() != Ok("1") {
        return Err(format!("Build de desenvolvimento: desativar no PC real está bloqueado. Use MURALHA_SIMULACAO=1 (ou {var}=1 de propósito)."));
    }
    Ok(())
}

// O comando que o usuário roda como administrador (o app não roda sudo)
pub fn comando_admin(item: &Item) -> String {
    let arquivo = item.caminho.split('#').next().unwrap_or(&item.caminho);
    match item.categoria {
        Categoria::Repositorio if item.caminho.contains("flatpak") => format!("flatpak remote-delete {}", item.nome.trim_start_matches("flatpak: ")),
        _ => format!("sudo mv '{arquivo}' '{arquivo}.desativado-pelo-muralha'"),
    }
}

impl Desativador for DesativadorReal {
    // Desativa de verdade
    fn desativar(&self, item: &Item, linhas: &[String]) -> Result<Desfazer, String> {
        conferir_escrita()?;
        let arquivo = item.caminho.split('#').next().unwrap_or(&item.caminho).to_string();
        let home = std::env::var("HOME").unwrap_or_default();
        let do_usuario = !home.is_empty() && arquivo.starts_with(&home);
        match item.categoria {
            Categoria::SystemdUsuario | Categoria::SystemdSistema => {
                let usuario = item.categoria == Categoria::SystemdUsuario;
                unit(&item.nome, usuario, false)?;
                Ok(Desfazer::Unit { nome: item.nome.clone(), usuario })
            }
            Categoria::Autostart if do_usuario => {
                let para = format!("{arquivo}.desativado-pelo-muralha");
                std::fs::rename(&arquivo, &para).map_err(|e| format!("Não deu para renomear: {e}"))?;
                Ok(Desfazer::Renomear { de: para, para: arquivo })
            }
            Categoria::Shell | Categoria::ChaveSsh if do_usuario => {
                comentar(&arquivo, linhas)?;
                Ok(Desfazer::Descomentar { arquivo })
            }
            Categoria::ProgramaLocal if do_usuario => {
                use std::os::unix::fs::PermissionsExt;
                let modo = std::fs::metadata(&arquivo).map_err(|e| e.to_string())?.permissions().mode();
                std::fs::set_permissions(&arquivo, std::fs::Permissions::from_mode(modo & !0o111)).map_err(|e| e.to_string())?;
                Ok(Desfazer::Permissao { arquivo, modo })
            }
            Categoria::Repositorio if do_usuario => {
                let para = format!("{arquivo}.desativado-pelo-muralha");
                std::fs::rename(&arquivo, &para).map_err(|e| format!("Não deu para renomear: {e}"))?;
                Ok(Desfazer::Renomear { de: para, para: arquivo })
            }
            Categoria::ExtensaoVscode => Err("Desative pelo próprio VS Code: Extensões → engrenagem → Desativar (ou Desinstalar).".into()),
            _ => Err(format!("Precisa de administrador. Rode no terminal, se tiver certeza:\n{}", comando_admin(item))),
        }
    }

    // Desfaz de verdade
    fn reativar(&self, d: &Desfazer) -> Result<(), String> {
        conferir_escrita()?;
        match d {
            Desfazer::Renomear { de, para } => std::fs::rename(de, para).map_err(|e| e.to_string()),
            Desfazer::Unit { nome, usuario } => unit(nome, *usuario, true),
            Desfazer::Descomentar { arquivo } => descomentar(arquivo),
            Desfazer::Permissao { arquivo, modo } => {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(arquivo, std::fs::Permissions::from_mode(*modo)).map_err(|e| e.to_string())
            }
            Desfazer::Simulado => Ok(()),
        }
    }
}

// Liga ou desliga uma unit pelo D-Bus do systemd (sessão para as do usuário)
fn unit(nome: &str, usuario: bool, ligar: bool) -> Result<(), String> {
    use zbus::blocking::{Connection, Proxy};
    use zbus::proxy::MethodFlags;
    use zbus::zvariant::OwnedObjectPath;
    let con = if usuario { Connection::session() } else { Connection::system() }.map_err(|e| format!("Sem o D-Bus: {e}"))?;
    let g = Proxy::new(&con, "org.freedesktop.systemd1", "/org/freedesktop/systemd1", "org.freedesktop.systemd1.Manager").map_err(|e| e.to_string())?;
    let erro = |e: zbus::Error| format!("O systemd recusou: {e}");
    let auth = || MethodFlags::AllowInteractiveAuth.into();
    if ligar {
        g.call_with_flags::<_, _, (bool, Vec<(String, String, String)>)>("EnableUnitFiles", auth(), &(vec![nome], false, false)).map_err(erro)?;
        g.call_with_flags::<_, _, ()>("Reload", auth(), &()).map_err(erro)?;
    } else {
        g.call_with_flags::<_, _, OwnedObjectPath>("StopUnit", auth(), &(nome, "replace")).map_err(erro)?;
        g.call_with_flags::<_, _, Vec<(String, String, String)>>("DisableUnitFiles", auth(), &(vec![nome], false)).map_err(erro)?;
        g.call_with_flags::<_, _, ()>("Reload", auth(), &()).map_err(erro)?;
    }
    Ok(())
}

// Comenta as linhas (com a marca do Muralha, para desfazer)
pub fn comentar_texto(texto: &str, linhas: &[String]) -> String {
    let alvo: std::collections::HashSet<&str> = linhas.iter().map(|l| l.trim()).collect();
    let mut saida: Vec<String> = texto.lines().map(|l| if alvo.contains(l.trim()) && !l.trim().is_empty() { format!("{MARCA}{l}") } else { l.to_string() }).collect();
    if texto.ends_with('\n') {
        saida.push(String::new());
    }
    saida.join("\n")
}

// Tira a marca do Muralha
pub fn descomentar_texto(texto: &str) -> String {
    let mut saida: Vec<String> = texto.lines().map(|l| l.strip_prefix(MARCA).unwrap_or(l).to_string()).collect();
    if texto.ends_with('\n') {
        saida.push(String::new());
    }
    saida.join("\n")
}

// Comenta no arquivo
fn comentar(arquivo: &str, linhas: &[String]) -> Result<(), String> {
    let t = std::fs::read_to_string(arquivo).map_err(|e| e.to_string())?;
    std::fs::write(arquivo, comentar_texto(&t, linhas)).map_err(|e| e.to_string())
}

// Descomenta no arquivo
fn descomentar(arquivo: &str) -> Result<(), String> {
    let t = std::fs::read_to_string(arquivo).map_err(|e| e.to_string())?;
    std::fs::write(arquivo, descomentar_texto(&t)).map_err(|e| e.to_string())
}
// #endregion

// #region Lista de desativados
// Lê a lista
pub fn ler_lista() -> Vec<Desativado> {
    std::fs::read_to_string(super::config::arquivo("vigia-desativados.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

// Grava a lista
pub fn gravar_lista(l: &[Desativado]) -> Result<(), String> {
    super::config::gravar_json(&super::config::arquivo("vigia-desativados.json"), &l.to_vec())
}

// O desativador certo para agora (falso na simulação)
pub fn em_uso() -> Box<dyn Desativador> {
    if crate::compartilhado::conexao::simulacao_ativa() { Box::new(DesativadorFalso::default()) } else { Box::new(DesativadorReal) }
}

// #endregion
