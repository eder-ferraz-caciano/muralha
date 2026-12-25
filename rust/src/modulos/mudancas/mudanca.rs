//! As mudanças que o Muralha sabe fazer, o texto exato de cada uma e o inverso (desfazer).

use serde::{Deserialize, Serialize};

use crate::modulos::firewall::modelo::{Camada, Porta};

// #region Tipos
/// Uma mudança no firewall, como o app aplica, grava no histórico e desfaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mudanca {
    AbrirPorta {
        zona: String,
        porta: Porta,
        camada: Camada,
    },
    FecharPorta {
        zona: String,
        porta: Porta,
        camada: Camada,
    },
    AbrirServico {
        zona: String,
        servico: String,
        camada: Camada,
    },
    FecharServico {
        zona: String,
        servico: String,
        camada: Camada,
    },
    MoverInterface {
        interface: String,
        de: String,
        para: String,
        camada: Camada,
    },
    MoverSource {
        source: String,
        de: String,
        para: String,
        camada: Camada,
    },
    Panico {
        ligar: bool,
    },
    LogNegados {
        de: String,
        para: String,
    },
    Recarregar,
    /// Ligar ou desligar o servidor SSH (e, se pedido, também ao iniciar o PC).
    Ssh {
        ligar: bool,
        no_boot: bool,
    },
    /// O SSH de um estado para outro (o desfazer volta exatamente ao "de").
    SshDefinir {
        de: crate::modulos::ssh::modelo::AlvoSsh,
        para: crate::modulos::ssh::modelo::AlvoSsh,
    },
    /// Um serviço de compartilhamento do sistema (Samba, NFS...) de um estado para outro.
    Unidade {
        unit: String,
        nome: String,
        de: crate::modulos::ssh::modelo::AlvoSsh,
        para: crate::modulos::ssh::modelo::AlvoSsh,
    },
    /// Permitir, bloquear ou rejeitar um dispositivo USB (pelo USBGuard).
    Usb {
        id: u32,
        nome: String,
        de: crate::modulos::usb::modelo::Politica,
        para: crate::modulos::usb::modelo::Politica,
        /// Grava na lista de permitidos (vale depois de religar).
        permanente: bool,
    },
}
// #endregion

// #region Texto
impl Mudanca {
    // A frase exata do que muda, em português simples
    pub fn descricao(&self) -> String {
        match self {
            Mudanca::AbrirPorta {
                zona,
                porta,
                camada,
            } => format!(
                "Abrir a porta {} na zona {zona} — {}",
                porta.texto(),
                camada.nome()
            ),
            Mudanca::FecharPorta {
                zona,
                porta,
                camada,
            } => format!(
                "Fechar a porta {} na zona {zona} — {}",
                porta.texto(),
                camada.nome()
            ),
            Mudanca::AbrirServico {
                zona,
                servico,
                camada,
            } => format!(
                "Liberar o serviço {servico} na zona {zona} — {}",
                camada.nome()
            ),
            Mudanca::FecharServico {
                zona,
                servico,
                camada,
            } => format!(
                "Tirar o serviço {servico} da zona {zona} — {}",
                camada.nome()
            ),
            Mudanca::MoverInterface {
                interface,
                de,
                para,
                camada,
            } => if para.is_empty() {
                format!(
                    "Tirar a interface {interface} da zona {de} (ela volta a seguir a zona padrão) — {}",
                    camada.nome()
                )
            } else if de.is_empty() {
                format!(
                    "Colocar a interface {interface} na zona {para} (hoje ela segue a zona padrão) — {}",
                    camada.nome()
                )
            } else {
                format!(
                    "Mover a interface {interface} da zona {de} para a zona {para} — {}",
                    camada.nome()
                )
            },
            Mudanca::MoverSource {
                source,
                de,
                para,
                camada,
            } => {
                if para.is_empty() {
                    format!(
                        "Tirar a origem {source} da zona {de} — {}",
                        camada.nome()
                    )
                } else {
                    if de.is_empty() {
                        format!(
                            "Colocar a origem {source} na zona {para} — {}",
                            camada.nome()
                        )
                    } else {
                        format!(
                            "Mover a origem {source} da zona {de} para a zona {para} — {}",
                            camada.nome()
                        )
                    }
                }
            }
            Mudanca::Panico { ligar: true } => {
                "Ligar o modo pânico: bloquear TODO o tráfego de rede, de entrada e de saída".into()
            }
            Mudanca::Panico { ligar: false } => {
                "Desligar o modo pânico: a rede volta a funcionar com as regras das zonas".into()
            }
            Mudanca::LogNegados { de, para } => format!(
                "Registrar tentativas bloqueadas no registro do sistema (journal): de \"{}\" para \"{}\"",
                nome_log(de),
                nome_log(para)
            ),
            Mudanca::Recarregar => {
                "Recarregar o firewall: o permanente volta a valer e o que foi feito só \"agora\" se perde"
                    .into()
            }
            Mudanca::Ssh { ligar: true, no_boot } => format!(
                "Ligar o servidor SSH (acesso remoto ao terminal deste PC){}",
                if *no_boot { " — agora e sempre que o PC iniciar" } else { " — só até reiniciar o PC" }
            ),
            Mudanca::Ssh { ligar: false, no_boot } => format!(
                "Desligar o servidor SSH{}",
                if *no_boot { " — agora e também ao iniciar o PC" } else { " — só até reiniciar o PC" }
            ),
            Mudanca::Unidade { nome, de, para, .. } => {
                let agora = if para.ativo && !de.ativo { "Ligar" } else if !para.ativo && de.ativo { "Desligar" } else { "Ajustar" };
                let boot = match (de.no_boot, para.no_boot) {
                    (true, false) => " e não ligar mais quando o PC iniciar",
                    (false, true) => " e ligar sempre que o PC iniciar",
                    _ => "",
                };
                format!("{agora} o serviço {nome}{boot}")
            }
            Mudanca::SshDefinir { de, para } => {
                let agora = match (de.ativo, para.ativo) {
                    (false, true) => "Ligar o servidor SSH (acesso remoto ao terminal deste PC) agora",
                    (true, false) => "Desligar o servidor SSH agora",
                    (true, true) => "Manter o servidor SSH ligado",
                    (false, false) => "Manter o servidor SSH desligado",
                };
                let boot = match (de.no_boot, para.no_boot) {
                    (false, true) => "e passar a ligar sozinho quando o PC iniciar",
                    (true, false) => "e não ligar mais sozinho quando o PC iniciar",
                    (true, true) => "(continua ligando sozinho quando o PC iniciar)",
                    (false, false) => "(não liga sozinho quando o PC iniciar)",
                };
                format!("{agora} {boot}")
            }
            Mudanca::Usb { id, nome, para, permanente, .. } => {
                use crate::modulos::usb::modelo::Politica;
                let verbo = match para {
                    Politica::Permitir => "Permitir",
                    Politica::Bloquear => "Bloquear",
                    Politica::Rejeitar => "Rejeitar",
                };
                let quando = match (para, permanente) {
                    (Politica::Permitir, true) => "sempre (entra na lista de permitidos)",
                    (Politica::Permitir, false) => "só desta vez (até desconectar)",
                    (_, true) => "e tirar da lista de permitidos",
                    (_, false) => "agora (até desconectar)",
                };
                format!("{verbo} o dispositivo USB \"{nome}\" (nº {id}) {quando}")
            }
        }
    }

