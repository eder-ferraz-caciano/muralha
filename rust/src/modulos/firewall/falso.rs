//! Adaptador falso: um firewalld em memória com o estado de um PC de exemplo. Todo teste de
//! mutação passa por aqui; o firewall real nunca é tocado no desenvolvimento.

use crate::modulos::firewall::modelo::{Camada, ConfigZona, Estado, Porta, Zona};
use crate::modulos::firewall::porta::Firewall;
use crate::modulos::mudancas::mudanca::Mudanca;

// #region Estado inicial
/// O firewall falso e o que ele já recebeu.
pub struct FirewallFalso {
    pub estado: Estado,
    pub aplicadas: Vec<Mudanca>,
    /// Faz a próxima mudança número N (a partir de 0) falhar, para testar o lote.
    pub falhar_na: Option<usize>,
    /// Na simulação do app: um pendrive "chega" depois de N leituras do USB (0 = nunca).
    pub chegada_usb: u32,
}

// Uma camada de zona com o essencial
fn config(target: &str, servicos: &[&str], portas: &[(&str, &str)]) -> ConfigZona {
    ConfigZona {
        target: target.into(),
        servicos: servicos.iter().map(|s| s.to_string()).collect(),
        portas: portas.iter().map(|(p, t)| Porta::nova(p, t)).collect(),
        forward: true,
        ..Default::default()
    }
}

// Zona com runtime igual ao permanente
fn zona(nome: &str, titulo: &str, descricao: &str, cfg: ConfigZona) -> Zona {
    Zona {
        nome: nome.into(),
        titulo: titulo.into(),
        descricao: descricao.into(),
        runtime: cfg.clone(),
        permanente: cfg,
    }
}

impl FirewallFalso {
    // O estado igual ao do PC de exemplo em 24/12/2026 (lido pelo D-Bus)
    pub fn exemplo() -> Self {
        let mut fedora = config("default", &["dhcpv6-client", "mdns"], &[]);
        fedora.interfaces = vec!["wlp2s0".into()];
        let mut casa = config(
            "default",
            &["ssh", "mdns", "samba-client", "dhcpv6-client"],
            &[("1025-65535", "tcp")],
        );
        casa.sources = vec!["192.168.50.0/24".into()];
        let mut docker = config("ACCEPT", &[], &[]);
        docker.interfaces = vec![
            "br-1a2b3c4d5e6f".into(),
            "br-6f5e4d3c2b1a".into(),
            "docker0".into(),
        ];
        let simples = |nome: &str, titulo: &str, target: &str, servicos: &[&str]| {
            zona(nome, titulo, "", config(target, servicos, &[]))
        };
        let estado = Estado {
            usb: crate::modulos::usb::modelo::EstadoUsb::exemplo(),
            ssh: crate::modulos::ssh::modelo::EstadoSsh::exemplo(),
            protecao: crate::modulos::protecao::modelo::EstadoProtecao::exemplo(),
            versao: "2.5.2 (simulação)".into(),
            zona_padrao: "FedoraWorkstation".into(),
            panico: false,
            log_negados: "off".into(),
            zonas: vec![
                zona(
                    "FedoraWorkstation",
                    "Fedora Workstation",
                    "Recusa entradas não pedidas nas portas 1 a 1024, salvo serviços escolhidos.",
                    fedora,
                ),
                zona(
                    "home",
                    "Home",
                    "Para a rede de casa: só as conexões escolhidas entram.",
                    casa,
                ),
                zona("docker", "docker", "Zona das bridges do Docker.", docker),
                simples("public", "Public", "default", &["ssh", "dhcpv6-client"]),
                simples("trusted", "Trusted", "ACCEPT", &[]),
                simples("drop", "Drop", "DROP", &[]),
                simples("block", "Block", "%%REJECT%%", &[]),
                simples("work", "Work", "default", &["ssh", "dhcpv6-client"]),
            ],
            servicos_conhecidos: [
                "dhcpv6-client",
                "mdns",
                "samba-client",
                "samba",
                "ssh",
                "http",
                "https",
                "cockpit",
                "kdeconnect",
                "vnc-server",
                "rdp",
                "postgresql",
                "mysql",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        };
        Self {
            estado,
            aplicadas: Vec::new(),
            falhar_na: None,
            chegada_usb: 0,
        }
    }
}
// #endregion

// #region Aplicação
// Uma camada de uma zona, para mexer
fn camada_mut<'a>(
    estado: &'a mut Estado,
    zona: &str,
    runtime: bool,
) -> Result<&'a mut ConfigZona, String> {
    let z = estado
        .zonas
        .iter_mut()
        .find(|z| z.nome == zona)
        .ok_or_else(|| format!("INVALID_ZONE: {zona}"))?;
    Ok(if runtime {
        &mut z.runtime
    } else {
        &mut z.permanente
    })
}

