//! O painel de proteção do PC: leituras do sistema (sem root) e a nota geral.

/// O que o painel sabe do sistema.
pub mod modelo;

/// As leituras: portas escutando, SELinux, Secure Boot, disco, tela, compartilhamentos.
pub mod leitura;

/// A nota geral e os itens com ação de 1 clique.
pub mod nota;
