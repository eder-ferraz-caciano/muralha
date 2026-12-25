//! Adaptador real: fala com o firewalld pela API D-Bus oficial (`org.fedoraproject.FirewallD1`).
//! Leitura direta; escrita com a flag de autorização interativa, para o polkit do sistema
//! pedir a senha. Nada de shell, nada de sudo.

use std::collections::HashMap;

use zbus::blocking::{Connection, Proxy};
use zbus::proxy::MethodFlags;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

use crate::modulos::firewall::modelo::{ConfigZona, Estado, Porta, Zona};
use crate::modulos::firewall::porta::Firewall;
use crate::modulos::mudancas::mudanca::Mudanca;

// #region Constantes
const DESTINO: &str = "org.fedoraproject.FirewallD1";
const CAMINHO: &str = "/org/fedoraproject/FirewallD1";
const CAMINHO_CONFIG: &str = "/org/fedoraproject/FirewallD1/config";
const I_PRINCIPAL: &str = "org.fedoraproject.FirewallD1";
const I_ZONA: &str = "org.fedoraproject.FirewallD1.zone";
const I_CONFIG: &str = "org.fedoraproject.FirewallD1.config";
const I_CONFIG_ZONA: &str = "org.fedoraproject.FirewallD1.config.zone";
/// Variável que libera a escrita real num build de depuração (desenvolvimento).
pub const PERMITIR_ESCRITA: &str = "MURALHA_PERMITIR_ESCRITA";
// #endregion

// #region Conexão
/// O firewalld do sistema, pelo barramento de sistema.
pub struct FirewallDbus {
    conexao: Connection,
}

impl FirewallDbus {
    // Abre o barramento de sistema e confere que o firewalld responde
    pub fn conectar() -> Result<Self, String> {
        let conexao = Connection::system()
            .map_err(|e| format!("Não consegui abrir o D-Bus do sistema: {e}"))?;
        let fw = Self { conexao };
        fw.proxy(CAMINHO, I_PRINCIPAL)?
            .get_property::<String>("state")
            .map_err(|e| {
                format!(
                    "O firewalld não respondeu (está rodando?): {}",
                    traduzir(&e)
                )
            })?;
        Ok(fw)
    }

    // Um proxy sem cache de propriedades
    fn proxy(&self, caminho: &str, interface: &str) -> Result<Proxy<'static>, String> {
        zbus::blocking::proxy::Builder::new(&self.conexao)
            .destination(DESTINO)
            .and_then(|b| b.path(caminho.to_string()))
            .and_then(|b| b.interface(interface.to_string()))
            .map(|b| b.cache_properties(zbus::proxy::CacheProperties::No))
            .and_then(|b| b.build())
            .map_err(|e| format!("D-Bus: {e}"))
    }

    // Chamada de leitura
    fn ler_chamada<B, R>(
        &self,
        caminho: &str,
        interface: &str,
        metodo: &str,
        corpo: &B,
    ) -> Result<R, String>
    where
        B: serde::Serialize + zbus::zvariant::DynamicType,
        R: for<'d> zbus::zvariant::DynamicDeserialize<'d>,
    {
        self.proxy(caminho, interface)?
            .call(metodo, corpo)
            .map_err(|e| traduzir(&e))
    }

    // Chamada de escrita: com autorização interativa (o polkit pede a senha)
    fn escrever<B>(
        &self,
        caminho: &str,
        interface: &str,
        metodo: &str,
        corpo: &B,
    ) -> Result<(), String>
    where
        B: serde::Serialize + zbus::zvariant::DynamicType,
    {
        self.proxy(caminho, interface)?
            .call_with_flags::<_, B, ()>(metodo, MethodFlags::AllowInteractiveAuth.into(), corpo)
            .map(|_| ())
            .map_err(|e| traduzir(&e))
    }

    // O caminho da zona na configuração permanente
    fn caminho_permanente(&self, zona: &str) -> Result<String, String> {
        let caminho: OwnedObjectPath =
            self.ler_chamada(CAMINHO_CONFIG, I_CONFIG, "getZoneByName", &(zona,))?;
        Ok(caminho.as_str().to_string())
    }
}
// #endregion

