//! Avisos rápidos (toasts) no canto da janela principal, usados por todas as telas.

use aylis::prelude::*;

use crate::generated::FrmPrincipal;

// #region Avisos
// Aviso de sucesso que some em 3 s
pub fn sucesso(ui: &mut Ui, titulo: &str, texto: &str) {
    mostrar(ui, titulo, texto, ToastKind::Success, 3000);
}

// Aviso de erro que fica 7 s
pub fn erro(ui: &mut Ui, titulo: &str, texto: &str) {
    mostrar(ui, titulo, texto, ToastKind::Error, 7000);
}

// Empilha o aviso no ToastStack do frmPrincipal (sem a janela, só registra no stderr)
fn mostrar(ui: &mut Ui, titulo: &str, texto: &str, tipo: ToastKind, prazo_ms: i64) {
    eprintln!("muralha[aviso] {titulo}: {texto}");
    if let Some(principal) = FrmPrincipal::components(ui) {
        let _ = principal.tstAvisos.show(ui, titulo, texto, tipo, prazo_ms);
    }
}
// #endregion
