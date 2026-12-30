//! Presets seguros: receitas prontas que só fecham coisas da internet ou abrem coisas para a
//! rede de casa. Cada um vira um lote de mudanças, montado sobre o estado atual (pula o que
//! já está feito).

use crate::modulos::firewall::modelo::{Camada, Estado};
use crate::modulos::mudancas::mudanca::Mudanca;
use crate::modulos::mudancas::validacao::ler_porta;
use crate::modulos::saude::exposicao::{explicar_servico, zona_de_casa, zonas_da_internet};

// #region Catálogo
/// Um preset da lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset {
    pub id: &'static str,
    pub titulo: &'static str,
    pub descricao: &'static str,
    pub icone: &'static str,
    /// Pede o número da porta antes de montar.
    pub pede_porta: bool,
}

/// Os presets, na ordem da tela.
pub const PRESETS: [Preset; 5] = [
    Preset {
        id: "porta-dev-casa",
        titulo: "Porta de dev só para a rede de casa",
        descricao: "Abre uma porta (ex.: 5173, 8080) só para os aparelhos da rede de casa. Da internet, não entra.",
        icone: "material:code",
        pede_porta: true,
    },
    Preset {
        id: "ssh-so-casa",
        titulo: "SSH só pela rede de casa",
        descricao: "Tira o SSH das zonas que a internet alcança e deixa só na zona da rede de casa.",
        icone: "material:terminal",
        pede_porta: false,
    },
    Preset {
        id: "fechar-internet",
        titulo: "Fechar tudo que vem da internet",
        descricao: "Tira das zonas da internet toda porta e todo serviço que aceita conexão de fora (mantém o DHCPv6 e o mDNS, que são necessários e locais).",
        icone: "material:shield",
        pede_porta: false,
    },
    Preset {
        id: "samba-casa",
        titulo: "Compartilhar pastas só em casa",
        descricao: "Libera o Samba (compartilhar pastas deste PC) só para a rede de casa.",
        icone: "material:folder_shared",
        pede_porta: false,
    },
    Preset {
        id: "registrar-bloqueios",
        titulo: "Registrar tentativas bloqueadas",
        descricao: "Liga o LogDenied (só o tráfego endereçado a este PC), para a tela Bloqueios mostrar quem tenta entrar.",
        icone: "material:visibility",
        pede_porta: false,
    },
];

// O preset pelo id
pub fn preset(id: &str) -> Option<Preset> {
    PRESETS.iter().copied().find(|p| p.id == id)
}
// #endregion

