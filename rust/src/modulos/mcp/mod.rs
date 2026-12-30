//! Servidor MCP do Muralha: um assistente de IA pode LER o estado (firewall, USB, SSH,
//! bloqueios, Vigia) e PROPOR mudanças. Nada é aplicado por aqui: a proposta vira um pedido
//! pendente que o dono revisa e aplica na tela do Muralha (com o polkit pedindo a senha).
//!
//! - Desligado por padrão; o interruptor fica na seção "Assistente (MCP)".
//! - Só stdio (`muralha --mcp`): nenhuma porta aberta.
//! - Toda chamada entra no registro de auditoria (só acrescenta; o MCP não apaga nem lê).
//! - Texto que vem de logs e de repositórios sai marcado como dado não confiável.

/// Preferência (ligado/desligado), registro de auditoria e fila de propostas, em arquivos.
pub mod arquivos;

/// As ferramentas: definição, validação dos argumentos e execução (sem nada de rede).
pub mod ferramentas;

/// O transporte stdio com o SDK oficial (`rmcp`).
pub mod servidor;
