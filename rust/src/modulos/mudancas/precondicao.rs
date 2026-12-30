//! Pré-condição de cada mudança sobre o estado atual: evita oferecer (e mandar) o que já
//! está feito ou o que não existe mais, como desfazer uma porta que sumiu no recarregar.

use crate::modulos::firewall::modelo::{Camada, ConfigZona, Estado};
use crate::modulos::mudancas::mudanca::Mudanca;

// #region Conferência
// As camadas que a mudança toca
// As portas que um serviço da zona libera (inclui os locais, que a Proteção não conta como exposição)
fn portas_liberadas_pelo_servico(servico: &str) -> Vec<crate::modulos::firewall::modelo::Porta> {
    use crate::modulos::firewall::modelo::Porta;
    match servico {
        "mdns" => vec![Porta::nova("5353", "udp")],
        "dhcpv6-client" => vec![Porta::nova("546", "udp")],
        "samba-client" => vec![Porta::nova("137", "udp"), Porta::nova("138", "udp")],
        s => crate::modulos::presets::presets::portas_do_servico(s),
    }
}

fn camadas<'a>(
    estado: &'a Estado,
    zona: &str,
    camada: Camada,
) -> Vec<(&'static str, &'a ConfigZona)> {
    let Some(z) = estado.zona(zona) else {
        return Vec::new();
    };
    let mut v = Vec::new();
    if camada.tem_runtime() {
        v.push(("agora", &z.runtime));
    }
    if camada.tem_permanente() {
        v.push(("permanente", &z.permanente));
    }
    v
}

