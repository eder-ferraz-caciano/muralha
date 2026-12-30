//! Tela de Saúde: em linguagem leiga, o que a internet alcança, o que só a rede de casa
//! alcança e os alertas, do mais grave ao mais leve.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::texto::{marca, md};
use crate::generated::{BannerStyle, FrmSaude};
use crate::modulos::firewall::modelo::Estado;
use crate::modulos::saude::exposicao::{Nivel, analisar, diferencas, explicar_servico, resumir};

// #region Estado
/// A tela não guarda estado: tudo vem do último estado lido.
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmSaude {
    // A seção apareceu: desenha com o último estado lido
    pub fn frmSaude_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(estado) = crate::compartilhado::conexao::ultimo() {
            mostrar(ui, &estado);
        }
    }
}
// #endregion

// #region Montagem
// Redesenha a tela com o estado
pub fn mostrar(ui: &mut Ui, estado: &Estado) {
    let Some(t) = FrmSaude::components(ui) else {
        return;
    };
    let resumo = resumir(estado);
    let achados = analisar(estado);
    // Programas que a internet alcança (a mesma avaliação da Proteção e da confirmação)
    let programas: Vec<crate::modulos::protecao::nota::Item> = crate::modulos::protecao::nota::avaliar(estado)
        .1
        .into_iter()
        .filter(|i| i.titulo.starts_with("Porta "))
        .collect();
    let alertas = achados.iter().filter(|a| a.nivel <= Nivel::Medio).count() + programas.iter().filter(|i| i.nivel <= Nivel::Medio).count();
    let pior_programa = programas.iter().map(|i| i.nivel).min();
    let resumo = crate::modulos::saude::exposicao::Resumo {
        pior: match (resumo.pior, pior_programa) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        },
        ..resumo
    };
    let com_diferenca = estado.zonas.iter().filter(|z| !diferencas(z).is_empty()).count();

    // Faixa do topo: a situação em uma frase
    let (estilo, titulo, texto) = situacao(estado, resumo.pior);
    t.bnrSituacao.set_style(ui, estilo);
    t.bnrSituacao.set_title(ui, titulo);
    t.bnrSituacao.set_text(ui, texto);

    t.kpiInternet.set_value(ui, contar_abertos(&resumo.internet) as f64);
    t.kpiCasa.set_value(ui, resumo.casa.len() as f64);
    t.kpiAlertas.set_value(ui, alertas as f64);
    t.kpiDiferencas.set_value(ui, com_diferenca as f64);

    t.mdInternet.set_text(ui, lado(&resumo.internet, true, estado.panico));
    t.mdCasa.set_text(ui, lado(&resumo.casa, false, estado.panico));

    let mut texto = String::new();
    if achados.is_empty() {
        texto += "**Nada a apontar.** Nenhuma entrada da internet aberta e nenhuma diferença entre agora e o permanente.\n";
    }
    // Achados do firewall e programas expostos, juntos, do mais grave ao mais leve
    let mut linhas: Vec<(Nivel, String)> = achados
        .iter()
        .map(|a| {
            let zona = if a.zona.is_empty() { String::new() } else { format!(" · zona `{}`", md(&a.zona)) };
            (a.nivel, format!("{} **{}** — {}{}  \n{}\n\n", marca(a.nivel), a.nivel.nome(), md(&a.titulo), zona, md(&a.texto)))
        })
        .collect();
    for i in &programas {
        linhas.push((i.nivel, format!("{} **{}** — {}  \n{}\n\n", marca(i.nivel), i.nivel.nome(), md(&i.titulo), md(&i.texto))));
    }
    linhas.sort_by_key(|l| l.0);
    for (_, l) in linhas {
        texto += &l;
    }
    t.mdAchados.set_text(ui, texto);
}

// Quantos itens da internet abrem algo de verdade (sem DHCPv6 e mDNS, que são locais)
fn contar_abertos(itens: &[String]) -> usize {
    itens.iter().filter(|i| !explicar_servico(i).1).count()
}

// A faixa do topo
fn situacao(estado: &Estado, pior: Option<Nivel>) -> (BannerStyle, String, String) {
    if estado.panico {
        return (
            BannerStyle::Warning,
            "Modo pânico ligado".into(),
            "Todo o tráfego está bloqueado. Desligue em Ações quando o perigo passar.".into(),
        );
    }
    match pior {
        Some(Nivel::Critico) => (
            BannerStyle::Danger,
            "Perigo: há um ponto CRÍTICO".into(),
            "Veja o primeiro item da lista abaixo, ou use o botão de 1 clique na Proteção.".into(),
        ),
        Some(Nivel::Alto) => (
            BannerStyle::Danger,
            "Atenção: há entrada aberta vinda da internet".into(),
            "Veja os itens marcados com ▲ abaixo. O preset \"Fechar tudo que vem da internet\" resolve de uma vez.".into(),
        ),
        Some(Nivel::Medio) => (
            BannerStyle::Warning,
            "Protegido contra a internet, com pontos de atenção".into(),
            "Da internet, só entra o necessário (DHCPv6 e mDNS, locais). Há itens da rede de casa ou diferenças entre agora e o permanente para conferir.".into(),
        ),
        _ => (
            BannerStyle::Success,
            "Protegido: nada da internet entra".into(),
            "Só o que é da rede de casa ou necessário ao funcionamento está liberado.".into(),
        ),
    }
}

// O Markdown de um lado (internet ou casa)
fn lado(itens: &[String], internet: bool, panico: bool) -> String {
    if panico {
        return "Nada: o modo pânico bloqueia tudo.".into();
    }
    if itens.is_empty() {
        return if internet {
            "**Nada.** Ninguém de fora consegue abrir conexão com este PC.".into()
        } else {
            "Nada liberado só para a rede de casa.".into()
        };
    }
    let mut texto = String::new();
    for item in itens {
        let (o_que, inofensivo) = explicar_servico(item);
        let icone = match (internet, inofensivo) {
            (true, true) => "necessário, local · ",
            (true, false) => "**EXPOSTO** · ",
            (false, _) => "",
        };
        let explicacao = if item.contains('/') {
            if item.contains('-') { "faixa de portas" } else { "porta" }
        } else {
            o_que
        };
        texto += &format!("- `{}` — {icone}{}\n", md(item), md(explicacao));
    }
    texto
}
// #endregion