// #region Leitura
// Lê as configurações de zona (a{sv}) no formato do app
fn ler_config(mapa: &HashMap<String, OwnedValue>) -> ConfigZona {
    let texto = |k: &str| {
        mapa.get(k)
            .and_then(|v| String::try_from(v.try_clone().ok()?).ok())
            .unwrap_or_default()
    };
    let lista = |k: &str| {
        mapa.get(k)
            .and_then(|v| Vec::<String>::try_from(v.try_clone().ok()?).ok())
            .unwrap_or_default()
    };
    let logico = |k: &str| {
        mapa.get(k)
            .and_then(|v| bool::try_from(v.try_clone().ok()?).ok())
            .unwrap_or(false)
    };
    let pares = |k: &str| -> Vec<Porta> {
        mapa.get(k)
            .and_then(|v| Vec::<(String, String)>::try_from(v.try_clone().ok()?).ok())
            .unwrap_or_default()
            .into_iter()
            .map(|(p, t)| Porta::nova(&p, &t))
            .collect()
    };
    let encaminhamentos = mapa
        .get("forward_ports")
        .and_then(|v| Vec::<(String, String, String, String)>::try_from(v.try_clone().ok()?).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|(porta, proto, para_porta, para_ip)| {
            format!(
                "{porta}/{proto} → {}:{}",
                if para_ip.is_empty() {
                    "este PC"
                } else {
                    &para_ip
                },
                if para_porta.is_empty() {
                    &porta
                } else {
                    &para_porta
                }
            )
        })
        .collect();
    ConfigZona {
        target: texto("target"),
        servicos: lista("services"),
        portas: pares("ports"),
        protocolos: lista("protocols"),
        portas_origem: pares("source_ports"),
        encaminhamentos,
        regras_ricas: lista("rules_str"),
        masquerade: logico("masquerade"),
        forward: logico("forward"),
        interfaces: lista("interfaces"),
        sources: lista("sources"),
    }
}

impl FirewallDbus {
    // Uma zona nas duas camadas
    fn ler_zona(&self, nome: &str) -> Result<Zona, String> {
        let runtime: HashMap<String, OwnedValue> =
            self.ler_chamada(CAMINHO, I_ZONA, "getZoneSettings2", &(nome,))?;
        let caminho = self.caminho_permanente(nome)?;
        let permanente: HashMap<String, OwnedValue> =
            self.ler_chamada(&caminho, I_CONFIG_ZONA, "getSettings2", &())?;
        let texto = |k: &str| {
            runtime
                .get(k)
                .and_then(|v| String::try_from(v.try_clone().ok()?).ok())
                .unwrap_or_default()
        };
        Ok(Zona {
            nome: nome.into(),
            titulo: texto("short"),
            descricao: texto("description"),
            runtime: ler_config(&runtime),
            permanente: ler_config(&permanente),
        })
    }
}

