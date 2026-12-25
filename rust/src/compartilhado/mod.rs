//! O que mais de uma tela usa.

/// O firewall em uso (real ou simulação) e o último estado lido.
pub mod conexao;

/// Vigia da abertura da janela no Wayland (cai para X11).
pub mod janela;

/// Textos e formatação comuns das telas.
pub mod texto;

/// Avisos rápidos no canto.
pub mod avisos;

/// Tela de confirmação comum a todas as ações.
pub mod confirmacao;

/// Leitura em segundo plano e redesenho das telas.
pub mod telas;
