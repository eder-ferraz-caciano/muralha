//! O estado de proteção do PC como o painel mostra.

// #region Tipos
/// Um programa escutando numa porta.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Escuta {
    /// "tcp" ou "udp"
    pub protocolo: String,
    pub porta: u16,
    /// Só neste PC (127.0.0.1 / ::1): ninguém de fora alcança.
    pub so_local: bool,
    /// O nome do programa, ou "do sistema" (processo de outro usuário).
    pub processo: String,
}

/// Um serviço de compartilhamento do sistema (unit do systemd).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Compartilhamento {
    pub unit: String,
    pub nome: String,
    pub o_que: String,
    pub instalado: bool,
    pub ativo: bool,
    pub no_boot: bool,
}

/// Tudo que o painel lê (None = não deu para saber).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoProtecao {
    pub selinux: Option<bool>,
    pub secure_boot: Option<bool>,
    pub disco_cripto: Option<bool>,
    pub bloqueio_tela: Option<bool>,
    /// Segundos sem uso até a tela apagar (0 = nunca).
    pub espera_tela: Option<u32>,
    pub escutando: Vec<Escuta>,
    pub compartilhamentos: Vec<Compartilhamento>,
    /// KDE Connect rodando (programa do usuário, não do sistema).
    pub kdeconnect: bool,
}

/// As units de compartilhamento que o app conhece (e as únicas que ele pode parar).
pub const COMPARTILHAMENTOS: [(&str, &str, &str); 6] = [
    ("smb.service", "Samba", "compartilha pastas deste PC com Windows e outros na rede"),
    ("nmb.service", "Samba (nomes)", "anuncia o nome deste PC para o Samba na rede"),
    ("nfs-server.service", "NFS", "compartilha pastas com outros Linux na rede"),
    ("avahi-daemon.service", "Avahi (mDNS)", "anuncia este PC e acha impressoras e TVs na rede"),
    ("cups.service", "Impressão (CUPS)", "gerencia impressoras; só compartilha se você ligar o compartilhamento"),
    ("cockpit.socket", "Cockpit", "painel de administração deste PC pelo navegador (porta 9090)"),
];

impl EstadoProtecao {
    // A simulação: como o PC de exemplo, mais um Samba ligado e um dev server
    pub fn exemplo() -> Self {
        let comp = |i: usize, ativo: bool, no_boot: bool| {
            let (unit, nome, o_que) = COMPARTILHAMENTOS[i];
            Compartilhamento { unit: unit.into(), nome: nome.into(), o_que: o_que.into(), instalado: true, ativo, no_boot }
        };
        let e = |protocolo: &str, porta, so_local, processo: &str| Escuta {
            protocolo: protocolo.into(),
            porta,
            so_local,
            processo: processo.into(),
        };
        EstadoProtecao {
            selinux: Some(true),
            secure_boot: Some(true),
            disco_cripto: Some(false),
            bloqueio_tela: Some(true),
            espera_tela: Some(300),
            escutando: vec![
                e("tcp", 631, true, "do sistema"),
                e("udp", 5353, false, "do sistema"),
                e("tcp", 445, false, "do sistema"),
                e("tcp", 5173, false, "node"),
                e("tcp", 7371, true, "muralha"),
            ],
            compartilhamentos: vec![
                comp(0, true, true),
                comp(1, false, false),
                comp(2, false, false),
                comp(3, true, true),
                comp(4, true, true),
                comp(5, false, false),
            ],
            kdeconnect: false,
        }
        .ordenado()
    }

    // Programas abertos para fora primeiro, depois pela porta
    fn ordenado(mut self) -> Self {
        self.escutando.sort_by_key(|e| (e.so_local, e.porta));
        self
    }

    // O compartilhamento pela unit
    pub fn compartilhamento(&self, unit: &str) -> Option<&Compartilhamento> {
        self.compartilhamentos.iter().find(|c| c.unit == unit)
    }
}
// #endregion
