//! O formato do estado lido do firewalld: só dados (DTOs), sem comportamento de domínio.

use serde::{Deserialize, Serialize};

// #region Camada
/// Onde a mudança vale: agora (runtime), depois do reboot (permanente) ou nos dois.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Camada {
    Runtime,
    Permanente,
    Ambas,
}

impl Camada {
    // Nome em português simples, para a tela
    pub fn nome(self) -> &'static str {
        match self {
            Camada::Runtime => "agora (até reiniciar)",
            Camada::Permanente => "permanente (vale depois de recarregar/reiniciar)",
            Camada::Ambas => "agora e permanente",
        }
    }

    // A camada inclui o runtime?
    pub fn tem_runtime(self) -> bool {
        matches!(self, Camada::Runtime | Camada::Ambas)
    }

    // A camada inclui o permanente?
    pub fn tem_permanente(self) -> bool {
        matches!(self, Camada::Permanente | Camada::Ambas)
    }
}
// #endregion

// #region Porta
/// Uma porta (ou faixa) com protocolo: `8080/tcp`, `1025-65535/tcp`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Porta {
    pub porta: String,
    pub protocolo: String,
}

impl Porta {
    // Atalho para montar uma porta
    pub fn nova(porta: &str, protocolo: &str) -> Self {
        Self {
            porta: porta.to_string(),
            protocolo: protocolo.to_string(),
        }
    }

    // Texto curto `8080/tcp`
    pub fn texto(&self) -> String {
        format!("{}/{}", self.porta, self.protocolo)
    }
}
// #endregion

// #region Zona
/// O que uma zona libera, numa camada (runtime ou permanente).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigZona {
    pub target: String,
    pub servicos: Vec<String>,
    pub portas: Vec<Porta>,
    pub protocolos: Vec<String>,
    pub portas_origem: Vec<Porta>,
    pub encaminhamentos: Vec<String>,
    pub regras_ricas: Vec<String>,
    pub masquerade: bool,
    pub forward: bool,
    pub interfaces: Vec<String>,
    pub sources: Vec<String>,
}

/// Uma zona com as duas camadas.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Zona {
    pub nome: String,
    pub titulo: String,
    pub descricao: String,
    pub runtime: ConfigZona,
    pub permanente: ConfigZona,
}
// #endregion

// #region Estado
/// Tudo que o app sabe do firewall num instante.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Estado {
    pub versao: String,
    pub zona_padrao: String,
    pub panico: bool,
    pub log_negados: String,
    pub zonas: Vec<Zona>,
    pub servicos_conhecidos: Vec<String>,
    /// Os dispositivos USB vistos pelo USBGuard (vazio se ele não está instalado).
    pub usb: crate::modulos::usb::modelo::EstadoUsb,
    /// O servidor SSH (sshd) pelo systemd.
    pub ssh: crate::modulos::ssh::modelo::EstadoSsh,
    /// SELinux, disco, tela, portas escutando, compartilhamentos.
    pub protecao: crate::modulos::protecao::modelo::EstadoProtecao,
}

impl Estado {
    // A zona pelo nome
    pub fn zona(&self, nome: &str) -> Option<&Zona> {
        self.zonas.iter().find(|z| z.nome == nome)
    }

    // Zonas ativas no runtime (com interface ou source), na ordem lida
    pub fn zonas_ativas(&self) -> Vec<&Zona> {
        self.zonas
            .iter()
            .filter(|z| !z.runtime.interfaces.is_empty() || !z.runtime.sources.is_empty())
            .collect()
    }

    // A zona em que a interface está no runtime
    pub fn zona_da_interface(&self, interface: &str) -> Option<&str> {
        self.zonas
            .iter()
            .find(|z| z.runtime.interfaces.iter().any(|i| i == interface))
            .map(|z| z.nome.as_str())
    }

    // A zona em que a source está no runtime
    pub fn zona_da_source(&self, source: &str) -> Option<&str> {
        self.zonas
            .iter()
            .find(|z| z.runtime.sources.iter().any(|s| s == source))
            .map(|z| z.nome.as_str())
    }
}
// #endregion
