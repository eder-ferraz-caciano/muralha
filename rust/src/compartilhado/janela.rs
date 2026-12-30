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
// Segura a trava de instância única (fica presa até o processo sair); falso se já há outra aberta
pub fn instancia_unica() -> bool {
    let pasta = crate::modulos::vigia::config::pasta();
    let _ = std::fs::create_dir_all(&pasta);
    let Ok(f) = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(pasta.join("muralha.lock")) else {
        return true; // sem como travar, não impede o uso
    };
    // A reabertura pelo X11 espera o processo do Wayland sair e soltar a trava
    let tentativas = if std::env::var_os(MARCA_X11).is_some() { 50 } else { 1 };
    for i in 0..tentativas {
        if f.try_lock().is_ok() {
            static TRAVA: std::sync::OnceLock<std::fs::File> = std::sync::OnceLock::new();
            let _ = TRAVA.set(f);
            return true;
        }
        if i + 1 < tentativas {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    false
}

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