// #region Montagem
// O lote do preset sobre o estado atual; erro se não há o que fazer ou falta a zona de casa
pub fn montar(id: &str, estado: &Estado, porta: &str) -> Result<Vec<Mudanca>, String> {
    let casa = || {
        zona_de_casa(estado).map(|z| z.nome.clone()).ok_or_else(|| {
            "Não achei uma zona só da rede de casa (zona com origem 192.168.x.x e sem interface). Crie uma em Ações → Mover origem.".to_string()
        })
    };
    let camada = Camada::Ambas;
    // Sem zona de casa, mas uma zona que seria de casa sem a origem pública: tira a origem e monta sobre isso
    if zona_de_casa(estado).is_none() && ["porta-dev-casa", "ssh-so-casa", "samba-casa"].contains(&id) {
        for z in &estado.zonas {
            let tem_privada = z.runtime.sources.iter().any(|s| crate::modulos::mudancas::validacao::source_privada(s));
            if let (true, Some(conserto)) = (tem_privada, tirar_origens_publicas(estado, z, camada)) {
                let mut depois = estado.clone();
                if let Some(zd) = depois.zonas.iter_mut().find(|x| x.nome == z.nome) {
                    zd.runtime.sources.retain(|s| crate::modulos::mudancas::validacao::source_privada(s));
                    zd.permanente.sources.retain(|s| crate::modulos::mudancas::validacao::source_privada(s));
                }
                if zona_de_casa(&depois).is_some() {
                    // A porta de dev é o pedido do usuário: se ela não muda nada, diz por quê
                    let resto = match montar(id, &depois, porta) {
                        Ok(r) => r,
                        Err(erro) if id == "porta-dev-casa" => {
                            return Err(format!("{erro} (A zona {} também tem uma origem pública: tire-a pela seção Proteção.)", z.nome));
                        }
                        Err(_) => Vec::new(),
                    };
                    let mut lote = conserto;
                    lote.extend(resto);
                    return Ok(lote);
                }
            }
        }
    }
    let mut lote = Vec::new();
    match id {
        "porta-dev-casa" => {
            let zona = casa()?;
            // Este preset é só TCP: "8080/udp" ganha uma explicação clara
            if porta.trim().to_lowercase().ends_with("/udp") {
                return Err("Este preset abre só portas TCP (o normal para servidores de desenvolvimento). Para UDP, use Ações → Abrir porta.".into());
            }
            let porta = ler_porta(porta.trim().trim_end_matches("/tcp").trim_end_matches("/TCP"), "tcp")?;
            let z = estado.zona(&zona).ok_or("zona sumiu")?;
            // Quem já libera a porta: ela mesma, uma faixa ou um serviço da zona (como em Ações)
            let por_faixa = z.runtime.portas.iter().find(|p| cobre(p, &porta)).map(|p| if *p == porta { "por ela mesma".to_string() } else { format!("pela faixa {}", p.texto()) });
            let por_servico = z.runtime.servicos.iter().find(|s| portas_do_servico(s).iter().any(|p| cobre(p, &porta))).map(|s| format!("pelo serviço {s}"));
            let quem = por_faixa.or(por_servico);
            let coberta = quem.is_some();
            let fecha_internet = zonas_da_internet(estado)
                .iter()
                .any(|zi| {
                    zi.runtime.portas.contains(&porta)
                        || zi.runtime.servicos.iter().any(|sv| portas_do_servico(sv).iter().any(|p| cobre(p, &porta)))
                });
            if coberta && !fecha_internet {
                return Err(format!(
                    "A porta {} já está liberada para a rede de casa (zona {zona}) {}.",
                    porta.texto(),
                    quem.unwrap_or_default()
                ));
            }
            // A mesma porta aberta para a internet é fechada lá (porta solta ou serviço que a usa)
            for zi in zonas_da_internet(estado) {
                for servico in &zi.runtime.servicos {
                    if portas_do_servico(servico).iter().any(|p| cobre(p, &porta)) {
                        lote.push(Mudanca::FecharServico {
                            zona: zi.nome.clone(),
                            servico: servico.clone(),
                            camada,
                        });
                    }
                }
                if zi.runtime.portas.contains(&porta) {
                    lote.push(Mudanca::FecharPorta {
                        zona: zi.nome.clone(),
                        porta: porta.clone(),
                        camada,
                    });
                }
            }
            if !coberta {
                lote.push(Mudanca::AbrirPorta {
                    zona,
                    porta,
                    camada,
                });
            }
        }
        "ssh-so-casa" => {
            tirar_zonas_que_aceitam_tudo(estado, &mut lote);
            for z in zonas_da_internet(estado) {
                if let Some(c) = onde_esta(z.runtime.servicos.iter().any(|s| s == "ssh"), z.permanente.servicos.iter().any(|s| s == "ssh")) {
                    lote.push(Mudanca::FecharServico {
                        zona: z.nome.clone(),
                        servico: "ssh".into(),
                        camada: c,
                    });
                }
                // A porta 22 aberta direto (ou numa faixa que a cobre) também leva ao SSH
                let p22 = crate::modulos::firewall::modelo::Porta::nova("22", "tcp");
                for p in portas_das_camadas(z).into_iter().filter(|p| cobre(p, &p22)) {
                    if let Some(c) = onde_esta(z.runtime.portas.contains(&p), z.permanente.portas.contains(&p)) {
                        lote.push(Mudanca::FecharPorta { zona: z.nome.clone(), porta: p, camada: c });
                    }
                }
            }
            let zona = casa()?;
            if !estado
                .zona(&zona)
                .is_some_and(|z| z.runtime.servicos.iter().any(|s| s == "ssh"))
            {
                lote.push(Mudanca::AbrirServico {
                    zona,
                    servico: "ssh".into(),
                    camada,
                });
            }
        }
        "fechar-internet" => {
            for z in zonas_da_internet(estado) {
                // Zona que só chega à internet por uma origem pública: tira a origem, não o que ela libera
                if let Some(tirar) = tirar_origens_publicas(estado, z, camada) {
                    lote.extend(tirar);
                    continue;
                }
                // Agora e permanente: o que só está no permanente volta ao reiniciar
                let mut servicos: Vec<String> = z.runtime.servicos.clone();
                servicos.extend(z.permanente.servicos.iter().filter(|s| !z.runtime.servicos.contains(s)).cloned());
                for servico in servicos {
                    if !explicar_servico(&servico).1
                        && let Some(c) = onde_esta(z.runtime.servicos.contains(&servico), z.permanente.servicos.contains(&servico))
                    {
                        lote.push(Mudanca::FecharServico { zona: z.nome.clone(), servico, camada: c });
                    }
                }
                for porta in portas_das_camadas(z) {
                    if let Some(c) = onde_esta(z.runtime.portas.contains(&porta), z.permanente.portas.contains(&porta)) {
                        lote.push(Mudanca::FecharPorta { zona: z.nome.clone(), porta, camada: c });
                    }
                }
            }
            tirar_zonas_que_aceitam_tudo(estado, &mut lote);
        }
        "samba-casa" => {
            let zona = casa()?;
            if !estado.servicos_conhecidos.iter().any(|s| s == "samba") {
                return Err("O firewalld daqui não conhece o serviço samba.".into());
            }
            if !estado
                .zona(&zona)
                .is_some_and(|z| z.runtime.servicos.iter().any(|s| s == "samba"))
            {
                lote.push(Mudanca::AbrirServico {
                    zona,
                    servico: "samba".into(),
                    camada,
                });
            }
        }
        "registrar-bloqueios" => {
            if estado.log_negados != "unicast" {
                lote.push(Mudanca::LogNegados {
                    de: estado.log_negados.clone(),
                    para: "unicast".into(),
                });
            }
        }
        outro => return Err(format!("Preset desconhecido: {outro}")),
    }
    if lote.is_empty() {
        return Err("Nada a fazer: o firewall já está assim.".into());
    }
    Ok(lote)
}

