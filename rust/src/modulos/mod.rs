//! A lógica do Muralha por assunto, sem tela.

/// Modelo, porta (trait) e adaptadores do firewall (D-Bus real e falso).
pub mod firewall;

/// As mudanças, a validação da entrada e o risco de cada uma.
pub mod mudancas;

/// Painel de saúde: alcance das zonas e achados.
pub mod saude;

/// Histórico das mudanças feitas pelo app, com desfazer.
pub mod historico;

/// Presets seguros.
pub mod presets;

/// Tentativas bloqueadas lidas do journal.
pub mod bloqueios;

/// Dispositivos USB pelo USBGuard: lista, permitir e bloquear.
pub mod usb;

/// Servidor SSH: estado pelo systemd, ligar e desligar.
pub mod ssh;

/// Painel de proteção: leituras do sistema e a nota geral.
pub mod protecao;

/// Vigia: repositórios e dependências, execução automática, integridade, ClamAV.
pub mod vigia;

/// Servidor MCP: leitura para um assistente de IA e propostas que o dono aprova na tela.
pub mod mcp;