// Ok se a mudança faz sentido no estado; senão, o motivo em português
pub fn aplicavel(estado: &Estado, m: &Mudanca) -> Result<(), String> {
    let zona_existe = |z: &str| {
        if estado.zona(z).is_some() {
            Ok(())
        } else {
            Err(format!("A zona {z} não existe mais."))
        }
    };
    match m {
        Mudanca::AbrirPorta {
            zona,
            porta,
            camada,
        }
        | Mudanca::FecharPorta {
            zona,
            porta,
            camada,
        } => {
            zona_existe(zona)?;
            let abrir = matches!(m, Mudanca::AbrirPorta { .. });
            // Todas as camadas escolhidas em que a condição vale ("agora e permanente"), não só a primeira
            let onde = |cond: &dyn Fn(&ConfigZona) -> bool| -> String {
                camadas(estado, zona, *camada).into_iter().filter(|(_, c)| cond(c)).map(|(n, _)| n).collect::<Vec<_>>().join(" e ")
            };
            for (_, c) in camadas(estado, zona, *camada) {
                let tem = c.portas.contains(porta);
                if abrir && tem {
                    return Err(format!(
                        "A porta {} já está aberta na zona {zona} ({}).",
                        porta.texto(),
                        onde(&|c| c.portas.contains(porta))
                    ));
                }
                // Já liberada por um serviço da zona (ex.: 22/tcp com o serviço ssh): abrir não muda nada
                if abrir
                    && let Some(z) = estado.zona(zona)
                    && let Some(s) = z.runtime.servicos.iter().find(|s| portas_liberadas_pelo_servico(s).iter().any(|p| p == porta))
                {
                    return Err(format!("A porta {} já está liberada na zona {zona} pelo serviço {s} ({}).", porta.texto(), onde(&|c| c.servicos.iter().any(|x| x == s))));
                }
                // Já liberada por uma faixa maior (ex.: 1025-65535): abrir não muda nada
                if abrir
                    && let Some(f) = c.portas.iter().find(|f| *f != porta && crate::modulos::presets::presets::cobre(f, porta))
                {
                    return Err(format!("A porta {} já está liberada na zona {zona} pela faixa {} ({}).", porta.texto(), f.texto(), onde(&|c| c.portas.contains(f))));
                }
                if !abrir && !tem {
                    if let Some(f) = c.portas.iter().find(|f| f.protocolo == porta.protocolo && f.porta.split_once('-').is_some_and(|(a, b)| {
                        let n = porta.porta.parse::<u32>().unwrap_or(0);
                        a.parse::<u32>().is_ok_and(|a| a <= n) && b.parse::<u32>().is_ok_and(|b| n <= b)
                    })) {
                        return Err(format!("A porta {} está aberta na zona {zona} pela faixa {}; feche ou divida a faixa.", porta.texto(), f.texto()));
                    }
                    return Err(format!(
                        "A porta {} já não está aberta na zona {zona} ({}).",
                        porta.texto(),
                        onde(&|c| !c.portas.contains(porta))
                    ));
                }
            }
            Ok(())
        }
        Mudanca::AbrirServico {
            zona,
            servico,
            camada,
        }
        | Mudanca::FecharServico {
            zona,
            servico,
            camada,
        } => {
            zona_existe(zona)?;
            let abrir = matches!(m, Mudanca::AbrirServico { .. });
            let onde = |quer: bool| -> String {
                camadas(estado, zona, *camada).into_iter().filter(|(_, c)| c.servicos.contains(servico) == quer).map(|(n, _)| n).collect::<Vec<_>>().join(" e ")
            };
            for (_, c) in camadas(estado, zona, *camada) {
                let tem = c.servicos.contains(servico);
                if abrir && tem {
                    return Err(format!("O serviço {servico} já está liberado na zona {zona} ({}).", onde(true)));
                }
                if !abrir && !tem {
                    return Err(format!("O serviço {servico} já não está na zona {zona} ({}).", onde(false)));
                }
            }
            Ok(())
        }
        Mudanca::MoverInterface {
            interface,
            de,
            para,
            ..
        } => {
            if !para.is_empty() {
                zona_existe(para)?;
            }
            let atual = estado.zona_da_interface(interface).unwrap_or(&estado.zona_padrao);
            let de_norm = if de.is_empty() { estado.zona_padrao.as_str() } else { de.as_str() };
            if atual != de_norm {
                return Err(format!(
                    "A interface {interface} não está mais na zona {} (está em {}).",
                    nome(de),
                    nome(atual)
                ));
            }
            Ok(())
        }
        Mudanca::MoverSource {
            source, de, para, ..
        } => {
            if !para.is_empty() {
                zona_existe(para)?;
            }
            let atual = estado.zona_da_source(source).unwrap_or("");
            if atual != de {
                return Err(format!(
                    "A origem {source} não está mais na zona {} (está em {}).",
                    nome(de),
                    nome(atual)
                ));
            }
            Ok(())
        }
        Mudanca::Panico { ligar } => {
            if estado.panico == *ligar {
                Err(if *ligar {
                    "O modo pânico já está ligado.".into()
                } else {
                    "O modo pânico já está desligado.".into()
                })
            } else {
                Ok(())
            }
        }
        Mudanca::LogNegados { de, para } => {
            if estado.log_negados == *para {
                Err("O registro de bloqueios já está assim.".into())
            } else if estado.log_negados != *de {
                Err("O registro de bloqueios mudou desde então.".into())
            } else {
                Ok(())
            }
        }
        Mudanca::Recarregar => Ok(()),
        Mudanca::Ssh { ligar, no_boot } => {
            if !estado.ssh.instalado {
                Err("O servidor SSH (openssh-server) não está instalado.".into())
            } else if estado.ssh.ativo == *ligar && (!*no_boot || estado.ssh.no_boot == *ligar) {
                Err(if *ligar { "O SSH já está ligado.".into() } else { "O SSH já está desligado.".into() })
            } else {
                Ok(())
            }
        }
        Mudanca::Unidade { unit, de, para, .. } => {
            let Some(c) = estado.protecao.compartilhamento(unit) else {
                return Err(format!("O Muralha não mexe na unit {unit}."));
            };
            let agora = crate::modulos::ssh::modelo::AlvoSsh { ativo: c.ativo, no_boot: c.no_boot };
            if !c.instalado {
                Err(format!("O {} não está instalado.", c.nome))
            } else if agora == *para {
                Err(format!("O {} já está assim.", c.nome))
            } else if agora != *de {
                Err(format!("O {} mudou desde então.", c.nome))
            } else {
                Ok(())
            }
        }
        Mudanca::SshDefinir { de, para } => {
            let agora = estado.ssh.alvo();
            if !estado.ssh.instalado {
                Err("O servidor SSH (openssh-server) não está instalado.".into())
            } else if agora == *para {
                Err("O SSH já está assim.".into())
            } else if agora != *de {
                Err("O SSH mudou desde então.".into())
            } else {
                Ok(())
            }
        }
        Mudanca::Usb { id, de, para, .. } => {
            let Some(d) = estado.usb.dispositivo(*id) else {
                return Err("O dispositivo USB foi desconectado.".into());
            };
            if d.politica == *para {
                return Err(format!("O dispositivo já está {}.", para.nome()));
            }
            if d.politica != *de {
                return Err("O estado do dispositivo mudou desde então.".into());
            }
            // Trava anti-autobloqueio: nunca o último teclado/mouse
            if d.entrada_confiavel()
                && d.politica == crate::modulos::usb::modelo::Politica::Permitir
                && estado.usb.hids_permitidos() <= 1
            {
                return Err("Este é o último teclado/mouse permitido: bloquear deixaria o PC sem como você responder. Ligue outro teclado ou mouse antes.".into());
            }
            Ok(())
        }
    }
}