// Zona da internet que aceita tudo: tira dela as interfaces reais (para a zona padrão, ou
// a public se a padrão também aceita tudo) e as origens da internet
fn tirar_zonas_que_aceitam_tudo(estado: &Estado, lote: &mut Vec<Mudanca>) {
    let aceita = |nome: &str| {
        estado
            .zona(nome)
            .is_some_and(|z| z.runtime.target.eq_ignore_ascii_case("ACCEPT"))
    };
    let segura = if aceita(&estado.zona_padrao) || estado.zona(&estado.zona_padrao).is_none() {
        "public".to_string()
    } else {
        estado.zona_padrao.clone()
    };
    for z in zonas_da_internet(estado) {
        if !aceita(&z.nome) {
            continue;
        }
        for i in &z.runtime.interfaces {
            if !crate::modulos::saude::exposicao::interface_virtual(i) && segura != z.nome {
                lote.push(Mudanca::MoverInterface {
                    interface: i.clone(),
                    de: z.nome.clone(),
                    para: segura.clone(),
                    camada: Camada::Ambas,
                });
            }
        }
        for s in &z.runtime.sources {
            if !crate::modulos::mudancas::validacao::source_privada(s) {
                lote.push(Mudanca::MoverSource {
                    source: s.clone(),
                    de: z.nome.clone(),
                    para: String::new(),
                    camada: Camada::Ambas,
                });
            }
        }
    }
}