    // A camada da mudança, quando ela tem uma
    pub fn camada(&self) -> Option<Camada> {
        match self {
            Mudanca::AbrirPorta { camada, .. }
            | Mudanca::FecharPorta { camada, .. }
            | Mudanca::AbrirServico { camada, .. }
            | Mudanca::FecharServico { camada, .. }
            | Mudanca::MoverInterface { camada, .. }
            | Mudanca::MoverSource { camada, .. } => Some(*camada),
            _ => None,
        }
    }
}


// O valor do LogDenied em português
pub fn nome_log(valor: &str) -> &str {
    match valor {
        "off" => "desligado",
        "all" => "tudo",
        "unicast" => "só o endereçado a este PC",
        "broadcast" => "só broadcast",
        "multicast" => "só multicast",
        outro => outro,
    }
}
// #endregion

// #region Desfazer
impl Mudanca {
    // A mudança que desfaz esta; None quando não há como desfazer (recarregar)
    pub fn inverso(&self) -> Option<Mudanca> {
        Some(match self.clone() {
            Mudanca::AbrirPorta {
                zona,
                porta,
                camada,
            } => Mudanca::FecharPorta {
                zona,
                porta,
                camada,
            },
            Mudanca::FecharPorta {
                zona,
                porta,
                camada,
            } => Mudanca::AbrirPorta {
                zona,
                porta,
                camada,
            },
            Mudanca::AbrirServico {
                zona,
                servico,
                camada,
            } => Mudanca::FecharServico {
                zona,
                servico,
                camada,
            },
            Mudanca::FecharServico {
                zona,
                servico,
                camada,
            } => Mudanca::AbrirServico {
                zona,
                servico,
                camada,
            },
            Mudanca::MoverInterface {
                interface,
                de,
                para,
                camada,
            } => {
                // Veio de "seguir a zona padrão": o inverso tira a interface da zona (para = "")
                Mudanca::MoverInterface {
                    interface,
                    de: para,
                    para: de,
                    camada,
                }
            }
            Mudanca::MoverSource {
                source,
                de,
                para,
                camada,
            } => Mudanca::MoverSource {
                source,
                de: para,
                para: de,
                camada,
            },
            Mudanca::Panico { ligar } => Mudanca::Panico { ligar: !ligar },
            Mudanca::LogNegados { de, para } => Mudanca::LogNegados { de: para, para: de },
            Mudanca::Recarregar => return None,
            Mudanca::Ssh { ligar, no_boot } => Mudanca::Ssh { ligar: !ligar, no_boot },
            Mudanca::SshDefinir { de, para } => Mudanca::SshDefinir { de: para, para: de },
            Mudanca::Unidade { unit, nome, de, para } => Mudanca::Unidade { unit, nome, de: para, para: de },
            Mudanca::Usb { id, nome, de, para, permanente } => Mudanca::Usb {
                id,
                nome,
                de: para,
                para: de,
                permanente,
            },
        })
    }
}

// O lote que desfaz um lote: os inversos, na ordem contrária (None se algum não tem inverso)
pub fn inverso_do_lote(lote: &[Mudanca]) -> Option<Vec<Mudanca>> {
    lote.iter().rev().map(Mudanca::inverso).collect()
}
// #endregion
