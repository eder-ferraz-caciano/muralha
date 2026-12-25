//! Tela de Zonas: cada zona, quem está nela (interfaces e origens) e o que ela libera, lado a
//! lado no "agora" (runtime) e no permanente.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::conexao;
use crate::compartilhado::texto::md;
use crate::generated::FrmZonas;
use crate::modulos::firewall::modelo::{ConfigZona, Estado, Zona};
use crate::modulos::saude::exposicao::{Alcance, alcance, diferencas, explicar_servico};

// #region Estado
/// A tela não guarda estado: a lista sai do último estado lido, sempre na mesma ordem.
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmZonas {
    // Mostra a zona escolhida
    pub fn lstZonas_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox) {
        if let Some(estado) = conexao::ultimo() {
            mostrar_detalhe(ui, &estado);
        }
    }

    // Liga ou desliga as zonas sem interface nem origem
    pub fn swtSemUso_change(&mut self, ui: &mut Ui, _sender: crate::generated::Switch, _value: bool) {
        if let Some(estado) = conexao::ultimo() {
            mostrar(ui, &estado);
        }
    }

    // A seção apareceu: desenha com o último estado lido
    pub fn frmZonas_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(estado) = conexao::ultimo() {
            mostrar(ui, &estado);
        }
    }
}
// #endregion

// #region Lista
// As zonas que a lista mostra: as ativas primeiro (padrão no topo); com o switch, todas
pub fn zonas_visiveis<'a>(estado: &'a Estado, todas: bool) -> Vec<&'a Zona> {
    let mut lista: Vec<&Zona> = estado
        .zonas
        .iter()
        .filter(|z| todas || alcance(estado, z) != Alcance::Inativa)
        .collect();
    lista.sort_by_key(|z| {
        (
            z.nome != estado.zona_padrao,
            alcance(estado, z) == Alcance::Inativa,
            z.nome.clone(),
        )
    });
    lista
}

// Redesenha a lista, mantendo a zona escolhida
pub fn mostrar(ui: &mut Ui, estado: &Estado) {
    let Some(t) = FrmZonas::components(ui) else {
        return;
    };
    let todas = t.swtSemUso.checked(ui);
    let antes = t.lstZonas.item_index(ui);
    let lista = zonas_visiveis(estado, todas);
    let itens: Vec<String> = lista
        .iter()
        .map(|z| {
            let icone = match alcance(estado, z) {
                Alcance::Internet => "◉",
                Alcance::RedeDeCasa => "⌂",
                Alcance::Conteineres => "▣",
                Alcance::Inativa => "·",
            };
            let padrao = if z.nome == estado.zona_padrao { " (padrão)" } else { "" };
            format!("{icone}  {}{padrao}", z.nome)
        })
        .collect();
    t.lstZonas.set_items(ui, &itens);
    let indice = if antes >= 0 && (antes as usize) < itens.len() { antes } else { 0 };
    t.lstZonas.set_item_index(ui, if itens.is_empty() { -1 } else { indice });
    mostrar_detalhe(ui, estado);
}
// #endregion

// #region Detalhe
// O painel da direita com a zona escolhida
fn mostrar_detalhe(ui: &mut Ui, estado: &Estado) {
    let Some(t) = FrmZonas::components(ui) else {
        return;
    };
    let lista = zonas_visiveis(estado, t.swtSemUso.checked(ui));
    let Some(zona) = usize::try_from(t.lstZonas.item_index(ui)).ok().and_then(|i| lista.get(i)) else {
        t.lblZonaTitulo.set_text(ui, "Nenhuma zona");
        t.lblZonaAlcance.set_text(ui, "");
        t.mdZona.set_text(ui, "");
        return;
    };
    let titulo = if zona.titulo.is_empty() || zona.titulo == zona.nome {
        zona.nome.clone()
    } else {
        format!("{} — {}", zona.nome, zona.titulo)
    };
    t.lblZonaTitulo.set_text(ui, titulo);
    t.lblZonaAlcance.set_text(ui, format!("Quem chega aqui: {}", alcance(estado, zona).nome()));
    t.mdZona.set_text(ui, detalhe(estado, zona));
}

