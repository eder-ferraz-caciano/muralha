//! SSH: o estado do sshd (pelo systemd, por D-Bus) e ligar/desligar com o polkit.

/// O estado do SSH como o app mostra.
pub mod modelo;

/// Leitura e escrita pelo systemd (`org.freedesktop.systemd1`).
pub mod systemd;

/// Sessões abertas agora (logind): quem entrou pelo SSH.
pub mod sessoes;
