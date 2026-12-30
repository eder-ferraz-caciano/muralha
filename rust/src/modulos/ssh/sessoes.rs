//! Sessões abertas no PC (pelo systemd-logind, D-Bus do sistema): quem entrou pelo SSH
//! agora. Só leitura, sem root.

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::OwnedObjectPath;

// #region Tipos
/// Uma sessão aberta.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Sessao {
    pub id: String,
    pub usuario: String,
    /// De onde veio (endereço), se for remota.
    pub origem: String,
    /// Serviço que abriu a sessão (sshd, gdm-password...).
    pub servico: String,
    pub remota: bool,
}
// #endregion

// #region Leitura
// As sessões do logind (erros viram texto)
pub fn ler() -> Result<Vec<Sessao>, String> {
    let conexao = Connection::system().map_err(|x| format!("Sem o D-Bus do sistema: {x}"))?;
    let gerente = Proxy::new(&conexao, "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager")
        .map_err(|x| x.to_string())?;
    let lista: Vec<(String, u32, String, String, OwnedObjectPath)> =
        gerente.call("ListSessions", &()).map_err(|x| format!("O logind não respondeu: {x}"))?;
    let mut v = Vec::new();
    for (id, _uid, usuario, _assento, caminho) in lista {
        let Ok(s) = Proxy::new(&conexao, "org.freedesktop.login1", caminho.as_str(), "org.freedesktop.login1.Session") else {
            continue;
        };
        let remota: bool = s.get_property("Remote").unwrap_or(false);
        let origem: String = s.get_property("RemoteHost").unwrap_or_default();
        let servico: String = s.get_property("Service").unwrap_or_default();
        v.push(Sessao { id, usuario, origem, servico, remota });
    }
    Ok(v)
}

// Só as que vieram pelo SSH (ou de outra máquina)
pub fn remotas() -> Result<Vec<Sessao>, String> {
    Ok(ler()?.into_iter().filter(|s| s.remota || s.servico == "sshd").collect())
}

// A simulação: uma sessão local e nenhuma pelo SSH (o sshd está desligado no exemplo)
pub fn exemplo() -> Vec<Sessao> {
    vec![Sessao { id: "2".into(), usuario: "usuario".into(), origem: String::new(), servico: "gdm-password".into(), remota: false }]
}
// #endregion
