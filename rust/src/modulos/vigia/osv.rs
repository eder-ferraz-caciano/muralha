//! Consulta opcional ao OSV (osv.dev): manda só ecossistema, nome e versão de cada dependência.
//! Nunca caminho, nome de projeto ou qualquer outro dado do PC. Desligado até o usuário ligar.

use super::modelo::{Aviso, Nivel};
use super::projetos::Dependencia;
use serde_json::{Value, json};
use std::collections::HashSet;

// #region OSV
/// Endereço da consulta em lote.
pub const URL: &str = "https://api.osv.dev/v1/querybatch";
const LOTE: usize = 500;

// O corpo da consulta: só ecossistema, nome e versão
pub fn corpo(deps: &[Dependencia]) -> Value {
    json!({ "queries": deps.iter().map(|d| json!({ "package": { "ecosystem": d.ecossistema, "name": d.nome }, "version": d.versao })).collect::<Vec<_>>() })
}

// Lê a resposta e vira avisos (MAL-* = pacote malicioso conhecido)
pub fn interpretar(deps: &[Dependencia], resposta: &Value) -> Vec<Aviso> {
    let mut avisos = Vec::new();
    let Some(resultados) = resposta.get("results").and_then(|r| r.as_array()) else { return avisos };
    for (d, r) in deps.iter().zip(resultados) {
        let ids: Vec<String> = r.get("vulns").and_then(|v| v.as_array()).map(|v| v.iter().filter_map(|x| x.get("id")?.as_str().map(str::to_string)).collect()).unwrap_or_default();
        if ids.is_empty() {
            continue;
        }
        let maliciosos: Vec<&String> = ids.iter().filter(|i| i.starts_with("MAL-")).collect();
        let alvo = format!("{} {}@{}", d.ecossistema, d.nome, d.versao);
        if !maliciosos.is_empty() {
            avisos.push(Aviso::novo(Nivel::Critico, "osv-malicioso", format!("{}@{} é um pacote MALICIOSO conhecido", d.nome, d.versao), alvo.clone(),
                &maliciosos.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "),
                "O OSV registra essa versão como feita para atacar quem instala. Não rode nada deste projeto; remova o pacote e troque senhas e tokens usados neste PC."));
        } else {
            avisos.push(Aviso::novo(Nivel::Medio, "osv-vulneravel", format!("{}@{} tem {} falha(s) de segurança conhecida(s)", d.nome, d.versao, ids.len()), alvo, &ids.join(", "),
                "Não é malicioso, mas tem falha publicada. Atualize para uma versão corrigida quando puder."));
        }
    }
    avisos
}

// Consulta de verdade (em lotes). Só é chamada com as consultas ligadas.
pub fn consultar(deps: &[Dependencia]) -> Result<Vec<Aviso>, String> {
    let unicas: Vec<Dependencia> = deps.iter().cloned().collect::<HashSet<_>>().into_iter().collect();
    let mut avisos = Vec::new();
    for lote in unicas.chunks(LOTE) {
        let resposta: Value = ureq::post(URL)
            .send_json(corpo(lote))
            .map_err(|e| format!("O OSV não respondeu: {e}"))?
            .body_mut()
            .read_json()
            .map_err(|e| format!("Resposta estranha do OSV: {e}"))?;
        avisos.extend(interpretar(lote, &resposta));
    }
    super::modelo::ordenar(&mut avisos);
    Ok(avisos)
}

// O SHA-256 oficial do gradle-wrapper.jar da versão citada no distributionUrl
pub fn checksum_gradle(versao: &str) -> Result<String, String> {
    if !versao.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
        return Err("versão estranha".into());
    }
    let url = format!("https://services.gradle.org/distributions/gradle-{versao}-wrapper.jar.sha256");
    let texto = ureq::get(&url).call().map_err(|e| e.to_string())?.body_mut().read_to_string().map_err(|e| e.to_string())?;
    Ok(texto.trim().to_string())
}
// #endregion
