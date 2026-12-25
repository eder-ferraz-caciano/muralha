//! Muralha: o aplicativo. Criado pela IDE do Aylis (o código é seu; o que a IDE refaz fica
//! em `generated/`).

/// O que a IDE gera: as structs dos forms, o acesso tipado e o registro (e os arquivos
/// dos forms, em `src/forms/`).
#[rustfmt::skip]
#[path = "../generated/mod.rs"]
pub mod generated;

/// O que mais de uma tela usa (firewall em uso, janela, textos).
pub mod compartilhado;

/// A lógica por assunto, sem tela.
pub mod modulos;

/// Cria o aplicativo: tema, idioma, assets e os forms marcados como "criar no início",
/// com os handlers de todos os forms registrados.
///
/// No desenvolvimento os arquivos vêm da pasta do projeto; no aplicativo publicado,
/// de dentro do executável.
pub fn app() -> Result<aylis::Application, aylis::Error> {
    let mut app = aylis::Application::bundled(aylis::include_project!())?;
    generated::register(&mut app.ui);
    Ok(app)
}

/// O app para os testes e fotos: simulação e histórico numa pasta temporária.
pub fn app_de_teste() -> Result<aylis::Application, aylis::Error> {
    // Apaga pastas de testes de execuções que já terminaram
    if let Ok(entradas) = std::fs::read_dir(std::env::temp_dir()) {
        for e in entradas.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let pid = n.strip_prefix("muralha-testes-").or_else(|| n.strip_prefix("muralha-teste-vigia-tela-"));
            if pid.and_then(|p| p.parse::<u32>().ok()).is_some_and(|p| p != std::process::id() && !std::path::Path::new(&format!("/proc/{p}")).exists()) {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }
    modulos::historico::historico::usar_pasta(
        std::env::temp_dir().join(format!("muralha-testes-{}", std::process::id())),
    );
    compartilhado::conexao::usar_simulacao();
    app()
}

/// Android: a NativeActivity carrega a biblioteca e chama esta função.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android: aylis::platform::android::AndroidApp) {
    aylis::run_android(android, app);
}

/// Navegador: a página chama esta função depois de carregar o WebAssembly.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn aylis_start() {
    aylis::run_web(app);
}