// O Markdown da zona
pub fn detalhe(estado: &Estado, zona: &Zona) -> String {
    let (r, p) = (&zona.runtime, &zona.permanente);
    let mut t = String::new();
    if !zona.descricao.is_empty() {
        t += &format!("_{}_\n\n", md(&zona.descricao));
    }
    t += "### Quem está nesta zona\n\n";
    if r.interfaces.is_empty() && r.sources.is_empty() {
        if zona.nome == estado.zona_padrao {
            t += "Nenhuma interface fixa, mas é a **zona padrão**: toda interface sem zona cai aqui.\n\n";
        } else {
            t += "Ninguém: sem interface e sem origem, esta zona não tem efeito agora.\n\n";
        }
    }
    for i in &r.interfaces {
        t += &format!("- Interface `{}` (todo o tráfego que chega por ela)\n", md(i));
    }
    for s in &r.sources {
        t += &format!("- Origem `{}` (aparelhos com esse endereço, venham de onde vierem)\n", md(s));
    }
    t += "\n### O que entra\n\n| Item | O que é | Agora | Permanente |\n|---|---|---|---|\n";
    let mut itens: Vec<(String, String)> = Vec::new();
    for s in r.servicos.iter().chain(&p.servicos) {
        if !itens.iter().any(|(n, _)| n == s) {
            itens.push((s.clone(), explicar_servico(s).0.to_string()));
        }
    }
    for porta in r.portas.iter().chain(&p.portas) {
        let n = porta.texto();
        if !itens.iter().any(|(x, _)| *x == n) {
            itens.push((n, "porta".into()));
        }
    }
    if itens.is_empty() && r.target.eq_ignore_ascii_case("ACCEPT") {
        t += "| — | **tudo**: a zona aceita qualquer entrada (alvo ACCEPT) | | |\n";
    } else if itens.is_empty() {
        t += "| — | nada liberado | | |\n";
    }
    for (item, o_que) in &itens {
        let tem = |c: &ConfigZona| {
            c.servicos.iter().any(|s| s == item) || c.portas.iter().any(|p| p.texto() == *item)
        };
        t += &format!(
            "| `{}` | {} | {} | {} |\n",
            md(item),
            md(o_que),
            if tem(r) { "sim" } else { "—" },
            if tem(p) { "sim" } else { "—" }
        );
    }
    t += "\n### Outras regras\n\n";
    t += &format!(
        "- **O que fazer com o resto (alvo):** `{}` — {}\n",
        md(&r.target),
        match r.target.as_str() {
            "ACCEPT" => "aceita tudo que não for bloqueado por regra",
            "DROP" => "descarta tudo em silêncio",
            "%%REJECT%%" | "REJECT" => "recusa tudo, avisando quem tentou",
            _ => "recusa o que não estiver liberado acima",
        }
    );
    t += &format!(
        "- **Compartilhar a conexão como roteador (masquerade):** {}\n- **Repassar tráfego entre as placas de rede da zona (forward):** {}\n",
        sim_nao(r.masquerade),
        sim_nao(r.forward)
    );
    if !r.protocolos.is_empty() {
        t += &format!("- **Protocolos inteiros:** {}\n", md(&r.protocolos.join(", ")));
    }
    for e in &r.encaminhamentos {
        t += &format!("- **Encaminhamento:** `{}`\n", md(e));
    }
    if r.regras_ricas.is_empty() {
        t += "- **Regras especiais (rich rules):** nenhuma\n";
    }
    for regra in &r.regras_ricas {
        t += &format!("- **Regra especial:** `{}`\n", md(regra));
    }
    let dif = diferencas(zona);
    t += "\n### Agora × permanente\n\n";
    if dif.is_empty() {
        t += "Iguais: reiniciar ou recarregar não muda nada nesta zona.\n";
    }
    for d in dif {
        if !d.so_agora.is_empty() {
            t += &format!("- **{}** só valem agora (somem ao reiniciar): `{}`\n", d.o_que, md(&d.so_agora.join(", ")));
        }
        if !d.so_permanente.is_empty() {
            t += &format!("- **{}** só no permanente (voltam ao reiniciar): `{}`\n", d.o_que, md(&d.so_permanente.join(", ")));
        }
    }
    t
}

// "sim"/"não"
fn sim_nao(v: bool) -> &'static str {
    if v { "sim" } else { "não" }
}
// #endregion