// Se a zona só é "da internet" por causa de origens públicas, as mudanças que as tiram
pub fn tirar_origens_publicas(estado: &Estado, z: &crate::modulos::firewall::modelo::Zona, camada: Camada) -> Option<Vec<Mudanca>> {
    use crate::modulos::mudancas::validacao::source_privada;
    use crate::modulos::saude::exposicao::interface_virtual;
    let real = z.runtime.interfaces.iter().any(|i| !interface_virtual(i));
    let publicas: Vec<&String> = z.runtime.sources.iter().filter(|s| !source_privada(s)).collect();
    if real || z.nome == estado.zona_padrao || publicas.is_empty() {
        return None;
    }
    Some(
        publicas
            .into_iter()
            .map(|s| Mudanca::MoverSource { source: s.clone(), de: z.nome.clone(), para: String::new(), camada })
            .collect(),
    )
}

// As portas TCP/UDP dos serviços mais comuns do firewalld (para achar quem expõe a porta)
// Em que camada algo está (None se em nenhuma)
fn onde_esta(agora: bool, permanente: bool) -> Option<Camada> {
    match (agora, permanente) {
        (true, true) => Some(Camada::Ambas),
        (true, false) => Some(Camada::Runtime),
        (false, true) => Some(Camada::Permanente),
        _ => None,
    }
}

// As portas da zona nas duas camadas, sem repetir
fn portas_das_camadas(z: &crate::modulos::firewall::modelo::Zona) -> Vec<crate::modulos::firewall::modelo::Porta> {
    let mut v = z.runtime.portas.clone();
    v.extend(z.permanente.portas.iter().filter(|p| !z.runtime.portas.contains(p)).cloned());
    v
}

pub fn portas_do_servico(servico: &str) -> Vec<crate::modulos::firewall::modelo::Porta> {
    use crate::modulos::firewall::modelo::Porta;
    let t = |p: &str| Porta::nova(p, "tcp");
    match servico {
        "ssh" => vec![t("22")],
        "http" => vec![t("80")],
        "https" => vec![t("443")],
        "http3" => vec![Porta::nova("443", "udp")],
        "ftp" => vec![t("21")],
        "cockpit" => vec![t("9090")],
        "samba" => vec![t("139"), t("445"), Porta::nova("137", "udp"), Porta::nova("138", "udp")],
        "mysql" => vec![t("3306")],
        "postgresql" => vec![t("5432")],
        "vnc-server" => vec![t("5900-5903")],
        "rdp" => vec![t("3389")],
        "dns" => vec![t("53"), Porta::nova("53", "udp")],
        "smtp" => vec![t("25")],
        "imap" => vec![t("143")],
        "imaps" => vec![t("993")],
        "kdeconnect" => vec![t("1714-1764"), Porta::nova("1714-1764", "udp")],
        _ => Vec::new(),
    }
}

// A porta (ou faixa) liberada já cobre a pedida, no mesmo protocolo?
pub fn cobre(
    liberada: &crate::modulos::firewall::modelo::Porta,
    pedida: &crate::modulos::firewall::modelo::Porta,
) -> bool {
    if liberada.protocolo != pedida.protocolo {
        return false;
    }
    let faixa = |p: &str| -> (u32, u32) {
        match p.split_once('-') {
            Some((a, b)) => (a.parse().unwrap_or(0), b.parse().unwrap_or(0)),
            None => {
                let n = p.parse().unwrap_or(0);
                (n, n)
            }
        }
    };
    let (la, lb) = faixa(&liberada.porta);
    let (pa, pb) = faixa(&pedida.porta);
    la <= pa && pb <= lb
}
// #endregion
