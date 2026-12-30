//! A tela de confirmação, comum a todas as ações: mostra exatamente o que muda e o risco,
//! pede "Entendi o risco" quando é ALTO ou CRÍTICO, aplica em segundo plano e anota no
//! histórico.

use std::sync::Mutex;

use aylis::prelude::handles::Handle;
use aylis::prelude::*;

use crate::compartilhado::texto::{marca, md};
use crate::compartilhado::{avisos, conexao, telas};
use crate::generated::{BannerStyle, FrmPrincipal};
use crate::modulos::mudancas::mudanca::Mudanca;
use crate::modulos::mudancas::risco::risco_do_lote;
use crate::modulos::saude::exposicao::Nivel;

// #region Pendente
/// O lote esperando o "Aplicar".
#[derive(Clone)]
struct Pendente {
    titulo: String,
    lote: Vec<Mudanca>,
    desfaz: Option<u64>,
    pede_ciencia: bool,
}

static PENDENTE: Mutex<Option<Pendente>> = Mutex::new(None);

// O lote pendente (cópia)
fn pendente() -> Option<Pendente> {
    PENDENTE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

// Troca o lote pendente
fn guardar(p: Option<Pendente>) {
    *PENDENTE.lock().unwrap_or_else(|e| e.into_inner()) = p;
}

// Há uma confirmação aberta?
pub fn aberta() -> bool {
    pendente().is_some() || APLICANDO.load(std::sync::atomic::Ordering::SeqCst)
}

/// Um lote está sendo aplicado (a caixa continua aberta).
static APLICANDO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
// #endregion

// #region Texto
// O Markdown da confirmação: cada mudança com o risco dela
pub fn detalhe(titulo: &str, lote: &[Mudanca]) -> (Nivel, String) {
    let estado = conexao::ultimo().unwrap_or_default();
    let (pior, riscos) = risco_do_lote(&estado, lote);
    // O título só aparece quando diz algo além do único item
    let mut texto = if lote.len() == 1 && lote[0].descricao() == titulo {
        String::new()
    } else {
        format!("**{}**\n\n", md(titulo))
    };
    for (i, (m, r)) in lote.iter().zip(&riscos).enumerate() {
        texto += &format!(
            "{}. {}\n\n   {} **{}** — {}\n\n",
            i + 1,
            md(&m.descricao()),
            marca(r.nivel),
            r.nivel.nome(),
            md(&r.texto)
        );
    }
    let desfazer = if crate::modulos::mudancas::mudanca::inverso_do_lote(lote).is_some() {
        "Dá para desfazer depois em **Histórico**."
    } else {
        "**Não tem desfazer automático** (recarregar descarta o que só valia agora)."
    };
    texto += &format!(
        "---\n\n{desfazer} Se o sistema pedir, a senha vai na janela do próprio Fedora (o Muralha nunca vê a senha)."
    );
    (pior, texto)
}
// #endregion

// #region Abrir e fechar
// Abre a confirmação do lote (desfaz: o registro que este lote desfaz)
pub fn pedir(ui: &mut Ui, titulo: &str, lote: Vec<Mudanca>, desfaz: Option<u64>) {
    let Some(p) = FrmPrincipal::components(ui) else {
        return;
    };
    if lote.is_empty() {
        avisos::erro(ui, "Nada a aplicar", "O lote está vazio.");
        return;
    }
    // Agora/permanente: só onde faz diferença (vale para Ações, presets, Proteção e desfazer)
    let lote = match crate::compartilhado::conexao::ultimo() {
        Some(e) => crate::modulos::mudancas::precondicao::ajustar_camadas(&e, lote),
        None => lote,
    };
    if aberta() {
        return;
    }
    // O que já está feito (ou sumiu) não chega a ser oferecido
    let estado = conexao::ultimo().unwrap_or_default();
    if let Err(motivo) = crate::modulos::mudancas::precondicao::lote_aplicavel(&estado, &lote) {
        avisos::erro(ui, "Não dá para aplicar", &motivo);
        return;
    }
    let (pior, texto) = detalhe(titulo, &lote);
    let pede_ciencia = pior <= Nivel::Alto;
    let so_usb = lote.iter().all(|m| matches!(m, Mudanca::Usb { .. }));
    let bloqueia = lote.iter().any(|m| matches!(m, Mudanca::Usb { para, .. } if *para != crate::modulos::usb::modelo::Politica::Permitir));
    p.lblConfTitulo.set_text(
        ui,
        if so_usb {
            "Confirmar mudança no USB"
        } else if lote.iter().all(|m| matches!(m, Mudanca::Ssh { .. } | Mudanca::SshDefinir { .. })) {
            "Confirmar mudança no SSH"
        } else if lote.iter().all(|m| matches!(m, Mudanca::Unidade { .. })) {
            "Confirmar mudança num serviço do sistema"
        } else {
            "Confirmar mudança no firewall"
        },
    );
    p.bnrConfRisco
        .set_title(ui, format!("Risco {}", pior.nome()));
    p.bnrConfRisco.set_text(
        ui,
        match pior {
            Nivel::Critico if so_usb && bloqueia => "Isso pode travar o seu teclado/mouse. Leia e marque \"Entendi o risco\" para liberar.",
            Nivel::Critico if so_usb => "Isso pode deixar um dispositivo perigoso agir neste PC. Leia e marque \"Entendi o risco\" para liberar.",
            Nivel::Alto if so_usb => "Este dispositivo pode digitar, clicar ou criar rede neste PC. Marque \"Entendi o risco\" para liberar.",
            Nivel::Critico => "Isso pode deixar a internet entrar neste PC. Leia cada item e marque \"Entendi o risco\" para liberar.",
            Nivel::Alto => "Isso expõe algo à internet ou corta a rede. Marque \"Entendi o risco\" para liberar.",
            Nivel::Medio => "Merece atenção: confira o que cada item abaixo muda.",
            _ => "Mudança de baixo risco.",
        },
    );
    p.bnrConfRisco.set_style(
        ui,
        match pior {
            Nivel::Critico | Nivel::Alto => BannerStyle::Danger,
            Nivel::Medio => BannerStyle::Warning,
            _ => BannerStyle::Success,
        },
    );
    p.mdConfDetalhe.set_text(ui, texto);
    p.chkEntendi.set_checked(ui, false);
    p.chkEntendi.set_visible(ui, pede_ciencia);
    p.btnConfirmar.set_enabled(ui, !pede_ciencia);
    p.btnConfirmar.set_text(ui, "Aplicar mudança");
    p.btnCancelar.set_enabled(ui, true);
    guardar(Some(Pendente {
        titulo: titulo.into(),
        lote,
        desfaz,
        pede_ciencia,
    }));
    travar_fundo(ui, true);
    centralizar(ui);
    p.pnlConfirmacao.set_visible(ui, true);
    p.btnCancelar.set_focus(ui);
}

// Com a caixa aberta, o resto da janela não responde (a caixa é modal)
fn travar_fundo(ui: &mut Ui, travar: bool) {
    if let Some(p) = FrmPrincipal::components(ui) {
        p.navSecoes.set_enabled(ui, !travar);
        p.pilhaSecoes.set_enabled(ui, !travar);
        p.btnAtualizar.set_enabled(ui, !travar);
    }
}

// Põe a caixa no meio da janela, sem passar da altura dela
pub fn centralizar(ui: &mut Ui) {
    if let Some(p) = FrmPrincipal::components(ui) {
        let (lj, aj) = (p.form.width(ui), p.form.height(ui));
        p.pnlConfirmacao
            .set_height(ui, 500.0_f64.min(aj - 40.0).max(300.0));
        let (lc, ac) = (p.pnlConfirmacao.width(ui), p.pnlConfirmacao.height(ui));
        p.pnlConfirmacao.set_left(ui, ((lj - lc) / 2.0).max(0.0));
        p.pnlConfirmacao.set_top(ui, ((aj - ac) / 2.0).max(0.0));
    }
}

// Fecha sem aplicar
pub fn cancelar(ui: &mut Ui) {
    guardar(None);
    crate::generated::mcp_mcp::depois_de_cancelar();
    travar_fundo(ui, false);
    if let Some(p) = FrmPrincipal::components(ui) {
        p.pnlConfirmacao.set_visible(ui, false);
    }
}

// O "Entendi o risco" mudou: libera o botão
pub fn ciencia(ui: &mut Ui, marcado: bool) {
    if let (Some(p), Some(pend)) = (FrmPrincipal::components(ui), pendente()) {
        p.btnConfirmar
            .set_enabled(ui, !pend.pede_ciencia || marcado);
    }
}
// #endregion

// #region Aplicar
// Aplica o lote pendente em segundo plano (o polkit pode pedir a senha nesse meio tempo)
pub fn confirmar(ui: &mut Ui) {
    let (Some(p), Some(pend)) = (FrmPrincipal::components(ui), pendente()) else {
        return;
    };
    if pend.pede_ciencia && !p.chkEntendi.checked(ui) {
        return;
    }
    // Tira o pendente já: um segundo clique não manda de novo
    guardar(None);
    APLICANDO.store(true, std::sync::atomic::Ordering::SeqCst);
    p.btnConfirmar.set_enabled(ui, false);
    p.btnCancelar.set_enabled(ui, false);
    p.btnConfirmar.set_text(ui, "Aplicando…");
    let lote = pend.lote.clone();
    let antes = conexao::ultimo().unwrap_or_default();
    let trabalho = move || conexao::aplicar(&pend.titulo, &pend.lote, pend.desfaz);
    ui.background(p.form.id(), trabalho, move |ui, resultado| {
        APLICANDO.store(false, std::sync::atomic::Ordering::SeqCst);
        travar_fundo(ui, false);
        p.pnlConfirmacao.set_visible(ui, false);
        match resultado {
            Ok((registro, estado)) => {
                telas::mostrar_todas(ui, &estado, &registro.origem);
                avisos::sucesso(ui, "Mudança aplicada", &registro.titulo);
                crate::generated::usb_usb::depois_de_aplicar(ui, &antes, &lote, registro.id);
                crate::generated::mcp_mcp::depois_de_aplicar(ui);
            }
            Err(erro) => {
                crate::generated::mcp_mcp::depois_de_cancelar();
                avisos::erro(ui, "A mudança não foi aplicada", &erro);
                telas::recarregar(ui);
            }
        }
    });
}
// #endregion
