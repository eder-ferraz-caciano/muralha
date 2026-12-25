//! Tela de Bloqueios: as tentativas de entrada recusadas, lidas do journal do kernel. Só
//! leitura; com o LogDenied desligado, explica como ligar.

#[allow(unused_imports)]
use aylis::prelude::handles::Handle;
use aylis::prelude::*;

use crate::compartilhado::conexao;
use crate::compartilhado::texto::md;
use crate::generated::FrmBloqueios;
use crate::modulos::bloqueios::journal::{self, Tentativa, por_origem};
use crate::modulos::mudancas::mudanca::nome_log;

// #region Estado
/// A tela não guarda estado próprio.
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmBloqueios {
    // Lê o journal em segundo plano
    pub fn btnLerJournal_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        sender.set_enabled(ui, false);
        self.lblBloqueiosEstado.set_text(ui, "Lendo o registro do sistema (journal)…");
        let form = self.form.id();
        ui.background(form, journal::ler, move |ui, resultado| {
            sender.set_enabled(ui, true);
            match resultado {
                Ok(lista) => mostrar_tentativas(ui, &lista),
                Err(erro) => {
                    if let Some(t) = FrmBloqueios::components(ui) {
                        t.lblBloqueiosEstado.set_text(ui, format!("✖ {erro}"));
                    }
                }
            }
        });
    }

    // A seção apareceu: desenha com o último estado lido
    pub fn frmBloqueios_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        self.lblBloqueiosEstado.set_text(ui, estado_registro());
    }
}
// #endregion

// #region Montagem
// O texto do estado do registro
fn estado_registro() -> String {
    match conexao::ultimo().map(|e| e.log_negados) {
        Some(v) if v == "off" => "O registro de bloqueios está DESLIGADO: o firewall bloqueia, mas não anota. Ligue em Presets → \"Registrar tentativas bloqueadas\" ou em Ações → Registro de bloqueios.".into(),
        Some(v) => format!("Registro ligado ({}). Mostra as últimas {} linhas do registro do sistema (journal do kernel).", nome_log(&v), journal::LIMITE),
        None => String::new(),
    }
}

// O resultado da leitura
pub fn mostrar_tentativas(ui: &mut Ui, lista: &[Tentativa]) {
    let Some(t) = FrmBloqueios::components(ui) else {
        return;
    };
    let estado = estado_registro();
    t.lblBloqueiosEstado.set_text(ui, format!("{} {estado}", match lista.len() { 0 => "Nenhuma tentativa encontrada.".to_string(), 1 => "1 tentativa encontrada.".to_string(), n => format!("{n} tentativas encontradas.") }));
    if lista.is_empty() {
        t.estBloqueios.set_visible(ui, true);
        t.mdTentativas.set_visible(ui, false);
        t.estBloqueios.set_title(ui, "Nenhuma tentativa no registro");
        t.estBloqueios.set_text(ui, if conexao::ultimo().is_some_and(|e| e.log_negados != "off") {
            "O registro está ligado, mas ninguém foi bloqueado ainda (ou o registro foi limpo)."
        } else {
            "Com o registro desligado, o registro do sistema não tem tentativas."
        });
        t.mdOrigens.set_text(ui, "—");
        return;
    }
    t.estBloqueios.set_visible(ui, false);
    t.mdTentativas.set_visible(ui, true);
    let mut texto = String::from("| Quando | Origem | Porta | Zona | Interface | Resultado |\n|---|---|---|---|---|---|\n");
    for x in lista.iter().take(200) {
        texto += &format!(
            "| {} | `{}` | {} {} | {} | {} | {} |\n",
            md(&x.quando),
            md(&x.origem),
            md(&x.porta),
            md(&x.protocolo),
            md(&x.zona),
            md(&x.interface),
            md(&x.acao)
        );
    }
    t.mdTentativas.set_text(ui, texto);
    let mut origens = String::new();
    for (origem, n) in por_origem(lista).into_iter().take(12) {
        let tipo = if crate::modulos::mudancas::validacao::source_privada(&origem) { "casa" } else { "internet" };
        origens += &format!("- `{}` — {n}× ({tipo})\n", md(&origem));
    }
    t.mdOrigens.set_text(ui, origens);
}
// #endregion

// O estado mudou: atualiza o texto do registro (sem apagar a contagem de uma leitura já feita)
pub fn mostrar(ui: &mut Ui, _estado: &crate::modulos::firewall::modelo::Estado) {
    let Some(t) = crate::generated::FrmBloqueios::components(ui) else {
        return;
    };
    // O estado vazio também acompanha o registro
    if t.estBloqueios.visible(ui) {
        let ligado = conexao::ultimo().is_some_and(|e| e.log_negados != "off");
        let texto = match (t.estBloqueios.title(ui) == "Nenhuma tentativa no registro", ligado) {
            (true, true) => "O registro está ligado, mas ninguém foi bloqueado ainda (ou o registro foi limpo).",
            (true, false) => "Com o registro desligado, o registro do sistema não tem tentativas.",
            (false, true) => "Clique em \"Ler o registro\" para ver as tentativas bloqueadas.",
            (false, false) => "Clique em \"Ler o registro\". Com o registro desligado, não há tentativas para mostrar.",
        };
        t.estBloqueios.set_text(ui, texto);
    }
    let atual = t.lblBloqueiosEstado.text(ui);
    if atual.is_empty() || atual.starts_with("O registro") || atual.starts_with("Registro ligado") {
        t.lblBloqueiosEstado.set_text(ui, estado_registro());
    } else if let Some((contagem, _)) = atual.split_once(". ") {
        t.lblBloqueiosEstado.set_text(ui, format!("{contagem}. {}", estado_registro()));
    }
}
