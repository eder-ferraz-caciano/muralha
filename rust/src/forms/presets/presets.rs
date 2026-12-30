//! Tela de Presets: receitas seguras. A prévia mostra o lote montado sobre o estado atual;
//! "Revisar e aplicar" leva à mesma confirmação das outras ações.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::texto::{marca, md};
use crate::compartilhado::{confirmacao, conexao};
use crate::generated::FrmPresets;
use crate::modulos::firewall::modelo::Estado;
use crate::modulos::presets::presets::{PRESETS, montar};

// #region Estado
/// A tela não guarda estado próprio.
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPresets {
    // Mostra o preset escolhido
    pub fn lstPresets_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox) {
        if let Some(estado) = conexao::ultimo() {
            mostrar_detalhe(ui, &estado);
        }
    }

    // Digitou a porta: refaz a prévia
    pub fn edtPortaPreset_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, _value: String) {
        if let Some(estado) = conexao::ultimo() {
            mostrar_previa(ui, &estado);
        }
    }

    // Abre a confirmação com o lote do preset
    pub fn btnAplicarPreset_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(estado) = conexao::ultimo() else {
            return;
        };
        let Some(preset) = escolhido(ui) else {
            return;
        };
        let porta = self.edtPortaPreset.text(ui);
        match montar(preset.id, &estado, &porta) {
            Ok(lote) => confirmacao::pedir(ui, preset.titulo, lote, None),
            Err(erro) => crate::compartilhado::avisos::erro(ui, preset.titulo, &erro),
        }
    }

    // A seção apareceu: desenha com o último estado lido
    pub fn frmPresets_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(estado) = conexao::ultimo() {
            mostrar(ui, &estado);
        }
    }
}
// #endregion

// #region Montagem
// O preset escolhido na lista
fn escolhido(ui: &Ui) -> Option<crate::modulos::presets::presets::Preset> {
    let t = FrmPresets::components(ui)?;
    usize::try_from(t.lstPresets.item_index(ui)).ok().and_then(|i| PRESETS.get(i).copied())
}

// Redesenha a lista (uma vez) e o detalhe
pub fn mostrar(ui: &mut Ui, estado: &Estado) {
    let Some(t) = FrmPresets::components(ui) else {
        return;
    };
    if t.lstPresets.items(ui).is_empty() {
        let itens: Vec<String> = PRESETS.iter().map(|p| p.titulo.to_string()).collect();
        t.lstPresets.set_items(ui, &itens);
        t.lstPresets.set_item_index(ui, 0);
    }
    mostrar_detalhe(ui, estado);
}

// Título, descrição, campo de porta e prévia
fn mostrar_detalhe(ui: &mut Ui, estado: &Estado) {
    let (Some(t), Some(preset)) = (FrmPresets::components(ui), escolhido(ui)) else {
        return;
    };
    t.lblPresetTitulo.set_text(ui, preset.titulo);
    t.lblPresetDescricao.set_text(ui, preset.descricao);
    t.pnlPresetPorta.set_visible(ui, preset.pede_porta);
    mostrar_previa(ui, estado);
}

// O lote que o preset faria agora, com o risco de cada passo
fn mostrar_previa(ui: &mut Ui, estado: &Estado) {
    let (Some(t), Some(preset)) = (FrmPresets::components(ui), escolhido(ui)) else {
        return;
    };
    let porta = t.edtPortaPreset.text(ui);
    if preset.pede_porta && porta.trim().is_empty() {
        t.mdPrevia.set_text(ui, "Digite a porta acima para ver o que muda.");
        t.btnAplicarPreset.set_enabled(ui, false);
        t.btnAplicarPreset.set_hint(ui, "Digite a porta primeiro");
        return;
    }
    match montar(preset.id, estado, &porta) {
        Ok(lote) => {
            let mut texto = String::new();
            // O mesmo cálculo da confirmação (cada passo sobre o estado depois dos anteriores)
            let (_, riscos) = crate::modulos::mudancas::risco::risco_do_lote(estado, &lote);
            for (m, r) in lote.iter().zip(riscos) {
                texto += &format!("- {} {}: {} — {}\n", marca(r.nivel), r.nivel.nome(), md(&m.descricao()), md(&r.texto));
            }
            t.mdPrevia.set_text(ui, texto);
            t.btnAplicarPreset.set_enabled(ui, true);
            t.btnAplicarPreset.set_hint(ui, "Abre a confirmação com o texto exato e o risco");
        }
        Err(erro) => {
            t.mdPrevia.set_text(ui, format!("_{}_", md(&erro)));
            t.btnAplicarPreset.set_enabled(ui, false);
            t.btnAplicarPreset.set_hint(ui, erro.as_str());
        }
    }
}
// #endregion
