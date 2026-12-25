//! O aviso do Vigia: sempre com a evidência e o porquê.

pub use crate::modulos::saude::exposicao::Nivel;

// #region Aviso
/// Um achado do Vigia, em linguagem simples.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Aviso {
    #[serde(with = "nivel_serde")]
    pub nivel: Nivel,
    /// Código estável do tipo de achado (a matriz de testes e a allowlist usam).
    pub regra: String,
    pub titulo: String,
    /// Arquivo onde está a evidência (relativo ao repositório quando é de um repositório).
    pub arquivo: String,
    /// Trecho curto do arquivo que mostra o problema.
    pub trecho: String,
    pub porque: String,
}

impl Aviso {
    // Monta um aviso cortando o trecho num tamanho que cabe na tela
    pub fn novo(nivel: Nivel, regra: &str, titulo: impl Into<String>, arquivo: impl Into<String>, trecho: &str, porque: impl Into<String>) -> Aviso {
        Aviso { nivel, regra: regra.to_string(), titulo: titulo.into(), arquivo: arquivo.into(), trecho: cortar_linhas(trecho, 8, 160), porque: porque.into() }
    }
}

// Corta o texto em `max` caracteres, numa linha só
pub fn cortar(texto: &str, max: usize) -> String {
    let uma: String = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if uma.chars().count() <= max {
        uma
    } else {
        format!("{}…", uma.chars().take(max).collect::<String>())
    }
}

// Corta em até `linhas` linhas de até `max` caracteres (mantém as quebras da evidência)
pub fn cortar_linhas(texto: &str, linhas: usize, max: usize) -> String {
    let todas: Vec<&str> = texto.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut saida: Vec<String> = todas.iter().take(linhas).map(|l| cortar(l, max)).collect();
    if todas.len() > linhas {
        saida.push(format!("… (+{} linha(s))", todas.len() - linhas));
    }
    saida.join("\n")
}

// Ordena do mais grave ao mais leve e tira repetidos
pub fn ordenar(avisos: &mut Vec<Aviso>) {
    avisos.sort_by(|a, b| a.nivel.cmp(&b.nivel).then(a.arquivo.cmp(&b.arquivo)).then(a.titulo.cmp(&b.titulo)));
    avisos.dedup_by(|a, b| a.regra == b.regra && a.arquivo == b.arquivo && a.titulo == b.titulo);
}
// #endregion

// #region Serialização do nível
mod nivel_serde {
    use super::Nivel;

    // Grava o nível pelo nome
    pub fn serialize<S: serde::Serializer>(n: &Nivel, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(n.nome())
    }

    // Lê o nível pelo nome (desconhecido vira INFO)
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Nivel, D::Error> {
        let t: String = serde::Deserialize::deserialize(d)?;
        Ok(match t.as_str() {
            "CRÍTICO" => Nivel::Critico,
            "ALTO" => Nivel::Alto,
            "MÉDIO" => Nivel::Medio,
            "BAIXO" => Nivel::Baixo,
            _ => Nivel::Info,
        })
    }
}
// #endregion
