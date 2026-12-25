//! Vigia: repositórios e dependências suspeitos, programas que rodam sozinhos, integridade do
//! sistema e ClamAV opcional. Só lê; nunca executa nada dos repositórios analisados.

/// O aviso comum (nível, evidência e "por que importa").
pub mod modelo;

/// Varredura de um repositório: git, editores, npm, Cargo, pip, gradle e binários.
pub mod projetos;

/// Heurísticas de código ofuscado e de typosquat, e a lista de pacotes conhecidos.
pub mod heuristicas;

/// Varredura incremental das pastas vigiadas (só repositórios novos ou alterados).
pub mod varredura;

/// Execução automática: fotografia inicial e diferenças.
pub mod autoexec;

/// Desativar um item de execução automática (real ou falso).
pub mod desativar;

/// Integridade dos pacotes (`rpm -Va`) filtrada.
pub mod integridade;

/// ClamAV sob demanda, só se já estiver instalado.
pub mod clamav;

/// Consulta opcional ao OSV (só nome e versão).
pub mod osv;

/// Cenário de exemplo (testes e simulação), inofensivo.
pub mod demo;

/// O que a tela pede (examinar, fotografar, aprovar, desativar), sem tela.
pub mod servico;

/// Preferências do Vigia (pastas, OSV ligado).
pub mod config;
