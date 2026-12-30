//! Muralha: o ponto de entrada do desktop.
// Sem console no Windows quando publicado
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Abre o app (com o vigia do Wayland)
fn main() -> std::process::ExitCode {
    // `muralha --mcp`: o servidor MCP por stdio (sem janela, só leitura)
    if std::env::args().nth(1).as_deref() == Some("--mcp") {
        return muralha::modulos::mcp::servidor::rodar();
    }
    // Uma janela só: duas instâncias brigariam pelos mesmos dados (histórico, fila do assistente)
    if !muralha::compartilhado::janela::instancia_unica() {
        eprintln!("muralha: o Muralha já está aberto. Use a janela que já existe.");
        return std::process::ExitCode::FAILURE;
    }
    muralha::compartilhado::janela::vigiar_abertura();
    match muralha::app().and_then(|a| a.run()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("muralha: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
