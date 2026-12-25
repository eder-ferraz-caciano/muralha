//! O sshd pelo systemd no D-Bus do sistema. Ler não pede nada; ligar e desligar passam
//! pelo polkit (`org.freedesktop.systemd1.manage-units` e `manage-unit-files`).

use zbus::blocking::{Connection, Proxy};
use zbus::proxy::MethodFlags;
use zbus::zvariant::OwnedObjectPath;

use super::modelo::EstadoSsh;

const SERVICO: &str = "org.freedesktop.systemd1";
const CAMINHO: &str = "/org/freedesktop/systemd1";
const I_GERENTE: &str = "org.freedesktop.systemd1.Manager";
const I_UNIT: &str = "org.freedesktop.systemd1.Unit";
/// A unit do servidor SSH no Fedora.
pub const UNIT: &str = "sshd.service";

// #region Leitura
// O estado do sshd; erros viram texto no próprio estado
pub fn ler() -> EstadoSsh {
    let mut e = EstadoSsh {
        escuta_22: escuta_na_porta(22),
        tem_chave: tem_chave(),
        config_legivel: std::fs::File::open("/etc/ssh/sshd_config").is_ok(),
        ..Default::default()
    };
    if let Err(erro) = ler_unit(&mut e) {
        e.erro = erro;
    }
    e
}

// ActiveState, UnitFileState e LoadState do sshd
fn ler_unit(e: &mut EstadoSsh) -> Result<(), String> {
    let (instalado, ativo, no_boot) = estado_da_unit(UNIT)?;
    e.instalado = instalado;
    e.ativo = ativo;
    e.no_boot = no_boot;
    Ok(())
}

// (instalada, ativa, liga no boot) de uma unit qualquer, só lendo
pub fn estado_da_unit(nome: &str) -> Result<(bool, bool, bool), String> {
    let conexao = Connection::system().map_err(|x| format!("Sem o D-Bus do sistema: {x}"))?;
    let gerente = Proxy::new(&conexao, SERVICO, CAMINHO, I_GERENTE).map_err(|x| x.to_string())?;
    let caminho: OwnedObjectPath = gerente
        .call("LoadUnit", &(nome,))
        .map_err(|x| format!("O systemd não respondeu: {x}"))?;
    let unit = Proxy::new(&conexao, SERVICO, caminho.as_str(), I_UNIT).map_err(|x| x.to_string())?;
    let carga: String = unit.get_property("LoadState").unwrap_or_default();
    let ativo: String = unit.get_property("ActiveState").unwrap_or_default();
    let arquivo: String = unit.get_property("UnitFileState").unwrap_or_default();
    Ok((carga == "loaded", ativo == "active" || ativo == "activating", arquivo == "enabled"))
}

// Alguma conexão TCP escutando na porta (/proc/net/tcp e tcp6, legíveis sem root)
pub fn escuta_na_porta(porta: u16) -> bool {
    ["/proc/net/tcp", "/proc/net/tcp6"]
        .iter()
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .any(|t| portas_escutando(&t).contains(&porta))
}

// As portas em LISTEN (estado 0A) de um /proc/net/tcp
pub fn portas_escutando(texto: &str) -> Vec<u16> {
    texto
        .lines()
        .skip(1)
        .filter_map(|l| {
            let c: Vec<&str> = l.split_whitespace().collect();
            if c.get(3) != Some(&"0A") {
                return None;
            }
            let porta = c.get(1)?.rsplit(':').next()?;
            u16::from_str_radix(porta, 16).ok()
        })
        .collect()
}

// ~/.ssh/authorized_keys com alguma chave
fn tem_chave() -> bool {
    std::env::var("HOME")
        .ok()
        .and_then(|h| std::fs::read_to_string(format!("{h}/.ssh/authorized_keys")).ok())
        .is_some_and(|t| t.lines().any(|l| l.trim().starts_with("ssh-") || l.contains(" ssh-") || l.trim().starts_with("ecdsa-")))
}
// #endregion

// #region Escrita
// Leva o SSH do estado "de" ao "para": primeiro o boot, depois o agora
pub fn definir(de: super::modelo::AlvoSsh, para: super::modelo::AlvoSsh) -> Result<(), String> {
    definir_unit(UNIT, de, para)
}

// Leva uma unit do estado "de" ao "para" (boot e agora)
pub fn definir_unit(unit_nome: &str, de: super::modelo::AlvoSsh, para: super::modelo::AlvoSsh) -> Result<(), String> {
    let conexao = Connection::system().map_err(|x| format!("Sem o D-Bus do sistema: {x}"))?;
    let gerente = Proxy::new(&conexao, SERVICO, CAMINHO, I_GERENTE).map_err(|x| x.to_string())?;
    let auth = || MethodFlags::AllowInteractiveAuth.into();
    let erro = |x: zbus::Error| format!("O systemd recusou: {x}");
    if de.no_boot != para.no_boot {
        if para.no_boot {
            gerente
                .call_with_flags::<_, _, (bool, Vec<(String, String, String)>)>("EnableUnitFiles", auth(), &(vec![unit_nome], false, false))
                .map_err(erro)?;
        } else {
            gerente
                .call_with_flags::<_, _, Vec<(String, String, String)>>("DisableUnitFiles", auth(), &(vec![unit_nome], false))
                .map_err(erro)?;
        }
        gerente.call_with_flags::<_, _, ()>("Reload", auth(), &()).map_err(erro)?;
    }
    if de.ativo != para.ativo {
        let metodo = if para.ativo { "StartUnit" } else { "StopUnit" };
        gerente
            .call_with_flags::<_, _, OwnedObjectPath>(metodo, auth(), &(unit_nome, "replace"))
            .map_err(erro)?;
    }
    Ok(())
}

// Liga ou desliga (e, se pedido, também no boot); o polkit pede a senha
pub fn aplicar(ligar: bool, no_boot: bool) -> Result<(), String> {
    let conexao = Connection::system().map_err(|x| format!("Sem o D-Bus do sistema: {x}"))?;
    let gerente = Proxy::new(&conexao, SERVICO, CAMINHO, I_GERENTE).map_err(|x| x.to_string())?;
    let auth = || MethodFlags::AllowInteractiveAuth.into();
    let erro = |x: zbus::Error| format!("O systemd recusou: {x}");
    if ligar {
        if no_boot {
            gerente
                .call_with_flags::<_, _, (bool, Vec<(String, String, String)>)>("EnableUnitFiles", auth(), &(vec![UNIT], false, false))
                .map_err(erro)?;
            gerente.call_with_flags::<_, _, ()>("Reload", auth(), &()).map_err(erro)?;
        }
        gerente
            .call_with_flags::<_, _, OwnedObjectPath>("StartUnit", auth(), &(UNIT, "replace"))
            .map_err(erro)?;
    } else {
        gerente
            .call_with_flags::<_, _, OwnedObjectPath>("StopUnit", auth(), &(UNIT, "replace"))
            .map_err(erro)?;
        if no_boot {
            gerente
                .call_with_flags::<_, _, Vec<(String, String, String)>>("DisableUnitFiles", auth(), &(vec![UNIT], false))
                .map_err(erro)?;
            gerente.call_with_flags::<_, _, ()>("Reload", auth(), &()).map_err(erro)?;
        }
    }
    Ok(())
}
// #endregion
