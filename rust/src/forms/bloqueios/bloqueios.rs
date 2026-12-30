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
        sender.set_hint(ui, "Lendo o registro…");
        self.lblBloqueiosEstado.set_text(ui, "Lendo o registro do sistema (journal)… Num journal grande, pode levar alguns minutos.");
        // O centro também diz que está lendo (não "Nada lido ainda")
        self.estBloqueios.set_visible(ui, true);
        self.mdTentativas.set_visible(ui, false);
        self.estBloqueios.set_title(ui, "Lendo o registro…");
        self.estBloqueios.set_text(ui, "Procurando as tentativas recusadas das últimas 24 horas no journal do kernel. Só leitura; você pode usar as outras seções enquanto isso.");
        let form = self.form.id();
        ui.background(form, || journal::ler_periodo(24), move |ui, resultado| {
            sender.set_enabled(ui, true);
            sender.set_hint(ui, "Lê as tentativas bloqueadas das últimas 24 horas");
            match resultado {
                Ok(lista) => mostrar_tentativas(ui, &lista),
                Err(erro) => {
                    if let Some(t) = FrmBloqueios::components(ui) {
                        t.estBloqueios.set_title(ui, "Não deu para ler o registro");
                        t.estBloqueios.set_text(ui, &erro);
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
        Some(v) => format!("Registro ligado ({}). Mostra até {} tentativas das últimas 24 horas do registro do sistema (journal do kernel).", nome_log(&v), journal::LIMITE),
        None => String::new(),
    }
}

// Nome de interface do Linux: até 15 caracteres, letras, números e . _ - @; o resto não é mostrado
fn interface_valida(nome: &str) -> String {
    if nome.chars().count() <= 15 && nome.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '@')) {
        nome.to_string()
    } else {
        "(nome inválido)".to_string()
    }
}

// A data no mesmo formato do resto do app (dd/mm/aaaa hh:mm:ss)
fn data_curta(iso: &str) -> String {
    chrono::NaiveDateTime::parse_from_str(iso.get(..19).unwrap_or(iso), "%Y-%m-%d %H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(iso.get(..19).unwrap_or(iso), "%Y-%m-%dT%H:%M:%S"))
        .map(|d| d.format("%d/%m/%Y %H:%M:%S").to_string())
        .unwrap_or_else(|_| iso.to_string())
}

// O resultado da leitura
pub fn mostrar_tentativas(ui: &mut Ui, lista: &[Tentativa]) {
    let Some(t) = FrmBloqueios::components(ui) else {
        return;
    };
    let estado = estado_registro();
    // Registro desligado agora, mas o journal tem tentativas de quando estava ligado
    let estado = if !lista.is_empty() && conexao::ultimo().is_some_and(|e| e.log_negados == "off") {
        "Estas tentativas são de quando o registro estava ligado; agora ele está DESLIGADO e não anota novas.".to_string()
    } else {
        estado
    };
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
    // A mais recente primeiro
    let mut lista = lista.to_vec();
    lista.sort_by(|a, b| b.quando.cmp(&a.quando));
    let lista = &lista[..];
    let mut texto = String::from("| Quando | Origem | Porta | Zona | Interface | Resultado |\n|---|---|---|---|---|---|\n");
    for x in lista.iter().take(200) {
        texto += &format!(
            "| {} | `{}` | {} {} | {} | {} | {} |\n",
            md(&data_curta(&x.quando)),
            md(&x.origem),
            md(&x.porta),
            md(&x.protocolo),
            md(&x.zona),
            md(&interface_valida(&x.interface)),
            md(&x.acao)
        );
    }
    // Ruído comum da rede local, explicado
    if lista.iter().any(|x| x.porta == "1900" || x.porta == "5353") {
        texto += "\n_As tentativas na porta 1900/udp (SSDP) ou 5353/udp (mDNS) costumam ser aparelhos da rede anunciando-se (TV, roteador, impressora): normalmente não é ataque._\n";
    }
    t.mdTentativas.set_text(ui, texto);
    let mut origens = String::new();
    for (origem, n) in por_origem(lista).into_iter().take(12) {
        let tipo = if crate::modulos::mudancas::validacao::source_privada(&origem) { "rede local" } else { "internet" };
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
    if t.estBloqueios.visible(ui) && !t.estBloqueios.title(ui).starts_with("Lendo") {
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
