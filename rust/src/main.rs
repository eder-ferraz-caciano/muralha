//! Muralha: o ponto de entrada do desktop.
// Sem console no Windows quando publicado
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Abre o app (com o vigia do Wayland)
fn main() -> Result<(), aylis::Error> {
    muralha::compartilhado::janela::vigiar_abertura();
    muralha::app()?.run()
}