impl Firewall for FirewallDbus {
    // Lê tudo pelo D-Bus (só métodos de consulta)
    fn ler(&self) -> Result<Estado, String> {
        let principal = self.proxy(CAMINHO, I_PRINCIPAL)?;
        let versao: String = principal.get_property("version").unwrap_or_default();
        let zona_padrao: String = self.ler_chamada(CAMINHO, I_PRINCIPAL, "getDefaultZone", &())?;
        let panico: bool = self.ler_chamada(CAMINHO, I_PRINCIPAL, "queryPanicMode", &())?;
        let log_negados: String = self.ler_chamada(CAMINHO, I_PRINCIPAL, "getLogDenied", &())?;
        let mut servicos_conhecidos: Vec<String> =
            self.ler_chamada(CAMINHO, I_PRINCIPAL, "listServices", &())?;
        servicos_conhecidos.sort();
        let nomes: Vec<String> = self.ler_chamada(CAMINHO, I_ZONA, "getZones", &())?;
        let zonas = nomes
            .iter()
            .map(|n| self.ler_zona(n))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Estado {
            versao,
            zona_padrao,
            panico,
            log_negados,
            zonas,
            servicos_conhecidos,
            usb: crate::modulos::usb::usbguard::ler(),
            ssh: crate::modulos::ssh::systemd::ler(),
            protecao: crate::modulos::protecao::leitura::ler(),
        })
    }

    // Aplica pelo D-Bus; num build de depuração, recusa sem a variável de liberação
    fn aplicar(&mut self, mudanca: &Mudanca) -> Result<(), String> {
        if cfg!(debug_assertions) && std::env::var(PERMITIR_ESCRITA).as_deref() != Ok("1") {
            return Err(format!(
                "Build de desenvolvimento: a escrita no firewall real está bloqueada. Use MURALHA_SIMULACAO=1 (ou {PERMITIR_ESCRITA}=1 de propósito)."
            ));
        }
        match mudanca {
            Mudanca::Panico { ligar } => {
                let metodo = if *ligar {
                    "enablePanicMode"
                } else {
                    "disablePanicMode"
                };
                self.escrever(CAMINHO, I_PRINCIPAL, metodo, &())
            }
            Mudanca::LogNegados { para, .. } => {
                self.escrever(CAMINHO, I_PRINCIPAL, "setLogDenied", &(para.as_str(),))
            }
            Mudanca::Recarregar => self.escrever(CAMINHO, I_PRINCIPAL, "reload", &()),
            Mudanca::Unidade { unit, de, para, .. } => {
                if !crate::modulos::protecao::modelo::COMPARTILHAMENTOS.iter().any(|(u, _, _)| u == unit) {
                    return Err(format!("O Muralha não mexe na unit {unit}."));
                }
                crate::modulos::ssh::systemd::definir_unit(unit, *de, *para)
            }
            Mudanca::SshDefinir { de, para } => crate::modulos::ssh::systemd::definir(*de, *para),
            Mudanca::Ssh { ligar, no_boot } => crate::modulos::ssh::systemd::aplicar(*ligar, *no_boot),
            Mudanca::Usb { id, para, permanente, .. } => crate::modulos::usb::usbguard::aplicar(*id, *para, *permanente),
            _ => {
                let camada = mudanca
                    .camada()
                    .unwrap_or(crate::modulos::firewall::modelo::Camada::Runtime);
                if camada.tem_runtime() {
                    self.aplicar_runtime(mudanca)?;
                }
                if camada.tem_permanente()
                    && let Err(erro) = self.aplicar_permanente(mudanca)
                {
                    // Volta o runtime para as duas camadas não ficarem diferentes
                    if camada.tem_runtime()
                        && let Some(inverso) = mudanca.inverso()
                    {
                        let _ = self.aplicar_runtime(&inverso);
                    }
                    return Err(format!("{erro} (o \"agora\" foi desfeito)"));
                }
                Ok(())
            }
        }
    }

    // O USB direto do USBGuard
    fn ler_usb(&mut self) -> crate::modulos::usb::modelo::EstadoUsb {
        crate::modulos::usb::usbguard::ler()
    }

    // Selo da tela
    fn origem(&self) -> &'static str {
        "firewalld"
    }
}
// #endregion

// #region Escrita
impl FirewallDbus {
    // A mudança no runtime (interface .zone)
    fn aplicar_runtime(&self, mudanca: &Mudanca) -> Result<(), String> {
        let e = |metodo: &str, corpo: &(&str, &str)| self.escrever(CAMINHO, I_ZONA, metodo, corpo);
        match mudanca {
            Mudanca::AbrirPorta { zona, porta, .. } => self.escrever(
                CAMINHO,
                I_ZONA,
                "addPort",
                &(
                    zona.as_str(),
                    porta.porta.as_str(),
                    porta.protocolo.as_str(),
                    0i32,
                ),
            ),
            Mudanca::FecharPorta { zona, porta, .. } => self.escrever(
                CAMINHO,
                I_ZONA,
                "removePort",
                &(
                    zona.as_str(),
                    porta.porta.as_str(),
                    porta.protocolo.as_str(),
                ),
            ),
            Mudanca::AbrirServico { zona, servico, .. } => self.escrever(
                CAMINHO,
                I_ZONA,
                "addService",
                &(zona.as_str(), servico.as_str(), 0i32),
            ),
            Mudanca::FecharServico { zona, servico, .. } => {
                e("removeService", &(zona.as_str(), servico.as_str()))
            }
            Mudanca::MoverInterface {
                interface, de, para, ..
            } => {
                if para.is_empty() {
                    e("removeInterface", &(de.as_str(), interface.as_str()))
                } else {
                    e("changeZoneOfInterface", &(para.as_str(), interface.as_str()))
                }
            }
            Mudanca::MoverSource {
                source, de, para, ..
            } => {
                if para.is_empty() {
                    e("removeSource", &(de.as_str(), source.as_str()))
                } else {
                    e("changeZoneOfSource", &(para.as_str(), source.as_str()))
                }
            }
            _ => Ok(()),
        }
    }

