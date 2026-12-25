//! Os dispositivos USB como o app os mostra.

use serde::{Deserialize, Serialize};

// #region Tipos
/// O que o USBGuard faz com o dispositivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Politica {
    Permitir,
    #[default]
    Bloquear,
    Rejeitar,
}

impl Politica {
    // O nome em português
    pub fn nome(self) -> &'static str {
        match self {
            Politica::Permitir => "permitido",
            Politica::Bloquear => "bloqueado",
            Politica::Rejeitar => "rejeitado",
        }
    }

    // O número do `applyDevicePolicy` (0 permitir, 1 bloquear, 2 rejeitar)
    pub fn codigo(self) -> u32 {
        match self {
            Politica::Permitir => 0,
            Politica::Bloquear => 1,
            Politica::Rejeitar => 2,
        }
    }
}

/// Um dispositivo ligado agora.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dispositivo {
    pub id: u32,
    pub nome: String,
    /// `vendor:product`, ex.: 046d:c52b
    pub codigo: String,
    pub porta: String,
    /// As classes das interfaces, ex.: 03:01:01
    pub interfaces: Vec<String>,
    pub politica: Politica,
    /// Está na lista de permitidos (regra permanente).
    pub na_lista: bool,
}

impl Dispositivo {
    // Tem interface de teclado ou mouse (HID, classe 03)?
    pub fn hid(&self) -> bool {
        self.interfaces.iter().any(|i| i.starts_with("03:"))
    }

    // Teclado/mouse de verdade: HID sem armazenamento junto (o BadUSB não conta)
    pub fn entrada_confiavel(&self) -> bool {
        self.hid() && !self.armazenamento()
    }

    // Tem armazenamento (classe 08)?
    pub fn armazenamento(&self) -> bool {
        self.interfaces.iter().any(|i| i.starts_with("08:"))
    }

    // Tem rede (classe 02 ou e0, wireless)?
    pub fn rede(&self) -> bool {
        self.interfaces.iter().any(|i| i.starts_with("02:") || i.starts_with("e0:"))
    }

    // O que o dispositivo diz ser, em palavras
    pub fn tipo(&self) -> String {
        let mut v = Vec::new();
        if self.interfaces.iter().any(|i| i == "03:01:01") {
            v.push("teclado");
        }
        if self.interfaces.iter().any(|i| i == "03:01:02") {
            v.push("mouse");
        }
        if self.hid() && v.is_empty() {
            v.push("controle (HID)");
        }
        if self.armazenamento() {
            v.push("armazenamento (pendrive/disco)");
        }
        if self.rede() {
            v.push("placa de rede");
        }
        if self.interfaces.iter().any(|i| i.starts_with("0e:")) {
            v.push("câmera");
        }
        if self.interfaces.iter().any(|i| i.starts_with("01:")) {
            v.push("áudio");
        }
        if v.is_empty() {
            v.push("outro");
        }
        v.join(" + ")
    }
}

/// O que o app sabe do USB.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoUsb {
    /// O USBGuard responde no D-Bus.
    pub disponivel: bool,
    /// Por que não está disponível (texto para leigo).
    pub motivo: String,
    pub dispositivos: Vec<Dispositivo>,
}

impl EstadoUsb {
    // O dispositivo pelo id
    pub fn dispositivo(&self, id: u32) -> Option<&Dispositivo> {
        self.dispositivos.iter().find(|d| d.id == id)
    }

    // Quantos teclados/mouses estão permitidos agora
    pub fn hids_permitidos(&self) -> usize {
        self.dispositivos
            .iter()
            .filter(|d| d.entrada_confiavel() && d.politica == Politica::Permitir)
            .count()
    }

    // A simulação: receptor de teclado/mouse, webcam e um pendrive novo bloqueado
    pub fn exemplo() -> Self {
        let d = |id, nome: &str, codigo: &str, porta: &str, interfaces: &[&str], politica, na_lista| Dispositivo {
            id,
            nome: nome.into(),
            codigo: codigo.into(),
            porta: porta.into(),
            interfaces: interfaces.iter().map(|s| s.to_string()).collect(),
            politica,
            na_lista,
        };
        EstadoUsb {
            disponivel: true,
            motivo: String::new(),
            dispositivos: vec![
                d(1, "USB Receiver", "046d:c52b", "1-3", &["03:01:01", "03:01:02", "03:00:00"], Politica::Permitir, true),
                d(2, "Integrated Camera", "04f2:b6d9", "1-5", &["0e:01:00", "0e:02:00"], Politica::Permitir, true),
                d(3, "USB Keyboard", "1a2c:2124", "1-4", &["03:01:01"], Politica::Permitir, true),
                d(7, "Cruzer Blade", "0781:5567", "2-1", &["08:06:50"], Politica::Bloquear, false),
                d(8, "Flash Drive (diz ser teclado)", "abcd:1234", "2-2", &["08:06:50", "03:01:01"], Politica::Bloquear, false),
            ],
        }
    }
}
// #endregion
