//! Abertura da janela: no Wayland, se o compositor não mostrar a janela em 5 s (a GPU travava
//! no AuraFetch), o app se reabre pelo X11 (Xwayland). Mesmo vigia do AuraFetch, enxuto.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

// #region Estado
/// A janela principal já tiquetaqueou.
static JANELA_VIVA: AtomicBool = AtomicBool::new(false);
/// Quanto esperar antes de cair para o X11.
pub const PRAZO_JANELA: Duration = Duration::from_secs(5);
/// Marca da reabertura (evita laço).
const MARCA_X11: &str = "MURALHA_CAIU_PARA_X11";
// #endregion

// #region Vigia
// Avisa que a janela abriu (o timer da janela principal chama)
pub fn janela_abriu() {
    JANELA_VIVA.store(true, Ordering::SeqCst);
}

// No Wayland com X11 disponível, reabre pelo X11 se a janela não abrir no prazo
pub fn vigiar_abertura() {
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    let x11 = std::env::var_os("DISPLAY").is_some();
    if !wayland || !x11 || std::env::var_os(MARCA_X11).is_some() {
        return;
    }
    std::thread::spawn(|| {
        std::thread::sleep(PRAZO_JANELA);
        if JANELA_VIVA.load(Ordering::SeqCst) {
            return;
        }
        eprintln!("muralha[erro] o Wayland não abriu a janela em 5 s; reabrindo pelo X11");
        if let Ok(exe) = std::env::current_exe() {
            let args: Vec<String> = std::env::args().skip(1).collect();
            let filho = std::process::Command::new(exe)
                .args(args)
                .env_remove("WAYLAND_DISPLAY")
                .env(MARCA_X11, "1")
                .spawn();
            if filho.is_ok() {
                std::process::exit(0);
            }
        }
    });
}
// #endregion