    // A mudança no permanente (interface .config.zone de cada zona)
    fn aplicar_permanente(&self, mudanca: &Mudanca) -> Result<(), String> {
        let em = |zona: &str, metodo: &str, args: &[&str]| -> Result<(), String> {
            let caminho = self.caminho_permanente(zona)?;
            match args {
                [a] => self.escrever(&caminho, I_CONFIG_ZONA, metodo, &(*a,)),
                [a, b] => self.escrever(&caminho, I_CONFIG_ZONA, metodo, &(*a, *b)),
                _ => Err("argumentos inválidos".into()),
            }
        };
        match mudanca {
            Mudanca::AbrirPorta { zona, porta, .. } => {
                em(zona, "addPort", &[&porta.porta, &porta.protocolo])
            }
            Mudanca::FecharPorta { zona, porta, .. } => {
                em(zona, "removePort", &[&porta.porta, &porta.protocolo])
            }
            Mudanca::AbrirServico { zona, servico, .. } => em(zona, "addService", &[servico]),
            Mudanca::FecharServico { zona, servico, .. } => em(zona, "removeService", &[servico]),
            Mudanca::MoverInterface {
                interface, para, ..
            } => {
                let atual: String = self
                    .ler_chamada(
                        CAMINHO_CONFIG,
                        I_CONFIG,
                        "getZoneOfInterface",
                        &(interface.as_str(),),
                    )
                    .unwrap_or_default();
                if !atual.is_empty() && atual != *para {
                    em(&atual, "removeInterface", &[interface])?;
                }
                if atual != *para && !para.is_empty() {
                    em(para, "addInterface", &[interface])?;
                }
                Ok(())
            }
            Mudanca::MoverSource { source, para, .. } => {
                let atual: String = self
                    .ler_chamada(
                        CAMINHO_CONFIG,
                        I_CONFIG,
                        "getZoneOfSource",
                        &(source.as_str(),),
                    )
                    .unwrap_or_default();
                if !atual.is_empty() && atual != *para {
                    em(&atual, "removeSource", &[source])?;
                }
                if !para.is_empty() && atual != *para {
                    em(para, "addSource", &[source])?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}
// #endregion

// #region Erros
// O erro do D-Bus/firewalld em português
pub fn traduzir(erro: &zbus::Error) -> String {
    let bruto = erro.to_string();
    traduzir_texto(&bruto)
}

// Tradução pelo texto (testável sem D-Bus)
pub fn traduzir_texto(bruto: &str) -> String {
    let casos = [
        (
            "NotAuthorized",
            "Autorização negada ou cancelada na janela de senha do sistema.",
        ),
        ("AccessDenied", "Autorização negada pelo sistema."),
        (
            "ALREADY_ENABLED",
            "Isso já estava assim no firewall (nada a fazer).",
        ),
        (
            "NOT_ENABLED",
            "Isso já não estava ativo no firewall (nada a fazer).",
        ),
        (
            "ZONE_ALREADY_SET",
            "A interface ou origem já está nessa zona.",
        ),
        ("INVALID_PORT", "O firewalld recusou a porta."),
        ("INVALID_SERVICE", "O firewalld não conhece esse serviço."),
        ("INVALID_ZONE", "O firewalld não conhece essa zona."),
        ("INVALID_ADDR", "O firewalld recusou o endereço."),
        ("ZONE_CONFLICT", "Conflito: isso já está em outra zona."),
        ("ServiceUnknown", "O firewalld não está rodando."),
        ("NoReply", "O firewalld não respondeu a tempo."),
    ];
    for (codigo, texto) in casos {
        if bruto.contains(codigo) {
            return format!("{texto} [{}]", bruto.trim());
        }
    }
    format!("Erro do firewalld: {bruto}")
}
// #endregion
