//! Validação de tudo que vem da tela antes de virar mudança: nada passa sem conferir.

use std::net::IpAddr;

use crate::modulos::firewall::modelo::{Estado, Porta};

// #region Porta e protocolo
/// Protocolos aceitos pelo app.
pub const PROTOCOLOS: [&str; 4] = ["tcp", "udp", "sctp", "dccp"];

// Lê `8080` ou `3000-3010` com o protocolo; recusa o resto
pub fn ler_porta(texto: &str, protocolo: &str) -> Result<Porta, String> {
    // "8080/TCP" vale como "8080/tcp"
    let protocolo_min = protocolo.trim().to_ascii_lowercase();
    let protocolo = protocolo_min.as_str();
    let texto = texto.trim();
    let texto = if texto.chars().count() > 20 {
        return Err(
            "Isso não é uma porta. Use um número de 1 a 65535 ou uma faixa como 3000-3010.".into(),
        );
    } else {
        texto
    };
    if !PROTOCOLOS.contains(&protocolo) {
        return Err(if protocolo.trim().is_empty() {
            "Depois da barra, escreva o protocolo: tcp, udp, sctp ou dccp (ex.: 22/tcp).".to_string()
        } else {
            format!("Protocolo inválido: \"{protocolo}\". Use tcp, udp, sctp ou dccp.")
        });
    }
    let numero = |t: &str| -> Result<u16, String> {
        if t.is_empty() || !t.chars().all(|c| c.is_ascii_digit()) || t.len() > 5 {
            return Err(format!(
                "\"{texto}\" não é uma porta. Use um número de 1 a 65535 ou uma faixa como 3000-3010."
            ));
        }
        match t.parse::<u32>() {
            Ok(n) if (1..=65535).contains(&n) => Ok(n as u16),
            _ => Err(format!("A porta precisa estar entre 1 e 65535 (veio {t}).")),
        }
    };
    let porta = match texto.split_once('-') {
        Some((a, b)) => {
            let (a, b) = (numero(a)?, numero(b)?);
            if a == b {
                return Ok(Porta::nova(&a.to_string(), protocolo));
            }
            if a > b {
                return Err(format!(
                    "Na faixa, o primeiro número precisa ser menor ({a}-{b})."
                ));
            }
            format!("{a}-{b}")
        }
        None => numero(texto)?.to_string(),
    };
    Ok(Porta::nova(&porta, protocolo))
}

// Quantas portas a faixa cobre (1 para porta única)
pub fn tamanho_faixa(porta: &Porta) -> u32 {
    match porta.porta.split_once('-') {
        Some((a, b)) => {
            let (a, b) = (a.parse::<u32>().unwrap_or(0), b.parse::<u32>().unwrap_or(0));
            b.saturating_sub(a) + 1
        }
        None => 1,
    }
}
// #endregion

// #region Nomes
// A zona precisa existir no estado lido
pub fn ler_zona(estado: &Estado, zona: &str) -> Result<String, String> {
    if estado.zona(zona).is_some() {
        Ok(zona.to_string())
    } else {
        Err(format!("A zona \"{zona}\" não existe."))
    }
}

// O serviço precisa ser um dos que o firewalld conhece
pub fn ler_servico(estado: &Estado, servico: &str) -> Result<String, String> {
    let servico = servico.trim();
    if estado.servicos_conhecidos.iter().any(|s| s == servico) {
        Ok(servico.to_string())
    } else {
        Err(format!(
            "O firewalld não conhece o serviço \"{servico}\". Escolha um da lista."
        ))
    }
}

// Nome de interface do Linux: até 15 caracteres de letra, número, `_`, `.`, `-`
pub fn ler_interface(interface: &str) -> Result<String, String> {
    let interface = interface.trim();
    let valido = !interface.is_empty()
        && interface.len() <= 15
        && !interface.starts_with('-')
        && interface
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
    if valido {
        Ok(interface.to_string())
    } else {
        Err(format!(
            "\"{interface}\" não é um nome de interface válido."
        ))
    }
}
// #endregion

// #region Origem (source)
// Endereço ou rede IPv4/IPv6 (`192.168.50.0/24`, `10.0.0.5`); o texto volta normalizado
pub fn ler_source(texto: &str) -> Result<String, String> {
    let texto = texto.trim();
    if texto.chars().count() > 45 {
        return Err("Isso não é um endereço nem uma rede. Exemplo: 192.168.50.0/24".into());
    }
    let erro = || format!("\"{texto}\" não é um endereço nem uma rede. Exemplo: 192.168.50.0/24");
    let (ip, prefixo) = match texto.split_once('/') {
        Some((ip, p)) => (ip, Some(p)),
        None => (texto, None),
    };
    let ip: IpAddr = ip.parse().map_err(|_| erro())?;
    let maximo = if ip.is_ipv4() { 32 } else { 128 };
    match prefixo {
        Some(p) => {
            let p: u8 = p
                .parse()
                .ok()
                .filter(|p: &u8| *p <= maximo)
                .ok_or_else(erro)?;
            let rede = match ip {
                IpAddr::V4(v4) => {
                    let mascara = if p == 0 { 0 } else { u32::MAX << (32 - p) };
                    IpAddr::V4((u32::from(v4) & mascara).into())
                }
                IpAddr::V6(v6) => {
                    let mascara = if p == 0 { 0 } else { u128::MAX << (128 - p) };
                    IpAddr::V6((u128::from(v6) & mascara).into())
                }
            };
            Ok(format!("{rede}/{p}"))
        }
        None => Ok(ip.to_string()),
    }
}

// A origem é de rede privada (casa, empresa) e não da internet?
pub fn source_privada(source: &str) -> bool {
    let ip = source.split('/').next().unwrap_or("");
    let prefixo: u8 = source
        .split_once('/')
        .and_then(|(_, p)| p.parse().ok())
        .unwrap_or(255);
    match ip.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => {
            let o = v4.octets();
            let privada = o[0] == 10
                || (o[0] == 172 && (16..=31).contains(&o[1]))
                || (o[0] == 192 && o[1] == 168)
                || v4.is_link_local()
                || v4.is_loopback();
            // Uma rede maior que a faixa privada (10.0.0.0/7) já pega a internet
            let minimo = if o[0] == 10 {
                8
            } else if o[0] == 172 {
                12
            } else {
                16
            };
            privada && (prefixo == 255 || prefixo >= minimo)
        }
        Ok(IpAddr::V6(v6)) => {
            let s = v6.segments();
            let privada =
                (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80 || v6.is_loopback();
            privada && (prefixo == 255 || prefixo >= 7)
        }
        Err(_) => false,
    }
}
// #endregion