// Põe o item na lista (erro se já está)
fn por<T: PartialEq>(lista: &mut Vec<T>, item: T, nome: &str) -> Result<(), String> {
    if lista.contains(&item) {
        return Err(format!("ALREADY_ENABLED: {nome}"));
    }
    lista.push(item);
    Ok(())
}

// Tira o item da lista (erro se não está)
fn tirar<T: PartialEq>(lista: &mut Vec<T>, item: &T, nome: &str) -> Result<(), String> {
    let antes = lista.len();
    lista.retain(|x| x != item);
    if lista.len() == antes {
        return Err(format!("NOT_ENABLED: {nome}"));
    }
    Ok(())
}

// Aplica a mudança numa camada só
pub(crate) fn aplicar_camada(estado: &mut Estado, mudanca: &Mudanca, runtime: bool) -> Result<(), String> {
    match mudanca {
        Mudanca::AbrirPorta { zona, porta, .. } => por(
            &mut camada_mut(estado, zona, runtime)?.portas,
            porta.clone(),
            &porta.texto(),
        ),
        Mudanca::FecharPorta { zona, porta, .. } => tirar(
            &mut camada_mut(estado, zona, runtime)?.portas,
            porta,
            &porta.texto(),
        ),
        Mudanca::AbrirServico { zona, servico, .. } => por(
            &mut camada_mut(estado, zona, runtime)?.servicos,
            servico.clone(),
            servico,
        ),
        Mudanca::FecharServico { zona, servico, .. } => tirar(
            &mut camada_mut(estado, zona, runtime)?.servicos,
            servico,
            servico,
        ),
        Mudanca::MoverInterface {
            interface, para, ..
        } => {
            if !para.is_empty() {
                camada_mut(estado, para, runtime)?;
            }
            for z in &mut estado.zonas {
                let c = if runtime {
                    &mut z.runtime
                } else {
                    &mut z.permanente
                };
                c.interfaces.retain(|i| i != interface);
            }
            if !para.is_empty() {
                camada_mut(estado, para, runtime)?.interfaces.push(interface.clone());
            }
            Ok(())
        }
        Mudanca::MoverSource { source, para, .. } => {
            if !para.is_empty() {
                camada_mut(estado, para, runtime)?;
            }
            for z in &mut estado.zonas {
                let c = if runtime {
                    &mut z.runtime
                } else {
                    &mut z.permanente
                };
                c.sources.retain(|s| s != source);
            }
            if !para.is_empty() {
                camada_mut(estado, para, runtime)?
                    .sources
                    .push(source.clone());
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

impl FirewallFalso {
    // O do app em simulação: igual ao exemplo, com um pendrive que chega em ~10 s
    pub fn da_simulacao() -> Self {
        let mut f = Self::exemplo();
        f.chegada_usb = 4;
        f
    }
}

impl Firewall for FirewallFalso {
    // Uma cópia do estado em memória
    fn ler(&self) -> Result<Estado, String> {
        Ok(self.estado.clone())
    }

    // O USB da memória; na simulação do app, um pendrive novo chega depois de umas leituras
    fn ler_usb(&mut self) -> crate::modulos::usb::modelo::EstadoUsb {
        if self.chegada_usb > 0 {
            self.chegada_usb -= 1;
            if self.chegada_usb == 0 {
                self.estado.usb.dispositivos.push(crate::modulos::usb::modelo::Dispositivo {
                    id: 12,
                    nome: "Ultra USB 3.0".into(),
                    codigo: "0781:5581".into(),
                    porta: "2-3".into(),
                    interfaces: vec!["08:06:50".into()],
                    politica: crate::modulos::usb::modelo::Politica::Bloquear,
                    na_lista: false,
                });
            }
        }
        self.estado.usb.clone()
    }

    // Aplica como o firewalld: runtime, permanente ou os dois
    fn aplicar(&mut self, mudanca: &Mudanca) -> Result<(), String> {
        if self.falhar_na == Some(self.aplicadas.len()) {
            self.falhar_na = None;
            return Err("Simulação: falha pedida pelo teste".into());
        }
        let mut novo = self.estado.clone();
        match mudanca {
            Mudanca::Panico { ligar } => {
                if novo.panico == *ligar {
                    return Err(if *ligar {
                        "ALREADY_ENABLED: panic mode".into()
                    } else {
                        "NOT_ENABLED: panic mode".into()
                    });
                }
                novo.panico = *ligar;
            }
            Mudanca::LogNegados { para, .. } => novo.log_negados = para.clone(),
            Mudanca::Unidade { unit, para, .. } => {
                let c = novo
                    .protecao
                    .compartilhamentos
                    .iter_mut()
                    .find(|c| c.unit == *unit)
                    .ok_or("Simulação: serviço desconhecido")?;
                c.ativo = para.ativo;
                c.no_boot = para.no_boot;
                if unit == "smb.service" {
                    escuta_simulada(&mut novo.protecao, 445, para.ativo, "do sistema");
                }
                if unit == "avahi-daemon.service" {
                    novo.protecao.escutando.retain(|e| !(e.protocolo == "udp" && e.porta == 5353));
                    if para.ativo {
                        novo.protecao.escutando.push(crate::modulos::protecao::modelo::Escuta {
                            protocolo: "udp".into(),
                            porta: 5353,
                            so_local: false,
                            processo: "do sistema".into(),
                        });
                        novo.protecao.escutando.sort_by_key(|e| (e.so_local, e.porta));
                    }
                }
            }
            Mudanca::SshDefinir { para, .. } => {
                if !novo.ssh.instalado {
                    return Err("Simulação: o servidor SSH não está instalado".into());
                }
                novo.ssh.ativo = para.ativo;
                novo.ssh.escuta_22 = para.ativo;
                escuta_simulada(&mut novo.protecao, 22, para.ativo, "do sistema");
                novo.ssh.no_boot = para.no_boot;
            }
            Mudanca::Ssh { ligar, no_boot } => {
                if !novo.ssh.instalado {
                    return Err("Simulação: o servidor SSH não está instalado".into());
                }
                novo.ssh.ativo = *ligar;
                novo.ssh.escuta_22 = *ligar;
                if *no_boot {
                    novo.ssh.no_boot = *ligar;
                }
            }
            Mudanca::Usb { id, para, permanente, .. } => {
                let d = novo
                    .usb
                    .dispositivos
                    .iter_mut()
                    .find(|d| d.id == *id)
                    .ok_or("Simulação: o dispositivo USB foi desconectado")?;
                d.politica = *para;
                if *permanente {
                    d.na_lista = *para == crate::modulos::usb::modelo::Politica::Permitir;
                }
            }
            Mudanca::Recarregar => {
                for z in &mut novo.zonas {
                    let interfaces = z.runtime.interfaces.clone();
                    z.runtime = z.permanente.clone();
                    // As interfaces do NetworkManager ficam onde estão no reload
                    z.runtime.interfaces = interfaces;
                }
            }
            _ => {
                let camada = mudanca.camada().unwrap_or(Camada::Runtime);
                if camada.tem_runtime() {
                    aplicar_camada(&mut novo, mudanca, true)?;
                }
                if camada.tem_permanente() {
                    aplicar_camada(&mut novo, mudanca, false)?;
                }
            }
        }
        self.estado = novo;
        self.aplicadas.push(mudanca.clone());
        Ok(())
    }

    // Selo da tela
    fn origem(&self) -> &'static str {
        "simulação"
    }
}
// #endregion

// Simulação: põe ou tira um programa escutando na porta tcp
fn escuta_simulada(p: &mut crate::modulos::protecao::modelo::EstadoProtecao, porta: u16, ligar: bool, processo: &str) {
    p.escutando.retain(|e| !(e.protocolo == "tcp" && e.porta == porta));
    if ligar {
        p.escutando.push(crate::modulos::protecao::modelo::Escuta {
            protocolo: "tcp".into(),
            porta,
            so_local: false,
            processo: processo.into(),
        });
        p.escutando.sort_by_key(|e| (e.so_local, e.porta));
    }
}
