//! Janela principal: trilho de seções, cabeçalho com o selo do firewall em uso e a caixa de
//! confirmação comum a todas as ações.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::{confirmacao, janela, telas};
use crate::generated::FrmPrincipal;

// #region Estado
/// Título e descrição de cada seção, na ordem do trilho.
pub const SECOES: [(&str, &str); 11] = [
    ("Saúde", "O que está exposto à internet e o que só a rede de casa alcança"),
    ("Zonas", "Cada zona, quem está nela e o que libera (agora e permanente)"),
    ("Ações", "Abrir ou fechar portas e serviços, mover interfaces e origens, pânico e recarga"),
    ("Presets", "Receitas seguras prontas, revisadas antes de aplicar"),
    ("Histórico", "Mudanças feitas pelo Muralha, com desfazer"),
    ("Bloqueios", "Tentativas de entrada recusadas, lidas do registro do sistema, o journal (só leitura)"),
    ("USB", "Dispositivos USB: permitir uma vez, sempre ou bloquear (pelo USBGuard)"),
    ("SSH", "Acesso remoto ao terminal: estado real, quem alcança e ligar/desligar"),
    ("Vigia", "Repositórios e dependências suspeitos, o que roda sozinho, integridade e antivírus"),
    ("Assistente", "Servidor MCP: um assistente de IA lê o Muralha e só propõe mudanças; você aprova aqui"),
    ("Proteção", "A nota geral do PC e o que melhorar, com ação de 1 clique e desfazer"),
];

