//! O USBGuard pelo D-Bus do sistema (`org.usbguard1`). A escrita passa pelo polkit dele.

use zbus::blocking::Connection;
use zbus::proxy::MethodFlags;

use super::modelo::{Dispositivo, EstadoUsb, Politica};

const SERVICO: &str = "org.usbguard1";
const CAMINHO: &str = "/org/usbguard1/Devices";
const INTERFACE: &str = "org.usbguard.Devices1";

// #region Leitura
// Lista os dispositivos; sem o USBGuard, devolve o motivo
pub fn ler() -> EstadoUsb {
    match listar() {
        Ok(dispositivos) => EstadoUsb { disponivel: true, motivo: String::new(), dispositivos },
        Err(motivo) => EstadoUsb { disponivel: false, motivo, dispositivos: Vec::new() },
    }
}

// A chamada `listDevices("match")` → [(id, regra)]
fn listar() -> Result<Vec<Dispositivo>, String> {
    let conexao = Connection::system().map_err(|e| format!("Sem o D-Bus do sistema: {e}"))?;
    let resposta = conexao
        .call_method(Some(SERVICO), CAMINHO, Some(INTERFACE), "listDevices", &("match",))
        .map_err(|e| {
            let t = e.to_string();
            if t.contains("ServiceUnknown") || t.contains("was not provided") {
                "O USBGuard não está instalado ou não está ligado (usbguard-dbus).".to_string()
            } else {
                format!("O USBGuard não respondeu: {t}")
            }
        })?;
    let lista: Vec<(u32, String)> = resposta
        .body()
        .deserialize()
        .map_err(|e| format!("Resposta estranha do USBGuard: {e}"))?;
    Ok(lista.into_iter().filter_map(|(id, regra)| ler_regra(id, &regra)).collect())
}

// Lê uma regra do USBGuard: `allow id 046d:c52b name "X" via-port "1-3" with-interface { 03:01:01 }`
pub fn ler_regra(id: u32, regra: &str) -> Option<Dispositivo> {
    let palavras = partir(regra);
    let politica = match palavras.first()?.as_str() {
        "allow" => Politica::Permitir,
        "block" => Politica::Bloquear,
        "reject" => Politica::Rejeitar,
        _ => return None,
    };
    let valor = |chave: &str| -> String {
        palavras
            .iter()
            .position(|p| p == chave)
            .and_then(|i| palavras.get(i + 1))
            .cloned()
            .unwrap_or_default()
    };
    let mut interfaces = Vec::new();
    if let Some(i) = palavras.iter().position(|p| p == "with-interface") {
        match palavras.get(i + 1).map(String::as_str) {
            Some("{") => {
                for p in &palavras[i + 2..] {
                    if p == "}" {
                        break;
                    }
                    interfaces.push(p.clone());
                }
            }
            Some(p) => interfaces.push(p.to_string()),
            None => {}
        }
    }
    Some(Dispositivo {
        id,
        nome: valor("name"),
        codigo: valor("id"),
        porta: valor("via-port"),
        interfaces,
        politica,
        na_lista: false,
    })
}

// Parte a regra em palavras, com o texto entre aspas inteiro (e sem as aspas)
fn partir(regra: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut atual = String::new();
    let mut aspas = false;
    let mut escape = false;
    for c in regra.chars() {
        if escape {
            atual.push(c);
            escape = false;
        } else if aspas && c == '\\' {
            escape = true;
        } else if c == '"' {
            aspas = !aspas;
            if !aspas {
                v.push(std::mem::take(&mut atual));
            }
        } else if c.is_whitespace() && !aspas {
            if !atual.is_empty() {
                v.push(std::mem::take(&mut atual));
            }
        } else {
            atual.push(c);
        }
    }
    if !atual.is_empty() {
        v.push(atual);
    }
    v
}
// #endregion

// #region Escrita
// `applyDevicePolicy(id, alvo, permanente)`; o polkit do USBGuard pede a senha
pub fn aplicar(id: u32, para: Politica, permanente: bool) -> Result<(), String> {
    let conexao = Connection::system().map_err(|e| format!("Sem o D-Bus do sistema: {e}"))?;
    let proxy = zbus::blocking::Proxy::new(&conexao, SERVICO, CAMINHO, INTERFACE)
        .map_err(|e| format!("O USBGuard não respondeu: {e}"))?;
    proxy
        .call_with_flags::<_, _, u32>(
            "applyDevicePolicy",
            MethodFlags::AllowInteractiveAuth.into(),
            &(id, para.codigo(), permanente),
        )
        .map(|_| ())
        .map_err(|e| format!("O USBGuard recusou: {e}"))
}
// #endregion
