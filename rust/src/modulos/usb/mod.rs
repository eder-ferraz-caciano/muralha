//! USB pelo USBGuard (D-Bus `org.usbguard1`): o modelo, a leitura e a escrita.

/// Dispositivo, política e o exemplo da simulação.
pub mod modelo;

/// Leitura e escrita pelo D-Bus do USBGuard, e o texto das regras.
pub mod usbguard;
