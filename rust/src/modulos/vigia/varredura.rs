//! Varredura incremental: acha os repositórios nas pastas vigiadas e só reanalisa o que mudou.

use super::modelo::Aviso;
use super::projetos::{self, Dependencia, Opcoes};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

// #region Tipos
/// O que ficou guardado de um repositório da última vez.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Entrada {
    pub impressao: String,
    pub avisos: Vec<Aviso>,
    pub dependencias: Vec<Dependencia>,
}

/// Memória da varredura (repositório → última análise).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Cache {
    pub repos: BTreeMap<String, Entrada>,
}

/// Situação de um repositório nesta varredura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situacao {
    Novo,
    Alterado,
    Igual,
}

/// Um repositório e o que tem nele.
#[derive(Debug, Clone)]
pub struct Repo {
    pub caminho: PathBuf,
    pub situacao: Situacao,
    pub avisos: Vec<Aviso>,
    pub dependencias: Vec<Dependencia>,
}

/// Resultado de uma varredura.
#[derive(Debug, Clone, Default)]
pub struct Resultado {
    pub repos: Vec<Repo>,
    pub reanalisados: usize,
    pub arquivos_lidos: usize,
}
// #endregion

// #region Varredura
// Varre as pastas, reanalisando só os repositórios novos ou alterados
pub fn varrer(pastas: &[PathBuf], cache: &mut Cache, opcoes: &Opcoes) -> Resultado {
    let mut r = Resultado::default();
    let mut vivos = Vec::new();
    let soltas = pastas_soltas(pastas);
    for raiz in descobrir(pastas).into_iter().chain(soltas.iter().cloned()) {
        let chave = raiz.to_string_lossy().into_owned();
        let impressao = impressao(&raiz);
        vivos.push(chave.clone());
        let situacao = match cache.repos.get(&chave) {
            None => Situacao::Novo,
            Some(e) if e.impressao != impressao => Situacao::Alterado,
            Some(_) => Situacao::Igual,
        };
        if situacao != Situacao::Igual {
            let mut rel = projetos::analisar(&raiz, opcoes);
            if soltas.contains(&raiz) {
                rel.avisos.insert(0, aviso_solta(&raiz));
            }
            r.reanalisados += 1;
            r.arquivos_lidos += rel.arquivos_lidos;
            cache.repos.insert(chave.clone(), Entrada { impressao, avisos: rel.avisos, dependencias: rel.dependencias });
        }
        let e = cache.repos.get(&chave).cloned().unwrap_or_default();
        r.repos.push(Repo { caminho: raiz, situacao, avisos: e.avisos, dependencias: e.dependencias });
    }
    cache.repos.retain(|k, _| vivos.contains(k));
    r
}

// Os repositórios git dentro das pastas (até 4 níveis, sem entrar em dependências)
pub fn descobrir(pastas: &[PathBuf]) -> Vec<PathBuf> {
    let mut saida = Vec::new();
    for p in pastas {
        let mut pilha = vec![(p.clone(), 0usize)];
        while let Some((dir, nivel)) = pilha.pop() {
            if std::fs::symlink_metadata(dir.join(".git")).is_ok() {
                saida.push(dir.clone());
            }
            if nivel >= 4 {
                continue;
            }
            let Ok(entradas) = std::fs::read_dir(&dir) else { continue };
            for e in entradas.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if e.file_type().is_ok_and(|t| t.is_dir()) && !n.starts_with('.') && !["node_modules", "target", "vendor", "build", "dist", "venv"].contains(&n.as_str()) {
                    pilha.push((e.path(), nivel + 1));
                }
            }
        }
    }
    saida.sort();
    saida.dedup();
    saida
}

// Pastas de projeto (com package.json, node_modules, Cargo.toml…) que não são repositório git
pub fn pastas_soltas(pastas: &[PathBuf]) -> Vec<PathBuf> {
    let marcas = ["package.json", "node_modules", "Cargo.toml", "requirements.txt", "build.gradle", "build.gradle.kts", "setup.py", "pyproject.toml"];
    let mut saida = Vec::new();
    for p in pastas {
        let Ok(entradas) = std::fs::read_dir(p) else { continue };
        for e in entradas.flatten() {
            let d = e.path();
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with('.') || !e.file_type().is_ok_and(|t| t.is_dir()) || std::fs::symlink_metadata(d.join(".git")).is_ok() {
                continue;
            }
            if marcas.iter().any(|m| std::fs::symlink_metadata(d.join(m)).is_ok()) {
                saida.push(d);
            }
        }
    }
    saida.sort();
    saida
}

// O aviso de uma pasta solta (origem desconhecida; node_modules sem package.json = npm i no lugar errado)
fn aviso_solta(raiz: &Path) -> Aviso {
    use super::modelo::Nivel;
    if raiz.join("node_modules").is_dir() && !raiz.join("package.json").is_file() {
        return Aviso::novo(Nivel::Medio, "npm-solto", "node_modules numa pasta sem package.json", "node_modules", "pasta sem package.json",
            "Parece um \"npm i\" dado no lugar errado: pacotes instalados (e seus scripts já rodaram) sem projeto que diga quais são. Confira o que tem dentro e apague se não reconhece.");
    }
    Aviso::novo(Nivel::Baixo, "pasta-sem-git", "Projeto fora do git (origem desconhecida)", "", "pasta sem .git",
        "Sem git não dá para saber de onde veio nem o que mudou. Se foi baixado, confira a fonte.")
}

// Uma "impressão digital" barata: tamanho e data dos arquivos que mudam quando o repositório muda
pub fn impressao(raiz: &Path) -> String {
    let mut partes = Vec::new();
    let mut marca = |p: PathBuf| {
        if let Ok(m) = std::fs::symlink_metadata(&p) {
            let t = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_nanos()).unwrap_or(0);
            partes.push(format!("{}:{}:{}", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), m.len(), t));
        }
    };
    for f in [".git/config", ".git/HEAD", ".git/index", ".git/hooks", ".gitmodules", "node_modules", "package.json", "package-lock.json", "Cargo.toml", "Cargo.lock", ".vscode", ".devcontainer", ".envrc", "vendor"] {
        marca(raiz.join(f));
    }
    marca(raiz.to_path_buf());
    if let Ok(hooks) = std::fs::read_dir(raiz.join(".git/hooks")) {
        let mut v: Vec<PathBuf> = hooks.flatten().map(|e| e.path()).collect();
        v.sort();
        v.into_iter().for_each(&mut marca);
    }
    projetos::sha256_hex(partes.join("|").as_bytes())
}

// Lê a memória da varredura
pub fn ler_cache() -> Cache {
    std::fs::read_to_string(super::config::arquivo("vigia-cache.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

// Grava a memória da varredura
pub fn gravar_cache(c: &Cache) -> Result<(), String> {
    super::config::gravar_json(&super::config::arquivo("vigia-cache.json"), c)
}
// #endregion
