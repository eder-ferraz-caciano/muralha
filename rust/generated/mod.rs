//! O que a IDE do Aylis refaz a cada "Gerar código" (não edite): o acesso tipado aos
//! componentes, a struct de cada form e o registro. O código dos forms é seu, em
//! `src/forms/`.

use aylis::prelude::Ui;

pub mod components;
pub use components::*;

#[path = "../src/forms/principal.rs"]
pub mod principal;

#[path = "../src/forms/saude/saude.rs"]
pub mod saude_saude;

#[path = "../src/forms/zonas/zonas.rs"]
pub mod zonas_zonas;

#[path = "../src/forms/acoes/acoes.rs"]
pub mod acoes_acoes;

#[path = "../src/forms/presets/presets.rs"]
pub mod presets_presets;

#[path = "../src/forms/historico/historico.rs"]
pub mod historico_historico;

#[path = "../src/forms/bloqueios/bloqueios.rs"]
pub mod bloqueios_bloqueios;

#[path = "../src/forms/usb/usb.rs"]
pub mod usb_usb;

#[path = "../src/forms/ssh/ssh.rs"]
pub mod ssh_ssh;

#[path = "../src/forms/vigia/vigia.rs"]
pub mod vigia_vigia;

#[path = "../src/forms/mcp/mcp.rs"]
pub mod mcp_mcp;

