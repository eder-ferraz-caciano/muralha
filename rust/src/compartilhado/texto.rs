//! Formatação comum das telas: listas em Markdown e o selo de nível.

use crate::modulos::saude::exposicao::Nivel;

// #region Formatação
// Lista com vírgulas, ou o texto dado quando vazia
pub fn lista_ou(itens: &[String], vazio: &str) -> String {
    if itens.is_empty() {
        vazio.to_string()
    } else {
        itens.join(", ")
    }
}

// Linha de lista: o ListBox separa itens por ";" e quebra de linha; troca por sinais parecidos
// para que um nome de arquivo nunca crie linha falsa nem desalinhe a seleção
pub fn item(texto: &str) -> String {
    texto.replace(';', "；").replace(['\n', '\r'], " ")
}

// Nome vindo do disco numa linha de lista: entre aspas e sem os sinais de gravidade
// (um arquivo chamado "x · ▲▲ CRÍTICO" não pode parecer um alerta)
pub fn nome(texto: &str) -> String {
    let limpo: String = texto.chars().map(|c| match c {
        '▲' | '▼' | '●' | '○' | '·' | '•' | '◆' => '-',
        c => c,
    }).collect();
    format!("\"{}\"", item(&limpo))
}

// "1 aviso" / "2 avisos"
pub fn plural(n: usize, um: &str, varios: &str) -> String {
    if n == 1 { format!("1 {um}") } else { format!("{n} {varios}") }
}

// Escapa o que o Markdown interpretaria num texto vindo do firewall
pub fn md(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    for c in texto.chars() {
        if matches!(
            c,
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '|'
        ) {
            saida.push('\\');
        }
        saida.push(c);
    }
    saida
}

// Marca do nível para o Markdown (texto: o renderizador não tem fonte de emoji colorido)
pub fn marca(nivel: Nivel) -> &'static str {
    match nivel {
        Nivel::Critico => "▲▲",
        Nivel::Alto => "▲",
        Nivel::Medio => "●",
        Nivel::Baixo => "○",
        Nivel::Info => "·",
    }
}
// #endregion
