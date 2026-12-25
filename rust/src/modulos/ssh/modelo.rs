//! O estado do servidor SSH (sshd) deste PC.

// #region Tipos
/// O que se quer do SSH: rodando agora e ligando sozinho no boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub struct AlvoSsh {
    pub ativo: bool,
    pub no_boot: bool,
}

/// O que o app sabe do sshd sem root.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoSsh {
    /// O pacote openssh-server está instalado (a unit existe).
    pub instalado: bool,
    /// Rodando agora.
    pub ativo: bool,
    /// Liga sozinho quando o PC inicia.
    pub no_boot: bool,
    /// A porta 22 está escutando (TCP, IPv4 ou IPv6).
    pub escuta_22: bool,
    /// Há chave cadastrada em ~/.ssh/authorized_keys (entrar sem senha).
    pub tem_chave: bool,
    /// A configuração (/etc/ssh/sshd_config) dá para ler sem root.
    pub config_legivel: bool,
    /// Erro de leitura, se houve (texto para leigo).
    pub erro: String,
}

impl EstadoSsh {
    // O estado atual como alvo (para montar a mudança e o desfazer)
    pub fn alvo(&self) -> AlvoSsh {
        AlvoSsh { ativo: self.ativo, no_boot: self.no_boot }
    }

    // A simulação: instalado, desligado, sem chave (como o PC de exemplo)
    pub fn exemplo() -> Self {
        EstadoSsh {
            instalado: true,
            ativo: false,
            no_boot: false,
            escuta_22: false,
            tem_chave: false,
            config_legivel: false,
            erro: String::new(),
        }
    }
}
// #endregion