#[path = "../src/forms/protecao/protecao.rs"]
pub mod protecao_protecao;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler("frmPrincipal.frmPrincipal_show", aylis::prelude::instances::form_handler(FrmPrincipal::frmPrincipal_show));
    ui.register_handler("frmPrincipal.tmrJanela_timer", aylis::prelude::instances::form_handler(FrmPrincipal::tmrJanela_timer));
    ui.register_handler("frmPrincipal.tmrUsb_timer", aylis::prelude::instances::form_handler(FrmPrincipal::tmrUsb_timer));
    ui.register_handler("frmPrincipal.tmrVoltaUsb_timer", aylis::prelude::instances::form_handler(FrmPrincipal::tmrVoltaUsb_timer));
    ui.register_handler("frmPrincipal.mcpQa_error", aylis::prelude::instances::form_handler(FrmPrincipal::mcpQa_error));
    ui.register_handler("frmPrincipal.navSecoes_change", aylis::prelude::instances::form_handler(FrmPrincipal::navSecoes_change));
    ui.register_handler("frmPrincipal.btnAtualizar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnAtualizar_click));
    ui.register_handler("frmPrincipal.btnUsbNovoBloquear_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnUsbNovoBloquear_click));
    ui.register_handler("frmPrincipal.btnUsbNovoSempre_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnUsbNovoSempre_click));
    ui.register_handler("frmPrincipal.btnUsbNovoUmaVez_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnUsbNovoUmaVez_click));
    ui.register_handler("frmPrincipal.btnConfirmar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnConfirmar_click));
    ui.register_handler("frmPrincipal.btnCancelar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnCancelar_click));
    ui.register_handler("frmPrincipal.chkEntendi_change", aylis::prelude::instances::form_handler(FrmPrincipal::chkEntendi_change));
    ui.register_form_class("frmSaude", FrmSaude::bind);
    ui.register_handler("frmSaude.frmSaude_show", aylis::prelude::instances::form_handler(FrmSaude::frmSaude_show));
    ui.register_form_class("frmZonas", FrmZonas::bind);
    ui.register_handler("frmZonas.frmZonas_show", aylis::prelude::instances::form_handler(FrmZonas::frmZonas_show));
    ui.register_handler("frmZonas.swtSemUso_change", aylis::prelude::instances::form_handler(FrmZonas::swtSemUso_change));
    ui.register_handler("frmZonas.lstZonas_change", aylis::prelude::instances::form_handler(FrmZonas::lstZonas_change));
    ui.register_form_class("frmAcoes", FrmAcoes::bind);
    ui.register_handler("frmAcoes.frmAcoes_show", aylis::prelude::instances::form_handler(FrmAcoes::frmAcoes_show));
    ui.register_handler("frmAcoes.segAcao_change", aylis::prelude::instances::form_handler(FrmAcoes::segAcao_change));
    ui.register_handler("frmAcoes.cmbZona_change", aylis::prelude::instances::form_handler(FrmAcoes::cmbZona_change));
    ui.register_handler("frmAcoes.cmbItem_change", aylis::prelude::instances::form_handler(FrmAcoes::cmbItem_change));
    ui.register_handler("frmAcoes.btnRevisar_click", aylis::prelude::instances::form_handler(FrmAcoes::btnRevisar_click));
    ui.register_handler("frmAcoes.btnPanico_click", aylis::prelude::instances::form_handler(FrmAcoes::btnPanico_click));
    ui.register_handler("frmAcoes.btnRecarregar_click", aylis::prelude::instances::form_handler(FrmAcoes::btnRecarregar_click));
    ui.register_handler("frmAcoes.btnLog_click", aylis::prelude::instances::form_handler(FrmAcoes::btnLog_click));
    ui.register_form_class("frmPresets", FrmPresets::bind);
    ui.register_handler("frmPresets.frmPresets_show", aylis::prelude::instances::form_handler(FrmPresets::frmPresets_show));
    ui.register_handler("frmPresets.lstPresets_change", aylis::prelude::instances::form_handler(FrmPresets::lstPresets_change));
    ui.register_handler("frmPresets.edtPortaPreset_change", aylis::prelude::instances::form_handler(FrmPresets::edtPortaPreset_change));
    ui.register_handler("frmPresets.btnAplicarPreset_click", aylis::prelude::instances::form_handler(FrmPresets::btnAplicarPreset_click));
    ui.register_form_class("frmHistorico", FrmHistorico::bind);
    ui.register_handler("frmHistorico.frmHistorico_show", aylis::prelude::instances::form_handler(FrmHistorico::frmHistorico_show));
    ui.register_handler("frmHistorico.lstHistorico_change", aylis::prelude::instances::form_handler(FrmHistorico::lstHistorico_change));
    ui.register_handler("frmHistorico.btnDesfazer_click", aylis::prelude::instances::form_handler(FrmHistorico::btnDesfazer_click));
    ui.register_form_class("frmBloqueios", FrmBloqueios::bind);
    ui.register_handler("frmBloqueios.frmBloqueios_show", aylis::prelude::instances::form_handler(FrmBloqueios::frmBloqueios_show));
    ui.register_handler("frmBloqueios.btnLerJournal_click", aylis::prelude::instances::form_handler(FrmBloqueios::btnLerJournal_click));
    ui.register_form_class("frmUsb", FrmUsb::bind);
    ui.register_handler("frmUsb.frmUsb_show", aylis::prelude::instances::form_handler(FrmUsb::frmUsb_show));
    ui.register_handler("frmUsb.lstUsb_change", aylis::prelude::instances::form_handler(FrmUsb::lstUsb_change));
    ui.register_handler("frmUsb.btnUsbBloquear_click", aylis::prelude::instances::form_handler(FrmUsb::btnUsbBloquear_click));
    ui.register_handler("frmUsb.btnUsbSempre_click", aylis::prelude::instances::form_handler(FrmUsb::btnUsbSempre_click));
    ui.register_handler("frmUsb.btnUsbUmaVez_click", aylis::prelude::instances::form_handler(FrmUsb::btnUsbUmaVez_click));
    ui.register_form_class("frmSsh", FrmSsh::bind);
    ui.register_handler("frmSsh.frmSsh_show", aylis::prelude::instances::form_handler(FrmSsh::frmSsh_show));
    ui.register_handler("frmSsh.btnSshCasa_click", aylis::prelude::instances::form_handler(FrmSsh::btnSshCasa_click));
    ui.register_handler("frmSsh.btnSshBoot_click", aylis::prelude::instances::form_handler(FrmSsh::btnSshBoot_click));
    ui.register_handler("frmSsh.btnSshLigar_click", aylis::prelude::instances::form_handler(FrmSsh::btnSshLigar_click));
    ui.register_form_class("frmVigia", FrmVigia::bind);
    ui.register_handler("frmVigia.frmVigia_show", aylis::prelude::instances::form_handler(FrmVigia::frmVigia_show));
    ui.register_handler("frmVigia.tmrVigia_timer", aylis::prelude::instances::form_handler(FrmVigia::tmrVigia_timer));
    ui.register_handler("frmVigia.segVigia_change", aylis::prelude::instances::form_handler(FrmVigia::segVigia_change));
    ui.register_handler("frmVigia.lstAvisos_change", aylis::prelude::instances::form_handler(FrmVigia::lstAvisos_change));
    ui.register_handler("frmVigia.btnExaminar_click", aylis::prelude::instances::form_handler(FrmVigia::btnExaminar_click));
    ui.register_handler("frmVigia.btnExaminarTudo_click", aylis::prelude::instances::form_handler(FrmVigia::btnExaminarTudo_click));
    ui.register_handler("frmVigia.btnInspecionar_click", aylis::prelude::instances::form_handler(FrmVigia::btnInspecionar_click));
    ui.register_handler("frmVigia.swtInternet_change", aylis::prelude::instances::form_handler(FrmVigia::swtInternet_change));
    ui.register_handler("frmVigia.btnPastas_click", aylis::prelude::instances::form_handler(FrmVigia::btnPastas_click));
    ui.register_handler("frmVigia.lstRepos_change", aylis::prelude::instances::form_handler(FrmVigia::lstRepos_change));
    ui.register_handler("frmVigia.btnDesativar_click", aylis::prelude::instances::form_handler(FrmVigia::btnDesativar_click));
    ui.register_handler("frmVigia.btnInvestigar_click", aylis::prelude::instances::form_handler(FrmVigia::btnInvestigar_click));
    ui.register_handler("frmVigia.btnAprovar_click", aylis::prelude::instances::form_handler(FrmVigia::btnAprovar_click));
    ui.register_handler("frmVigia.chkVigiaEntendi_change", aylis::prelude::instances::form_handler(FrmVigia::chkVigiaEntendi_change));
    ui.register_handler("frmVigia.btnReativar_click", aylis::prelude::instances::form_handler(FrmVigia::btnReativar_click));
    ui.register_handler("frmVigia.btnFotografar_click", aylis::prelude::instances::form_handler(FrmVigia::btnFotografar_click));
    ui.register_handler("frmVigia.lstMudancas_change", aylis::prelude::instances::form_handler(FrmVigia::lstMudancas_change));
    ui.register_handler("frmVigia.btnIntegridade_click", aylis::prelude::instances::form_handler(FrmVigia::btnIntegridade_click));
    ui.register_handler("frmVigia.btnClam_click", aylis::prelude::instances::form_handler(FrmVigia::btnClam_click));
    ui.register_form_class("frmMcp", FrmMcp::bind);
    ui.register_handler("frmMcp.frmMcp_show", aylis::prelude::instances::form_handler(FrmMcp::frmMcp_show));
    ui.register_handler("frmMcp.tmrMcp_timer", aylis::prelude::instances::form_handler(FrmMcp::tmrMcp_timer));
    ui.register_handler("frmMcp.swtMcp_change", aylis::prelude::instances::form_handler(FrmMcp::swtMcp_change));
    ui.register_handler("frmMcp.btnRevisar_click", aylis::prelude::instances::form_handler(FrmMcp::btnRevisar_click));
    ui.register_handler("frmMcp.btnRecusar_click", aylis::prelude::instances::form_handler(FrmMcp::btnRecusar_click));
    ui.register_handler("frmMcp.lstPropostas_change", aylis::prelude::instances::form_handler(FrmMcp::lstPropostas_change));
    ui.register_form_class("frmProtecao", FrmProtecao::bind);
    ui.register_handler("frmProtecao.frmProtecao_show", aylis::prelude::instances::form_handler(FrmProtecao::frmProtecao_show));
    ui.register_handler("frmProtecao.btnAbrirSoftware_click", aylis::prelude::instances::form_handler(FrmProtecao::btnAbrirSoftware_click));
    ui.register_handler("frmProtecao.btnVerAtualizacoes_click", aylis::prelude::instances::form_handler(FrmProtecao::btnVerAtualizacoes_click));
    ui.register_handler("frmProtecao.btnFazerItem_click", aylis::prelude::instances::form_handler(FrmProtecao::btnFazerItem_click));
    ui.register_handler("frmProtecao.lstItens_change", aylis::prelude::instances::form_handler(FrmProtecao::lstItens_change));
}