/// O estado do form.
#[derive(Default)]
pub struct Data {
    /// O primeiro tique do timer já avisou o vigia da janela.
    janela_avisada: bool,
}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPrincipal {
    // #region Abertura
    // Abre na Saúde e lê o firewall
    pub fn frmPrincipal_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        // Abre no painel de Proteção (a visão geral do PC)
        let inicio = SECOES.len() as i64 - 1;
        self.navSecoes.set_item_index(ui, inicio);
        self.pilhaSecoes.set_tab_index(ui, inicio);
        self.mostrar_cabecalho(ui, inicio);
        // O servidor de QA (127.0.0.1) só liga na simulação e com o token: nunca no firewall real
        let tem_token = std::env::var("MURALHA_QA_TOKEN").is_ok_and(|t| !t.trim().is_empty());
        if tem_token && crate::compartilhado::conexao::simulacao_pedida() {
            self.mcpQa.set_active(ui, true);
        }
        telas::recarregar(ui);
    }

    // Avisa o vigia do Wayland que a janela abriu e mantém a confirmação no meio
    pub fn tmrJanela_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        if !self.data.janela_avisada {
            self.data.janela_avisada = true;
            janela::janela_abriu();
        }
        // A seção aberta fica sempre visível no menu (a janela pode ter encolhido ou a faixa do USB aberto)
        menu_mostra_secao(ui);
        if confirmacao::aberta() {
            confirmacao::centralizar(ui);
        }
    }
    // Confere se chegou USB novo
    pub fn tmrUsb_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        crate::generated::usb_usb::conferir(ui);
        crate::generated::mcp_mcp::conferir_interruptor(ui);
        // Proposta nova do assistente: avisa uma vez, em qualquer seção
        static VISTAS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);
        let agora = crate::generated::mcp_mcp::pendentes();
        let antes = VISTAS.swap(agora, std::sync::atomic::Ordering::SeqCst);
        if antes != usize::MAX && agora > antes {
            crate::compartilhado::avisos::sucesso(ui, "Proposta do assistente", "Veja em \"Assistente\": nada é aplicado sem você.");
        }
    }

    // Um segundo da volta automática do teclado/mouse
    pub fn tmrVoltaUsb_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        crate::generated::usb_usb::tique_volta(ui);
    }

    // Aviso de USB: permitir uma vez (ou manter bloqueado, na volta automática)
    pub fn btnUsbNovoUmaVez_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        crate::generated::usb_usb::responder_aviso(ui, Some((crate::modulos::usb::modelo::Politica::Permitir, false)));
    }

    // Aviso de USB: permitir sempre
    pub fn btnUsbNovoSempre_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        crate::generated::usb_usb::responder_aviso(ui, Some((crate::modulos::usb::modelo::Politica::Permitir, true)));
    }

    // Aviso de USB: manter bloqueado (ou desfazer agora, na volta automática)
    pub fn btnUsbNovoBloquear_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        crate::generated::usb_usb::desfazer_volta(ui);
    }
    // #endregion

    // #region Navegação
    // Troca a seção mostrada
    pub fn navSecoes_change(&mut self, ui: &mut Ui, _sender: crate::generated::NavigationRail, value: i64) {
        if value >= 0 {
            // A confirmação é da seção em que foi aberta: trocar de seção cancela
            if confirmacao::aberta() {
                confirmacao::cancelar(ui);
            }
            self.pilhaSecoes.set_tab_index(ui, value);
            self.mostrar_cabecalho(ui, value);
        }
    }

    // Título e descrição da seção aberta
    fn mostrar_cabecalho(&self, ui: &mut Ui, indice: i64) {
        let (titulo, descricao) = usize::try_from(indice)
            .ok()
            .and_then(|i| SECOES.get(i).copied())
            .unwrap_or(("", ""));
        self.lblTitulo.set_text(ui, titulo);
        self.lblDescricao.set_text(ui, descricao);
    }

    // Lê o firewall de novo
    pub fn btnAtualizar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        telas::recarregar(ui);
    }
    // #endregion

    // #region Confirmação
    // Aplica o lote revisado
    pub fn btnConfirmar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        confirmacao::confirmar(ui);
    }

    // Fecha a confirmação sem aplicar
    pub fn btnCancelar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        confirmacao::cancelar(ui);
    }

    // "Entendi o risco" libera o botão de aplicar
    pub fn chkEntendi_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        confirmacao::ciencia(ui, value);
    }
    // #endregion

    // O servidor de QA não ligou: registra no stderr (sem a variável, é o esperado)
    pub fn mcpQa_error(&mut self, ui: &mut Ui, _sender: crate::generated::McpServer, value: String) {
        eprintln!("muralha-qa: {value}");
        crate::compartilhado::avisos::erro(ui, "Servidor de QA não ligou", &value);
    }
}

// Volta à seção pelo índice (usado pelos testes e pelas fotos)
// Rola o menu lateral até a seção escolhida, se ela estiver fora da vista
pub fn menu_mostra_secao(ui: &mut Ui) {
    let Some(p) = FrmPrincipal::components(ui) else {
        return;
    };
    let i = p.navSecoes.item_index(ui).max(0) as f64;
    let altura_item = p.navSecoes.height(ui) / SECOES.len() as f64;
    let (topo, base) = (i * altura_item, (i + 1.0) * altura_item);
    let (pos, vista) = (p.scrSecoes.scroll_position(ui), p.scrSecoes.height(ui));
    if topo < pos {
        p.scrSecoes.set_scroll_position(ui, topo);
    } else if base > pos + vista {
        p.scrSecoes.set_scroll_position(ui, base - vista);
    }
}

pub fn ir_para(ui: &mut Ui, indice: i64) {
    if let Some(p) = FrmPrincipal::components(ui) {
        if confirmacao::aberta() {
            confirmacao::cancelar(ui);
        }
        p.navSecoes.set_item_index(ui, indice);
        p.pilhaSecoes.set_tab_index(ui, indice);
        let (titulo, descricao) = SECOES[indice.clamp(0, SECOES.len() as i64 - 1) as usize];
        p.lblTitulo.set_text(ui, titulo);
        p.lblDescricao.set_text(ui, descricao);
    }
    menu_mostra_secao(ui);
}
