//! Tela de Histórico: as mudanças que o Muralha aplicou, da mais nova à mais velha, com o
//! desfazer (que passa pela mesma confirmação).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::texto::md;
use crate::compartilhado::{avisos, confirmacao};
use crate::generated::FrmHistorico;
use crate::modulos::historico::historico::{self, Registro};

// #region Estado
/// A tela não guarda estado próprio: lê o arquivo a cada redesenho.
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmHistorico {
    // Mostra o registro escolhido
    pub fn lstHistorico_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox) {
        let lista = listar(ui);
        mostrar_detalhe(ui, &lista);
    }

    // Abre a confirmação do desfazer
    pub fn btnDesfazer_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let lista = listar(ui);
        let Some(registro) = escolhido(ui, &lista) else {
            return;
        };
        let origem_atual = crate::compartilhado::conexao::origem();
        if registro.origem != origem_atual {
            avisos::erro(ui, "Não dá para desfazer aqui", &format!("Este registro foi feito em \"{}\" e o app está em \"{origem_atual}\".", registro.origem));
            return;
        }
        let titulo = match registro.titulo.strip_prefix("Desfazer: ") {
            Some(original) => format!("Refazer: {original}"),
            None => format!("Desfazer: {}", registro.titulo),
        };
        match registro.desfazer() {
            Some(lote) => confirmacao::pedir(ui, &titulo, lote, Some(registro.id)),
            None => avisos::erro(ui, "Não dá para desfazer", "Este registro já foi desfeito ou não tem inverso (recarregar)."),
        }
    }

    // A seção apareceu: desenha com o último estado lido
    pub fn frmHistorico_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        mostrar(ui);
    }
}
// #endregion

// #region Montagem
// Lê o histórico (erro vira aviso e lista vazia)
fn listar(ui: &mut Ui) -> Vec<Registro> {
    historico::listar().unwrap_or_else(|erro| {
        avisos::erro(ui, "Histórico", &erro);
        Vec::new()
    })
}

// O registro escolhido
fn escolhido<'a>(ui: &Ui, lista: &'a [Registro]) -> Option<&'a Registro> {
    let t = FrmHistorico::components(ui)?;
    usize::try_from(t.lstHistorico.item_index(ui)).ok().and_then(|i| lista.get(i))
}

// Redesenha a lista e o detalhe
pub fn mostrar(ui: &mut Ui) {
    let Some(t) = FrmHistorico::components(ui) else {
        return;
    };
    let lista = listar(ui);
    let itens: Vec<String> = lista
        .iter()
        .map(|r| {
            let marca = if r.desfeito {
                "↩︎ "
            } else if r.desfaz.is_some() {
                "↺ "
            } else {
                "• "
            };
            format!("{marca}nº {} · {} — {}", r.id, r.quando, r.titulo)
        })
        .collect();
    t.lstHistorico.set_items(ui, &itens.iter().map(|s| crate::compartilhado::texto::item(s.as_ref())).collect::<Vec<String>>());
    t.lstHistorico.set_item_index(ui, if itens.is_empty() { -1 } else { 0 });
    mostrar_detalhe(ui, &lista);
}

// O detalhe do registro escolhido (ou o estado vazio)
fn mostrar_detalhe(ui: &mut Ui, lista: &[Registro]) {
    let Some(t) = FrmHistorico::components(ui) else {
        return;
    };
    let Some(r) = escolhido(ui, lista) else {
        t.lblRegistroTitulo.set_text(ui, "");
        t.lblRegistroQuando.set_text(ui, "");
        t.estHistorico.set_visible(ui, true);
        t.mdRegistro.set_visible(ui, false);
        t.btnDesfazer.set_enabled(ui, false);
        t.btnDesfazer.set_hint(ui, "Escolha um registro na lista");
        return;
    };
    t.estHistorico.set_visible(ui, false);
    t.mdRegistro.set_visible(ui, true);
    t.lblRegistroTitulo.set_text(ui, r.titulo.clone());
    t.lblRegistroQuando.set_text(ui, format!("{} · aplicado em: {}", r.quando, r.origem));
    let mut texto = String::new();
    for (i, m) in r.mudancas.iter().enumerate() {
        texto += &format!("{}. {}\n", i + 1, md(&m.descricao()));
    }
    if let Some(alvo) = r.desfaz {
        texto += &format!("\n↺ Este registro desfez o registro nº {alvo}.\n");
    }
    if r.desfeito {
        texto += "\n↩︎ **Já desfeito.**\n";
    }
    t.mdRegistro.set_text(ui, texto.clone());
    let estado = crate::compartilhado::conexao::ultimo().unwrap_or_default();
    let motivo = r.desfazer().and_then(|lote| {
        crate::modulos::mudancas::precondicao::lote_aplicavel(&estado, &lote).err()
    });
    let aplicavel = r.desfazer().is_some() && motivo.is_none();
    if r.desfazer().is_none() && !r.desfeito {
        texto += "\n_Este tipo de mudança (recarregar) não tem desfazer._\n";
        t.mdRegistro.set_text(ui, texto.clone());
    }
    if let Some(motivo) = motivo {
        texto += &format!("\n_Não há o que desfazer: {} (o estado mudou desde este registro)._\n", motivo.trim_end_matches('.'));
        t.mdRegistro.set_text(ui, texto.clone());
    }
    t.btnDesfazer.set_enabled(ui, aplicavel);
    t.btnDesfazer.set_hint(ui, if aplicavel { "Abre a confirmação com o inverso desta mudança" } else { "Não há o que desfazer: veja a explicação no registro" });
    // Desfazer um desfazer é refazer: o botão diz o que vai acontecer
    t.btnDesfazer.set_text(ui, if r.titulo.starts_with("Desfazer") { "Refazer" } else { "Desfazer" });
}
// #endregion