// Confere o lote passo a passo, simulando cada passo no estado
pub fn lote_aplicavel(estado: &Estado, lote: &[Mudanca]) -> Result<(), String> {
    let mut falso = crate::modulos::firewall::falso::FirewallFalso::exemplo();
    falso.estado = estado.clone();
    for (i, m) in lote.iter().enumerate() {
        aplicavel(&falso.estado, m).map_err(|e| {
            if lote.len() > 1 {
                format!("Passo {}: {e}", i + 1)
            } else {
                e
            }
        })?;
        use crate::modulos::firewall::porta::Firewall;
        let _ = falso.aplicar(m);
    }
    Ok(())
}

// "(nenhuma)" para zona vazia
fn nome(z: &str) -> &str {
    if z.is_empty() { "(nenhuma)" } else { z }
}
// #endregion

// #region Camadas
// "Agora e permanente" onde o item existe numa camada só: age só onde faz diferença
// (fechar onde está aberto; abrir onde falta), em vez de falhar na outra camada
pub fn ajustar_camadas(estado: &Estado, lote: Vec<Mudanca>) -> Vec<Mudanca> {
    use crate::modulos::firewall::modelo::Camada;
    lote.into_iter()
        .map(|m| {
            let presenca = |zona: &str, f: &dyn Fn(&crate::modulos::firewall::modelo::ConfigZona) -> bool| {
                estado.zona(zona).map(|z| (f(&z.runtime), f(&z.permanente)))
            };
            match m {
                Mudanca::FecharPorta { zona, porta, camada: Camada::Ambas } => {
                    let camada = match presenca(&zona, &|c| c.portas.contains(&porta)) {
                        Some((true, false)) => Camada::Runtime,
                        Some((false, true)) => Camada::Permanente,
                        _ => Camada::Ambas,
                    };
                    Mudanca::FecharPorta { zona, porta, camada }
                }
                Mudanca::AbrirPorta { zona, porta, camada: Camada::Ambas } => {
                    let camada = match presenca(&zona, &|c| c.portas.contains(&porta)) {
                        Some((true, false)) => Camada::Permanente,
                        Some((false, true)) => Camada::Runtime,
                        _ => Camada::Ambas,
                    };
                    Mudanca::AbrirPorta { zona, porta, camada }
                }
                Mudanca::FecharServico { zona, servico, camada: Camada::Ambas } => {
                    let camada = match presenca(&zona, &|c| c.servicos.contains(&servico)) {
                        Some((true, false)) => Camada::Runtime,
                        Some((false, true)) => Camada::Permanente,
                        _ => Camada::Ambas,
                    };
                    Mudanca::FecharServico { zona, servico, camada }
                }
                Mudanca::AbrirServico { zona, servico, camada: Camada::Ambas } => {
                    let camada = match presenca(&zona, &|c| c.servicos.contains(&servico)) {
                        Some((true, false)) => Camada::Permanente,
                        Some((false, true)) => Camada::Runtime,
                        _ => Camada::Ambas,
                    };
                    Mudanca::AbrirServico { zona, servico, camada }
                }
                outra => outra,
            }
        })
        .collect()
}
// #endregion
