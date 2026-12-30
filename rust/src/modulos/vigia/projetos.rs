//! Varredura de um repositório. Só lê arquivos: nunca roda git, npm, cargo nem nada do repositório
//! (até `git status` pode executar um `core.fsmonitor` malicioso).

use super::heuristicas::{self as h, comando_perigoso, ofuscado, typosquat};
use super::modelo::{Aviso, Nivel, cortar, ordenar};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

// #region Tipos
/// Uma dependência com versão exata (o que vai para o OSV, se ligado).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Dependencia {
    pub ecossistema: String,
    pub nome: String,
    pub versao: String,
}

/// O que a varredura de um repositório achou.
#[derive(Debug, Clone, Default)]
pub struct Relatorio {
    pub avisos: Vec<Aviso>,
    pub dependencias: Vec<Dependencia>,
    /// Arquivos lidos (para o teste de desempenho e o resumo).
    pub arquivos_lidos: usize,
}

/// Onde mais olhar (injetável nos testes).
#[derive(Debug, Clone, Default)]
pub struct Opcoes {
    /// `~/.cargo/registry/src`: build.rs das crates incomuns usadas no Cargo.lock.
    pub registro_cargo: Option<PathBuf>,
    /// SHA-256 oficiais do gradle-wrapper.jar (vêm da internet só com as consultas ligadas).
    pub checksums_gradle: Option<HashSet<String>>,
}

/// Pastas que a busca de arquivos do projeto pula (dependências e saídas de build).
const PULAR: &[&str] = &[".git", "node_modules", "target", "vendor", "dist", "build", ".venv", "venv", "__pycache__", ".gradle", ".idea", ".next", ".nuxt", ".cache", ".tox"];
const MAX_ARQUIVO: u64 = 2 * 1024 * 1024;
const MAX_ENTRADAS: usize = 40_000;
// #endregion

// #region Entrada
// Analisa um repositório inteiro
pub fn analisar(raiz: &Path, opcoes: &Opcoes) -> Relatorio {
    let mut r = Relatorio::default();
    let arquivos = listar(raiz);
    git(raiz, &mut r);
    editores(raiz, &mut r);
    for a in &arquivos {
        let nome = a.file_name().and_then(|n| n.to_str()).unwrap_or("");
        match nome {
            "package.json" => npm_pacote(raiz, a, &mut r),
            "package-lock.json" | "npm-shrinkwrap.json" => npm_lock(raiz, a, &mut r),
            "yarn.lock" | "pnpm-lock.yaml" => outros_locks(raiz, a, &mut r),
            "Cargo.toml" => cargo_toml(raiz, a, &mut r),
            "Cargo.lock" => cargo_lock(raiz, a, opcoes, &mut r),
            "build.rs" => build_rs(raiz, a, None, &mut r),
            "setup.py" => setup_py(raiz, a, &mut r),
            "gradle-wrapper.properties" => gradle_wrapper(raiz, a, opcoes, &mut r),
            n if n.starts_with("requirements") && n.ends_with(".txt") => requirements(raiz, a, &mut r),
            n if n.starts_with("build.gradle") || n.starts_with("settings.gradle") => gradle_build(raiz, a, &mut r),
            _ => {}
        }
    }
    node_modules(raiz, &arquivos, &mut r);
    vendor_cargo(raiz, &mut r);
    binarios(raiz, &arquivos, &mut r);
    ordenar(&mut r.avisos);
    // O mesmo typosquat citado no package.json, no lock e em node_modules vira um aviso só
    let mut vistos = std::collections::HashSet::new();
    r.avisos.retain(|a| !a.regra.ends_with("-typosquat") || vistos.insert(a.titulo.clone()));
    r.dependencias.sort();
    r.dependencias.dedup();
    r
}

// Lista os arquivos do projeto (sem dependências instaladas nem saídas), sem seguir links
pub fn listar(raiz: &Path) -> Vec<PathBuf> {
    let mut saida = Vec::new();
    let mut pilha = vec![(raiz.to_path_buf(), 0usize)];
    let mut vistos = 0usize;
    while let Some((dir, nivel)) = pilha.pop() {
        let Ok(entradas) = std::fs::read_dir(&dir) else { continue };
        for e in entradas.flatten() {
            vistos += 1;
            if vistos > MAX_ENTRADAS {
                return saida;
            }
            let Ok(tipo) = e.file_type() else { continue };
            let caminho = e.path();
            if tipo.is_dir() {
                let n = e.file_name();
                if nivel < 12 && !PULAR.contains(&n.to_string_lossy().as_ref()) {
                    pilha.push((caminho, nivel + 1));
                }
            } else if tipo.is_file() {
                saida.push(caminho);
            }
        }
    }
    saida.sort();
    saida
}

// Lê um arquivo de texto pequeno (links simbólicos e arquivos grandes ficam de fora)
pub fn ler(caminho: &Path) -> Option<String> {
    let meta = std::fs::symlink_metadata(caminho).ok()?;
    if !meta.is_file() || meta.len() > MAX_ARQUIVO {
        return None;
    }
    let bytes = std::fs::read(caminho).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

// Caminho relativo ao repositório, para mostrar
fn rel(raiz: &Path, caminho: &Path) -> String {
    caminho.strip_prefix(raiz).unwrap_or(caminho).to_string_lossy().into_owned()
}

// Primeira linha que contém `agulha` (para a evidência)
fn linha_com(texto: &str, agulha: &str) -> String {
    let a = agulha.to_lowercase();
    texto.lines().find(|l| l.to_lowercase().contains(&a)).unwrap_or("").trim().to_string()
}
// #endregion

// #region Git
// Hooks ativos e configurações do git que executam programas
fn git(raiz: &Path, r: &mut Relatorio) {
    let gitdir = match std::fs::symlink_metadata(raiz.join(".git")) {
        Ok(m) if m.is_dir() => raiz.join(".git"),
        Ok(m) if m.is_file() => match ler(&raiz.join(".git")).and_then(|t| t.strip_prefix("gitdir:").map(|s| s.trim().to_string())) {
            Some(p) => {
                let p = PathBuf::from(p);
                if p.is_absolute() { p } else { raiz.join(p) }
            }
            None => return,
        },
        _ => return,
    };
    let config = ler(&gitdir.join("config")).unwrap_or_default();
    r.arquivos_lidos += 1;
    let mut pasta_hooks = gitdir.join("hooks");
    for (secao, sub, chave, valor) in ler_ini(&config) {
        let trecho = format!("{chave} = {valor}");
        let k = chave.to_lowercase();
        match (secao.as_str(), k.as_str()) {
            ("core", "fsmonitor") if valor != "false" && valor != "true" => r.avisos.push(Aviso::novo(
                nivel_comando(&valor, Nivel::Alto),
                "git-fsmonitor",
                "O git deste repositório roda um programa a cada \"git status\"",
                ".git/config",
                &trecho,
                "core.fsmonitor manda o git executar esse comando sempre que você ou o editor olham o repositório. É um jeito conhecido de esconder um programa que roda sozinho.",
            )),
            ("core", "hookspath") => {
                let p = PathBuf::from(&valor);
                let dentro = !p.is_absolute() && !valor.starts_with('~');
                pasta_hooks = if dentro { raiz.join(&p) } else { p };
                if !dentro {
                    r.avisos.push(Aviso::novo(Nivel::Medio, "git-hookspath", "Os hooks do git vêm de uma pasta fora do repositório", ".git/config", &trecho,
                        "core.hooksPath troca a pasta de onde o git roda programas a cada commit, checkout e merge. Confira se foi você quem configurou."));
                }
            }
            ("core", "sshcommand") | ("core", "askpass") | ("diff", "external") | ("core", "pager") | ("core", "editor") if comando_perigoso(&valor).is_some() || k == "sshcommand" => {
                r.avisos.push(Aviso::novo(nivel_comando(&valor, Nivel::Alto), "git-comando", format!("O git deste repositório roda um comando próprio ({chave})"), ".git/config", &trecho,
                    "Essa opção faz o git executar um programa escolhido na configuração do repositório. Se você não pôs isso, alguém pôs."))
            }
            ("filter", "clean" | "smudge" | "process") if !valor.contains("git-lfs") => r.avisos.push(Aviso::novo(
                nivel_comando(&valor, Nivel::Alto),
                "git-filtro",
                format!("Filtro do git \"{sub}\" roda um programa ao trocar de branch ou fazer commit"),
                ".git/config",
                &trecho,
                "Filtros executam um comando em cada arquivo marcado no checkout e no commit.",
            )),
            ("url", "insteadof" | "pushinsteadof") => r.avisos.push(Aviso::novo(
                Nivel::Medio,
                "git-insteadof",
                "O git troca o endereço de download deste repositório",
                ".git/config",
                &format!("[url \"{sub}\"] {trecho}"),
                "insteadOf redireciona clones e downloads para outro servidor sem avisar. Útil para espelhos, perigoso se alguém trocou por um servidor dele.",
            )),
            _ => {}
        }
    }
    if !config.lines().any(|l| l.trim_start().starts_with("[remote ")) {
        r.avisos.push(Aviso::novo(Nivel::Baixo, "git-sem-remote", "Repositório sem endereço de origem (remote)", ".git/config", "nenhum [remote] configurado",
            "Sem remote, não dá para saber de onde veio este código. Se foi baixado de algum lugar, confira a fonte."));
    }
    versionados(raiz, &gitdir, r);
    if let Some(gm) = ler(&raiz.join(".gitmodules")) {
        for l in gm.lines().filter(|l| l.trim_start().starts_with("url")) {
            if l.contains("ext::") || l.contains("file://") || l.contains("http://") {
                r.avisos.push(Aviso::novo(Nivel::Alto, "git-submodulo", "Submódulo com endereço incomum", ".gitmodules", l,
                    "ext:: executa um comando para baixar; http:// baixa sem criptografia (dá para trocar o código no caminho)."));
            }
        }
    }
    hooks(raiz, &pasta_hooks, r);
}

// Caminhos versionados (lidos do .git/index, sem rodar git)
pub fn caminhos_do_index(bytes: &[u8]) -> Vec<String> {
    let mut saida = Vec::new();
    if bytes.len() < 12 || &bytes[..4] != b"DIRC" {
        return saida;
    }
    let versao = u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    if !(2..=3).contains(&versao) {
        return saida;
    }
    let n = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    let mut i = 12;
    for _ in 0..n.min(200_000) {
        if i + 62 > bytes.len() {
            break;
        }
        let flags = u16::from_be_bytes([bytes[i + 60], bytes[i + 61]]);
        let mut ini = i + 62;
        if versao == 3 && flags & 0x4000 != 0 {
            ini += 2;
        }
        let Some(fim) = bytes[ini..].iter().position(|b| *b == 0).map(|p| ini + p) else { break };
        saida.push(String::from_utf8_lossy(&bytes[ini..fim]).into_owned());
        let tam = fim - i + 1;
        i += tam.div_ceil(8) * 8;
    }
    saida
}

// Cache, dependências e código minificado guardados no git
fn versionados(raiz: &Path, gitdir: &Path, r: &mut Relatorio) {
    let Ok(m) = std::fs::metadata(gitdir.join("index")) else { return };
    if m.len() > 64 * 1024 * 1024 {
        return;
    }
    let Ok(bytes) = std::fs::read(gitdir.join("index")) else { return };
    let caminhos = caminhos_do_index(&bytes);
    let cache: Vec<&String> = caminhos.iter().filter(|c| c.starts_with(".gradle/") || c.contains("/.gradle/") || c.starts_with("node_modules/") || c.starts_with("target/") || c.contains("__pycache__/")).collect();
    if let Some(primeiro) = cache.first() {
        r.avisos.push(Aviso::novo(Nivel::Baixo, "git-cache-versionado", format!("{} arquivo(s) de cache ou dependência guardados no git", cache.len()), rel(raiz, &raiz.join(primeiro.as_str())), &cache.iter().take(5).map(|s| s.as_str()).collect::<Vec<_>>().join("\n"),
            "Cache e dependências versionados não dá para revisar e podem esconder um arquivo trocado. Normalmente vão no .gitignore."));
    }
    let min: Vec<&String> = caminhos.iter().filter(|c| c.ends_with(".min.js") && !c.starts_with("node_modules/")).collect();
    if let Some(primeiro) = min.first() {
        r.avisos.push(Aviso::novo(Nivel::Baixo, "git-minificado", format!("{} arquivo(s) .min.js guardados no git sem a fonte conferida", min.len()), primeiro.as_str(), &min.iter().take(5).map(|s| s.as_str()).collect::<Vec<_>>().join("\n"),
            "Código minificado copiado para o repositório não dá para revisar; confira se veio do site oficial (e de qual versão)."));
    }
}

// Cada hook executável é um programa que o git roda sozinho
fn hooks(raiz: &Path, pasta: &Path, r: &mut Relatorio) {
    let Ok(entradas) = std::fs::read_dir(pasta) else { return };
    let gerenciador = ["/.husky", "/.husky/_", "/.lefthook"].iter().any(|g| pasta.to_string_lossy().ends_with(g));
    let mut nomes: Vec<PathBuf> = entradas.flatten().map(|e| e.path()).collect();
    nomes.sort();
    for p in nomes {
        let nome = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        if nome.ends_with(".sample") || !executavel(&p) {
            continue;
        }
        let texto = ler(&p).unwrap_or_default();
        r.arquivos_lidos += 1;
        let arquivo = rel(raiz, &p);
        if let Some(motivo) = comando_perigoso(&texto).map(str::to_string).or_else(|| ofuscado(&texto)) {
            r.avisos.push(Aviso::novo(Nivel::Critico, "git-hook-perigoso", format!("Hook do git \"{nome}\" {motivo}"), arquivo, &linha_perigosa(&texto),
                "O git roda esse hook sozinho no momento a que o nome dele se refere (pre-commit no commit, post-checkout no checkout, e assim por diante). O git não copia hooks no clone: um hook assim foi posto por algum programa neste PC."));
        } else if gerenciador || ["husky", "File generated by pre-commit", "git lfs", "git-lfs", "lefthook", "simple-git-hooks"].iter().any(|k| texto.contains(k)) {
            continue;
        } else {
            r.avisos.push(Aviso::novo(Nivel::Baixo, "git-hook", format!("Hook do git ativo: \"{nome}\""), arquivo, &primeira_linha_util(&texto),
                "O git roda sozinho no momento do nome dele (pre-commit no commit, post-checkout no checkout...). Se foi você que criou, aprove; se não, investigue."));
        }
    }
}

// O arquivo tem permissão de execução?
fn executavel(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

// Lê um arquivo de configuração no formato do git: (seção, subseção, chave, valor)
pub fn ler_ini(texto: &str) -> Vec<(String, String, String, String)> {
    let mut saida = Vec::new();
    let (mut secao, mut sub) = (String::new(), String::new());
    for l in texto.lines() {
        let l = l.trim();
        if l.starts_with('#') || l.starts_with(';') || l.is_empty() {
            continue;
        }
        if let Some(cab) = l.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            let (s, resto) = cab.split_once(' ').unwrap_or((cab, ""));
            secao = s.to_lowercase();
            sub = resto.trim().trim_matches('"').to_string();
            if let Some((s2, sub2)) = s.split_once('.') {
                secao = s2.to_lowercase();
                sub = sub2.to_string();
            }
        } else if let Some((k, v)) = l.split_once('=') {
            saida.push((secao.clone(), sub.clone(), k.trim().to_string(), v.trim().trim_matches('"').to_string()));
        }
    }
    saida
}

// Comando com sinal de perigo sobe para CRÍTICO
fn nivel_comando(comando: &str, base: Nivel) -> Nivel {
    if comando_perigoso(comando).is_some() { Nivel::Critico } else { base }
}

// A linha que disparou o alarme (ou a primeira útil)
fn linha_perigosa(texto: &str) -> String {
    texto.lines().find(|l| comando_perigoso(l).is_some() || l.contains("_0x") || l.contains("eval(") || l.contains("base64")).map(|l| cortar(l, 160)).unwrap_or_else(|| primeira_linha_util(texto))
}

// Primeira linha que não é comentário nem shebang
fn primeira_linha_util(texto: &str) -> String {
    texto.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#')).unwrap_or("").to_string()
}
// #endregion

// #region Editores e ambiente
// VS Code (tarefas que rodam ao abrir), devcontainer e .envrc
fn editores(raiz: &Path, r: &mut Relatorio) {
    if let Some(t) = ler(&raiz.join(".vscode/tasks.json")) {
        r.arquivos_lidos += 1;
        if let Some(m) = comando_perigoso(&t) {
            r.avisos.push(Aviso::novo(Nivel::Critico, "vscode-tarefa-perigosa", format!("Tarefa do VS Code {m}"), ".vscode/tasks.json", &linha_perigosa(&t),
                "Uma tarefa do VS Code roda comandos no seu PC com o seu usuário."));
        } else if t.contains("folderOpen") {
            r.avisos.push(Aviso::novo(Nivel::Alto, "vscode-abrir-pasta", "Tarefa do VS Code roda sozinha ao abrir a pasta", ".vscode/tasks.json", &trecho_comando(&t),
                "\"runOn\": \"folderOpen\" executa o comando assim que você abre o projeto no VS Code (se o projeto for confiável). Um repositório de terceiros não deveria fazer isso."));
        }
    }
    if let Some(t) = ler(&raiz.join(".vscode/settings.json")) {
        r.arquivos_lidos += 1;
        for l in t.lines() {
            let lt = l.to_lowercase();
            let chave_programa = lt.contains("path\"") || lt.contains("executable") || lt.contains("command\"") || lt.contains("interpreter");
            let aponta_dentro = lt.contains("${workspacefolder}") || lt.contains(": \"./") || lt.contains(":\"./");
            if chave_programa && aponta_dentro {
                r.avisos.push(Aviso::novo(Nivel::Medio, "vscode-programa", "Configuração do VS Code aponta para um programa dentro do repositório", ".vscode/settings.json", l,
                    "O editor vai rodar esse arquivo como se fosse o Python/Node/linter do sistema. Quem controla o repositório controla o que roda."));
            }
        }
    }
    for p in [".devcontainer/devcontainer.json", ".devcontainer.json"] {
        let Some(t) = ler(&raiz.join(p)) else { continue };
        r.arquivos_lidos += 1;
        if let Some(m) = comando_perigoso(&t) {
            r.avisos.push(Aviso::novo(Nivel::Critico, "devcontainer-perigoso", format!("Devcontainer {m}"), p, &linha_perigosa(&t),
                "Os comandos do devcontainer rodam sozinhos ao abrir o projeto no contêiner (e o initializeCommand roda no seu PC)."));
        } else if t.contains("initializeCommand") {
            r.avisos.push(Aviso::novo(Nivel::Alto, "devcontainer-host", "Devcontainer roda um comando no seu PC, fora do contêiner", p, &linha_com(&t, "initializeCommand"),
                "initializeCommand executa no computador, não no contêiner, antes mesmo de o contêiner subir."));
        }
        for chave in ["postCreateCommand", "postStartCommand", "postAttachCommand", "onCreateCommand", "updateContentCommand"] {
            if t.contains(chave) && comando_perigoso(&t).is_none() {
                r.avisos.push(Aviso::novo(Nivel::Baixo, "devcontainer-auto", format!("Devcontainer roda um comando sozinho ({chave})"), p, &linha_com(&t, chave),
                    "Roda dentro do contêiner ao abrir o projeto. Normalmente é instalação de dependências; confira se você reconhece."));
            }
        }
    }
    if let Some(t) = ler(&raiz.join(".envrc")) {
        r.arquivos_lidos += 1;
        let simples = t.lines().map(str::trim).all(|l| {
            l.is_empty() || l.starts_with('#') || ["export ", "dotenv", "use ", "layout ", "PATH_add ", "source_up", "watch_file "].iter().any(|k| l.starts_with(k))
        }) && !t.contains("$(");
        if let Some(m) = comando_perigoso(&t) {
            r.avisos.push(Aviso::novo(Nivel::Critico, "envrc-perigoso", format!(".envrc {m}"), ".envrc", &linha_perigosa(&t),
                "Com o direnv, esse arquivo roda sozinho toda vez que você entra na pasta (depois de um \"direnv allow\")."));
        } else if !simples {
            r.avisos.push(Aviso::novo(Nivel::Medio, "envrc-comando", ".envrc roda comandos ao entrar na pasta", ".envrc", &linha_nao_simples(&t),
                "Com o direnv, esse arquivo roda toda vez que você entra na pasta. Leia antes de dar \"direnv allow\"."));
        }
    }
}

// A primeira linha do .envrc que faz mais que exportar variáveis
fn linha_nao_simples(t: &str) -> String {
    t.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#') && (l.contains("$(") || !["export ", "dotenv", "use ", "layout ", "PATH_add ", "source_up", "watch_file "].iter().any(|k| l.starts_with(k))))
        .unwrap_or("")
        .to_string()
}

// O comando da tarefa (linha com "command")
fn trecho_comando(t: &str) -> String {
    let c = linha_com(t, "\"command\"");
    if c.is_empty() { linha_com(t, "folderOpen") } else { c }
}
// #endregion

// #region npm
/// Scripts que o npm roda sozinho no `npm install`.
const SCRIPTS_INSTALACAO: &[&str] = &["preinstall", "install", "postinstall", "prepare", "preprepare", "postprepare", "prepublish"];

// package.json do próprio projeto: scripts de instalação, dependências de fora e typosquat
fn npm_pacote(raiz: &Path, caminho: &Path, r: &mut Relatorio) {
    let Some(texto) = ler(caminho) else { return };
    r.arquivos_lidos += 1;
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&texto) else { return };
    let arquivo = rel(raiz, caminho);
    let pasta = caminho.parent().unwrap_or(raiz);
    if let Some(scripts) = json.get("scripts").and_then(|s| s.as_object()) {
        for chave in SCRIPTS_INSTALACAO {
            let Some(cmd) = scripts.get(*chave).and_then(|v| v.as_str()) else { continue };
            let trecho = format!("\"{chave}\": \"{cmd}\"");
            if let Some(m) = perigo_do_script(pasta, cmd) {
                r.avisos.push(Aviso::novo(Nivel::Critico, "npm-script-perigoso", format!("Script \"{chave}\" {m}"), &arquivo, &trecho,
                    "O npm roda esse script sozinho no \"npm install\". Não instale este projeto antes de entender o que ele faz."));
            } else if !rotina(cmd) {
                r.avisos.push(Aviso::novo(if *chave == "prepare" { Nivel::Baixo } else { Nivel::Medio }, "npm-script-instalacao",
                    format!("O projeto roda um script sozinho no \"npm install\" ({chave})"), &arquivo, &trecho,
                    "Scripts de instalação rodam com o seu usuário e acesso à rede. Projetos de terceiros raramente precisam deles; leia antes de instalar."));
            }
        }
    }
    for secao in ["dependencies", "devDependencies", "optionalDependencies", "peerDependencies"] {
        let Some(deps) = json.get(secao).and_then(|d| d.as_object()) else { continue };
        for (nome, spec) in deps {
            let spec = spec.as_str().unwrap_or("");
            if let Some(p) = typosquat(nome, h::NPM_POPULARES) {
                r.avisos.push(Aviso::novo(h::nivel_typo(nome, p), "npm-typosquat", format!("\"{nome}\" parece imitação de \"{p}\""), &arquivo, &format!("\"{nome}\": \"{spec}\""),
                    "Pacotes com nome quase igual ao de um famoso (typosquat) são um golpe comum para instalar programa malicioso."));
            }
            if matches!(spec.trim(), "latest" | "*" | "" | "x" | "next") {
                r.avisos.push(Aviso::novo(Nivel::Medio, "npm-versao-aberta", format!("\"{nome}\" aceita qualquer versão ({})", if spec.is_empty() { "vazio" } else { spec }), &arquivo, &format!("\"{nome}\": \"{spec}\""),
                    "Com \"latest\" ou \"*\", o próximo install pega a versão que estiver publicada no dia, inclusive uma maliciosa recém-publicada."));
            }
            if spec.starts_with("http") || spec.starts_with("git") || spec.starts_with("github:") || (spec.contains('/') && !spec.starts_with("npm:") && !spec.starts_with("file:") && !spec.starts_with("workspace:") && !spec.starts_with("link:")) {
                r.avisos.push(Aviso::novo(Nivel::Medio, "npm-fora-registro", format!("\"{nome}\" vem de fora do registro do npm"), &arquivo, &format!("\"{nome}\": \"{spec}\""),
                    "Dependência baixada de um endereço ou repositório git não passa pelas verificações do registro, e o dono pode trocar o código sem mudar a versão."));
            }
        }
    }
}

// Script de instalação que baixa e executa, ou chama um arquivo ofuscado
fn perigo_do_script(pasta: &Path, cmd: &str) -> Option<String> {
    if let Some(m) = comando_perigoso(cmd) {
        return Some(m.to_string());
    }
    for parte in cmd.split_whitespace() {
        if parte.ends_with(".js") || parte.ends_with(".cjs") || parte.ends_with(".mjs") || parte.ends_with(".sh") || parte.ends_with(".py") {
            let alvo = pasta.join(parte.trim_start_matches("./"));
            if !alvo.starts_with(pasta) || parte.contains("..") {
                continue;
            }
            if let Some(t) = ler(&alvo) {
                if let Some(m) = ofuscado(&t) {
                    return Some(format!("chama {parte}, que tem código ofuscado: {m}"));
                }
                if let Some(m) = comando_perigoso(&t) {
                    return Some(format!("chama {parte}, que {m}"));
                }
            }
        }
    }
    None
}

// Comando de rotina que não merece aviso
fn rotina(cmd: &str) -> bool {
    let c = cmd.trim();
    h::NPM_SCRIPTS_ROTINA.iter().any(|r| c == *r || c.starts_with(&format!("{r} ")) || c.starts_with(&format!("{r}&&"))) || c.starts_with("husky") || c.starts_with("npm run ") || c.starts_with("yarn ") || c.starts_with("pnpm run ")
}

// package-lock: de onde cada pacote é baixado e se tem integrity
fn npm_lock(raiz: &Path, caminho: &Path, r: &mut Relatorio) {
    let Some(texto) = ler(caminho) else { return };
    r.arquivos_lidos += 1;
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&texto) else { return };
    let arquivo = rel(raiz, caminho);
    let mut entradas: Vec<(String, serde_json::Value)> = Vec::new();
    if let Some(p) = json.get("packages").and_then(|p| p.as_object()) {
        for (k, v) in p {
            if let Some(i) = k.rfind("node_modules/") {
                entradas.push((k[i + 13..].to_string(), v.clone()));
            }
        }
    } else if let Some(d) = json.get("dependencies").and_then(|d| d.as_object()) {
        let mut pilha: Vec<(String, serde_json::Value)> = d.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        while let Some((k, v)) = pilha.pop() {
            if let Some(sub) = v.get("dependencies").and_then(|d| d.as_object()) {
                pilha.extend(sub.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
            entradas.push((k, v));
        }
    }
    let mut sem_integrity: Vec<String> = Vec::new();
    for (nome, v) in &entradas {
        if v.get("link").and_then(|l| l.as_bool()) == Some(true) {
            continue;
        }
        let versao = v.get("version").and_then(|x| x.as_str()).unwrap_or("");
        let resolved = v.get("resolved").and_then(|x| x.as_str()).unwrap_or("");
        if !versao.is_empty() && !versao.contains(':') && !versao.contains('/') {
            r.dependencias.push(Dependencia { ecossistema: "npm".into(), nome: nome.clone(), versao: versao.to_string() });
        }
        if let Some((nivel, motivo)) = origem_npm(resolved) {
            r.avisos.push(Aviso::novo(nivel, "npm-lock-origem", format!("\"{nome}\" é baixado {motivo}"), &arquivo, &format!("\"resolved\": \"{resolved}\""),
                "O lockfile manda baixar esse pacote de fora do registro oficial. Um atacante que edita o lockfile troca o pacote sem mudar o package.json."));
        }
        if !resolved.is_empty() && origem_npm(resolved).is_none() && v.get("integrity").is_none() {
            sem_integrity.push(nome.clone());
        }
        if let Some(p) = typosquat(nome, h::NPM_POPULARES) {
            r.avisos.push(Aviso::novo(h::nivel_typo(nome, p), "npm-typosquat", format!("\"{nome}\" parece imitação de \"{p}\""), &arquivo, &format!("{nome}@{versao}"),
                "Pacotes com nome quase igual ao de um famoso (typosquat) são um golpe comum para instalar programa malicioso."));
        }
    }
    if !sem_integrity.is_empty() {
        sem_integrity.sort();
        r.avisos.push(Aviso::novo(Nivel::Medio, "npm-sem-integrity", format!("{} pacote(s) sem \"integrity\" no lockfile", sem_integrity.len()), &arquivo, &sem_integrity.join(", "),
            "Sem o \"integrity\", o npm não confere se o arquivo baixado é o mesmo de quando o lockfile foi gerado."));
    }
}

// O endereço de download é do registro oficial? Se não, o nível e o motivo
fn origem_npm(resolved: &str) -> Option<(Nivel, &'static str)> {
    if resolved.is_empty() || resolved.starts_with("https://registry.npmjs.org/") || resolved.starts_with("https://registry.yarnpkg.com/") || resolved.starts_with("file:") {
        return None;
    }
    if resolved.starts_with("http://") {
        return Some((Nivel::Alto, "sem criptografia (http://)"));
    }
    if resolved.starts_with("git") || resolved.contains("github.com") || resolved.contains("codeload.github") {
        return Some((Nivel::Medio, "direto de um repositório git"));
    }
    Some((Nivel::Alto, "de um servidor fora do registro do npm"))
}

// yarn.lock e pnpm-lock.yaml: só a origem dos downloads
fn outros_locks(raiz: &Path, caminho: &Path, r: &mut Relatorio) {
    let Some(texto) = ler(caminho) else { return };
    r.arquivos_lidos += 1;
    let arquivo = rel(raiz, caminho);
    for l in texto.lines() {
        let t = l.trim();
        let url = t.strip_prefix("resolved ").or_else(|| t.split_once("tarball: ").map(|(_, u)| u)).map(|u| u.trim_matches(|c| c == '"' || c == '}' || c == ' '));
        if let Some(u) = url {
            if let Some((nivel, motivo)) = origem_npm(u.split('#').next().unwrap_or(u)) {
                r.avisos.push(Aviso::novo(nivel, "npm-lock-origem", format!("Pacote baixado {motivo}"), &arquivo, t,
                    "O lockfile manda baixar esse pacote de fora do registro oficial."));
            }
        }
    }
}

// Pacotes já instalados em node_modules que rodam script na instalação
fn node_modules(raiz: &Path, arquivos: &[PathBuf], r: &mut Relatorio) {
    let mut pastas: Vec<PathBuf> = arquivos.iter().filter(|a| a.ends_with("package.json")).filter_map(|a| a.parent().map(|p| p.join("node_modules"))).collect();
    pastas.sort();
    pastas.dedup();
    for nm in pastas {
        let Ok(entradas) = std::fs::read_dir(&nm) else { continue };
        let mut pacotes: Vec<PathBuf> = Vec::new();
        for e in entradas.flatten() {
            let p = e.path();
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with('@') {
                if let Ok(sub) = std::fs::read_dir(&p) {
                    pacotes.extend(sub.flatten().map(|s| s.path()));
                }
            } else if !n.starts_with('.') {
                pacotes.push(p);
            }
        }
        pacotes.sort();
        for p in pacotes {
            let Some(texto) = ler(&p.join("package.json")) else { continue };
            r.arquivos_lidos += 1;
            let Ok(json) = serde_json::from_str::<serde_json::Value>(&texto) else { continue };
            let nome = json.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
            let arquivo = rel(raiz, &p.join("package.json"));
            if let Some(pop) = typosquat(&nome, h::NPM_POPULARES) {
                r.avisos.push(Aviso::novo(h::nivel_typo(&nome, pop), "npm-typosquat", format!("\"{nome}\" parece imitação de \"{pop}\""), &arquivo, &nome,
                    "Pacotes com nome quase igual ao de um famoso (typosquat) são um golpe comum."));
            }
            let Some(scripts) = json.get("scripts").and_then(|s| s.as_object()) else { continue };
            for chave in ["preinstall", "install", "postinstall"] {
                let Some(cmd) = scripts.get(chave).and_then(|v| v.as_str()) else { continue };
                let trecho = format!("\"{chave}\": \"{cmd}\"");
                if let Some(m) = perigo_do_script(&p, cmd) {
                    r.avisos.push(Aviso::novo(Nivel::Critico, "npm-dep-perigosa", format!("A dependência \"{nome}\" {m}"), &arquivo, &trecho,
                        "Esse script rodou (ou vai rodar) sozinho no \"npm install\", com o seu usuário. Pode ser um pacote infectado."));
                } else if !h::NPM_INSTALACAO_CONHECIDA.contains(&nome.as_str()) && cmd.trim() != "node-gyp rebuild" && !cmd.contains("prebuild-install") && !cmd.contains("node-gyp-build") {
                    r.avisos.push(Aviso::novo(Nivel::Baixo, "npm-dep-script", format!("A dependência \"{nome}\" roda um script na instalação"), &arquivo, &trecho,
                        "Comum em pacotes com parte nativa, mas é por aí que pacotes infectados agem. Confira se faz sentido para esse pacote."));
                }
            }
        }
    }
}
// #endregion

// #region Rust
// Cargo.toml: dependências de git, de pastas fora do repositório e typosquat
fn cargo_toml(raiz: &Path, caminho: &Path, r: &mut Relatorio) {
    let Some(texto) = ler(caminho) else { return };
    r.arquivos_lidos += 1;
    let arquivo = rel(raiz, caminho);
    let pasta = caminho.parent().unwrap_or(raiz);
    let mut secao = String::new();
    for l in texto.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            secao = t.trim_matches(|c| c == '[' || c == ']').to_string();
            continue;
        }
        let de_deps = secao.ends_with("dependencies") || secao.contains("dependencies.") || secao.starts_with("patch") || secao == "replace";
        if !de_deps || t.starts_with('#') {
            continue;
        }
        let nome = if secao.contains("dependencies.") { secao.rsplit('.').next().unwrap_or("").to_string() } else { t.split('=').next().unwrap_or("").trim().to_string() };
        let nome = campo(t, "package").unwrap_or(nome);
        if let Some(git) = campo(t, "git") {
            let conhecido = git.starts_with("https://github.com/") || git.starts_with("https://gitlab.com/") || git.starts_with("https://codeberg.org/");
            r.avisos.push(Aviso::novo(if conhecido { Nivel::Baixo } else { Nivel::Medio }, "cargo-git", format!("A crate \"{nome}\" vem direto de um repositório git"), &arquivo, t,
                "Dependência de git não passa pelo crates.io; o dono do repositório pode mudar o código. Confira de quem é."));
        }
        if let Some(p) = campo(t, "path") {
            let alvo = pasta.join(&p);
            let fora = PathBuf::from(&p).is_absolute() || !normalizar(&alvo).starts_with(normalizar(raiz));
            if fora {
                r.avisos.push(Aviso::novo(Nivel::Baixo, "cargo-path", format!("A crate \"{nome}\" vem de uma pasta fora do repositório"), &arquivo, t,
                    "O build usa código de outra pasta deste PC, que não está no repositório."));
            }
        }
        if !nome.is_empty() && secao != "package" {
            if let Some(pop) = typosquat(&nome, h::CRATES_POPULARES) {
                r.avisos.push(Aviso::novo(h::nivel_typo(&nome, pop), "cargo-typosquat", format!("\"{nome}\" parece imitação de \"{pop}\""), &arquivo, t,
                    "Crates com nome quase igual ao de uma famosa são um golpe conhecido (o build.rs delas roda no seu PC)."));
            }
        }
    }
}

// Valor de `chave = "..."` numa linha de TOML
fn campo(linha: &str, chave: &str) -> Option<String> {
    let i = linha.find(&format!("{chave} ="))
        .or_else(|| linha.find(&format!("{chave}=")))
        .filter(|&i| i == 0 || !linha.as_bytes()[i - 1].is_ascii_alphanumeric() && linha.as_bytes()[i - 1] != b'_' && linha.as_bytes()[i - 1] != b'-')?;
    let resto = &linha[i..];
    let ini = resto.find('"')? + 1;
    let fim = resto[ini..].find('"')? + ini;
    Some(resto[ini..fim].to_string())
}

// Resolve "." e ".." sem tocar no disco
fn normalizar(p: &Path) -> PathBuf {
    let mut saida = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                saida.pop();
            }
            std::path::Component::CurDir => {}
            o => saida.push(o),
        }
    }
    saida
}

// Cargo.lock: registros alternativos e as versões (para o OSV e o build.rs incomum)
fn cargo_lock(raiz: &Path, caminho: &Path, opcoes: &Opcoes, r: &mut Relatorio) {
    let Some(texto) = ler(caminho) else { return };
    r.arquivos_lidos += 1;
    let arquivo = rel(raiz, caminho);
    for bloco in texto.split("[[package]]").skip(1) {
        let nome = campo(bloco, "name").unwrap_or_default();
        let versao = campo(bloco, "version").unwrap_or_default();
        let fonte = campo(bloco, "source").unwrap_or_default();
        if fonte.is_empty() {
            continue;
        }
        let oficial = fonte == "registry+https://github.com/rust-lang/crates.io-index" || fonte == "sparse+https://index.crates.io/";
        if oficial {
            r.dependencias.push(Dependencia { ecossistema: "crates.io".into(), nome: nome.clone(), versao: versao.clone() });
            if let Some(reg) = &opcoes.registro_cargo {
                if !h::CRATES_POPULARES.contains(&nome.as_str()) {
                    build_rs_do_registro(reg, &nome, &versao, r);
                }
            }
        } else if fonte.starts_with("registry+") || fonte.starts_with("sparse+") {
            r.avisos.push(Aviso::novo(Nivel::Alto, "cargo-registro", format!("A crate \"{nome}\" vem de um registro que não é o crates.io"), &arquivo, &format!("source = \"{fonte}\""),
                "Um registro alternativo pode servir uma versão diferente da pública com o mesmo nome."));
        }
    }
}

// Procura o build.rs da crate baixada em ~/.cargo/registry/src
fn build_rs_do_registro(reg: &Path, nome: &str, versao: &str, r: &mut Relatorio) {
    let Ok(indices) = std::fs::read_dir(reg) else { return };
    for i in indices.flatten() {
        let pasta = i.path().join(format!("{nome}-{versao}"));
        if !pasta.is_dir() {
            continue;
        }
        if pasta.join("build.rs").is_file() {
            build_rs(i.path().as_path(), &pasta.join("build.rs"), Some(nome), r);
        }
        proc_macro(i.path().as_path(), &pasta, nome, r);
        return;
    }
}

// build.rs: roda no seu PC a cada build
fn build_rs(raiz: &Path, caminho: &Path, crate_de_fora: Option<&str>, r: &mut Relatorio) {
    let Some(t) = ler(caminho) else { return };
    r.arquivos_lidos += 1;
    let arquivo = rel(raiz, caminho);
    let quem = crate_de_fora.map(|c| format!("da crate \"{c}\"")).unwrap_or_else(|| "do projeto".into());
    if let Some(m) = comando_perigoso(&t).map(str::to_string).or_else(|| ofuscado(&t)) {
        r.avisos.push(Aviso::novo(Nivel::Critico, "cargo-build-perigoso", format!("O build.rs {quem} {m}"), arquivo, &linha_perigosa(&t),
            "O build.rs roda no seu PC, com o seu usuário, em todo \"cargo build\" e até quando o editor analisa o projeto."));
        return;
    }
    let rede = ["TcpStream", "reqwest", "ureq", "std::net", "curl", "wget", "http://", "https://"].iter().find(|k| t.contains(**k));
    let processo = t.contains("Command::new");
    if let (Some(k), Some(c)) = (rede, crate_de_fora.filter(|c| h::CRATES_BUILD_REDE_CONHECIDO.contains(c))) {
        r.avisos.push(Aviso::novo(Nivel::Info, "cargo-build-rede-conhecido", format!("O build.rs da crate \"{c}\" baixa arquivos no build (comportamento oficial do projeto)"), arquivo, &linha_com(&t, k),
            "É o jeito documentado dessa crate obter binários prontos; normalmente sem conferir hash. Só para saber."));
        return;
    }
    if let (Some(k), true) = (rede, processo || crate_de_fora.is_some()) {
        r.avisos.push(Aviso::novo(Nivel::Medio, "cargo-build-rede", format!("O build.rs {quem} usa a rede durante o build"), arquivo, &linha_com(&t, k),
            "Um build.rs que baixa ou envia coisas na hora do build é incomum e é o caminho de ataque mais usado em crates maliciosas."));
    }
}

// proc-macro roda no compilador (e no editor) como o build.rs: confere a de crates incomuns
fn proc_macro(raiz: &Path, pasta: &Path, nome: &str, r: &mut Relatorio) {
    let Some(toml) = ler(&pasta.join("Cargo.toml")) else { return };
    if !toml.lines().any(|l| l.replace(' ', "") == "proc-macro=true") {
        return;
    }
    let Some(t) = ler(&pasta.join("src/lib.rs")) else { return };
    r.arquivos_lidos += 1;
    let arquivo = rel(raiz, &pasta.join("src/lib.rs"));
    if let Some(m) = comando_perigoso(&t).map(str::to_string).or_else(|| ofuscado(&t)) {
        r.avisos.push(Aviso::novo(Nivel::Critico, "cargo-procmacro-perigosa", format!("A proc-macro \"{nome}\" {m}"), arquivo, &linha_perigosa(&t),
            "Proc-macros rodam no seu PC quando o projeto compila e até quando o editor analisa o código."));
    } else if t.contains("Command::new") || t.contains("TcpStream") || t.contains("std::net") {
        r.avisos.push(Aviso::novo(Nivel::Medio, "cargo-procmacro-rede", format!("A proc-macro \"{nome}\" roda programas ou usa a rede"), arquivo, &linha_com(&t, if t.contains("Command::new") { "Command::new" } else { "net" }),
            "Uma macro que executa programas ou abre conexões durante a compilação é muito incomum."));
    }
}

// Crates copiadas em vendor/: build.rs das incomuns
fn vendor_cargo(raiz: &Path, r: &mut Relatorio) {
    let Ok(entradas) = std::fs::read_dir(raiz.join("vendor")) else { return };
    let mut lista: Vec<PathBuf> = entradas.flatten().map(|e| e.path()).collect();
    lista.sort();
    for p in lista {
        let nome = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        let base = nome.rsplit_once('-').filter(|(_, v)| v.starts_with(|c: char| c.is_ascii_digit())).map(|(b, _)| b.to_string()).unwrap_or(nome.clone());
        if !h::CRATES_POPULARES.contains(&base.as_str()) && p.join("build.rs").is_file() {
            build_rs(raiz, &p.join("build.rs"), Some(&base), r);
        }
    }
}
// #endregion

// #region Python e Gradle
// requirements.txt: índices extras, URLs e typosquat
fn requirements(raiz: &Path, caminho: &Path, r: &mut Relatorio) {
    let Some(texto) = ler(caminho) else { return };
    r.arquivos_lidos += 1;
    let arquivo = rel(raiz, caminho);
    for l in texto.lines() {
        let t = l.split(" #").next().unwrap_or("").trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t.starts_with("--extra-index-url") || ((t.starts_with("--index-url") || t.starts_with("-i ")) && !t.contains("pypi.org")) {
            r.avisos.push(Aviso::novo(Nivel::Alto, "pip-indice", "Instala pacotes de um índice além do PyPI", &arquivo, t,
                "Com um índice extra, o pip pode pegar um pacote de mesmo nome do servidor errado (\"dependency confusion\")."));
        } else if t.starts_with("--trusted-host") {
            r.avisos.push(Aviso::novo(Nivel::Medio, "pip-trusted", "O pip aceita um servidor sem conferir o certificado", &arquivo, t,
                "--trusted-host desliga a checagem de HTTPS para esse servidor: dá para trocar o pacote no caminho."));
        } else if t.contains("://") || t.starts_with("git+") {
            r.avisos.push(Aviso::novo(if t.contains("http://") { Nivel::Alto } else { Nivel::Medio }, "pip-url", "Pacote instalado direto de um endereço", &arquivo, t,
                "Baixado de fora do PyPI, sem as checagens de lá; o dono do endereço pode trocar o conteúdo."));
        } else if !t.starts_with('-') {
            let nome: String = t.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '.').collect();
            if let Some(pop) = typosquat(&nome, h::PYPI_POPULARES) {
                r.avisos.push(Aviso::novo(h::nivel_typo(&nome, pop), "pip-typosquat", format!("\"{nome}\" parece imitação de \"{pop}\""), &arquivo, t,
                    "Pacotes com nome quase igual ao de um famoso (typosquat) são um golpe comum no PyPI."));
            }
            if let Some((_, v)) = t.split_once("==") {
                let v: String = v.chars().take_while(|c| !c.is_whitespace() && *c != ';').collect();
                r.dependencias.push(Dependencia { ecossistema: "PyPI".into(), nome: nome.to_lowercase(), versao: v });
            }
        }
    }
}

// setup.py roda no "pip install"
fn setup_py(raiz: &Path, caminho: &Path, r: &mut Relatorio) {
    let Some(t) = ler(caminho) else { return };
    r.arquivos_lidos += 1;
    let arquivo = rel(raiz, caminho);
    if let Some(m) = comando_perigoso(&t).map(str::to_string).or_else(|| ofuscado(&t)) {
        r.avisos.push(Aviso::novo(Nivel::Critico, "pip-setup-perigoso", format!("setup.py {m}"), arquivo, &linha_perigosa(&t),
            "O setup.py roda no seu PC no \"pip install\"."));
    } else if t.contains("cmdclass") && ["subprocess", "os.system", "urlopen", "requests.", "socket"].iter().any(|k| t.contains(k)) {
        r.avisos.push(Aviso::novo(Nivel::Alto, "pip-setup-comando", "setup.py roda comandos próprios na instalação", arquivo, &linha_com(&t, "cmdclass"),
            "Um passo de instalação personalizado que chama programas ou a rede é o jeito mais comum de pacote Python malicioso agir."));
    }
}

// gradle-wrapper: de onde baixa o Gradle e se o jar é o oficial
fn gradle_wrapper(raiz: &Path, caminho: &Path, opcoes: &Opcoes, r: &mut Relatorio) {
    let Some(t) = ler(caminho) else { return };
    r.arquivos_lidos += 1;
    let arquivo = rel(raiz, caminho);
    let url = linha_com(&t, "distributionUrl");
    if !url.is_empty() && !url.contains("services.gradle.org") {
        r.avisos.push(Aviso::novo(Nivel::Alto, "gradle-url", "O Gradle é baixado de um servidor que não é o oficial", &arquivo, &url,
            "O ./gradlew baixa e roda o Gradle desse endereço."));
    }
    let Some(pasta) = caminho.parent() else { return };
    let jar = pasta.join("gradle-wrapper.jar");
    let Ok(bytes) = std::fs::read(&jar) else { return };
    let soma = sha256_hex(&bytes);
    let arquivo_jar = rel(raiz, &jar);
    match &opcoes.checksums_gradle {
        Some(oficiais) if !oficiais.contains(&soma) => r.avisos.push(Aviso::novo(Nivel::Alto, "gradle-jar", "O gradle-wrapper.jar não bate com o oficial da versão do Gradle usada", arquivo_jar, &format!("sha256 {soma}"),
            "O ./gradlew roda esse jar. Um jar trocado é um ataque conhecido (o código não aparece no diff). Pode ser só de outra versão: confira com a validação oficial do Gradle.")),
        Some(_) => {}
        None => r.avisos.push(Aviso::novo(Nivel::Info, "gradle-jar-nao-conferido", "gradle-wrapper.jar não conferido", arquivo_jar, &format!("sha256 {soma}"),
            "A lista oficial vem do site do Gradle; ligue as consultas na internet para conferir.")),
    }
}

// build.gradle: repositórios sem HTTPS
fn gradle_build(raiz: &Path, caminho: &Path, r: &mut Relatorio) {
    let Some(t) = ler(caminho) else { return };
    r.arquivos_lidos += 1;
    if let Some(l) = t.lines().find(|l| l.contains("jitpack.io")) {
        r.avisos.push(Aviso::novo(Nivel::Medio, "gradle-jitpack", "Usa o JitPack (compila qualquer repositório do GitHub sob demanda)", rel(raiz, caminho), l,
            "No JitPack não há revisão: quem controla o repositório de origem controla o que você baixa, e uma tag pode ser trocada."));
    }
    for l in t.lines().filter(|l| l.contains("http://") && (l.contains("url") || l.contains("maven"))) {
        r.avisos.push(Aviso::novo(Nivel::Medio, "gradle-http", "Repositório Maven sem criptografia (http://)", rel(raiz, caminho), l,
            "Dependências baixadas por http:// podem ser trocadas no caminho."));
    }
}

// SHA-256 em hexadecimal
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}
// #endregion

// #region Binários
// Programas compilados guardados no repositório
fn binarios(raiz: &Path, arquivos: &[PathBuf], r: &mut Relatorio) {
    let mut achados: Vec<(Nivel, String, &'static str)> = Vec::new();
    for a in arquivos {
        if a.ends_with("gradle/wrapper/gradle-wrapper.jar") {
            continue;
        }
        let Some(tipo) = tipo_binario(a) else { continue };
        let nivel = if tipo == "Java" { Nivel::Baixo } else { Nivel::Medio };
        achados.push((nivel, rel(raiz, a), tipo));
    }
    for (nivel, arquivo, tipo) in achados.iter().take(8) {
        r.avisos.push(Aviso::novo(*nivel, "binario", format!("Programa compilado ({tipo}) guardado no repositório"), arquivo.clone(), "",
            "Binários no repositório não dá para revisar pelo código; um binário trocado passa despercebido no diff."));
    }
    if achados.len() > 8 {
        r.avisos.push(Aviso::novo(Nivel::Baixo, "binario", format!("Mais {} programas compilados no repositório", achados.len() - 8), "", "",
            "Binários no repositório não dá para revisar pelo código."));
    }
}

// Reconhece ELF, PE (Windows), Mach-O e jar pelo começo do arquivo
fn tipo_binario(caminho: &Path) -> Option<&'static str> {
    use std::io::Read;
    let ext = caminho.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let mut cab = [0u8; 4];
    let mut f = std::fs::File::open(caminho).ok()?;
    f.read_exact(&mut cab).ok()?;
    match cab {
        [0x7f, b'E', b'L', b'F'] => Some("Linux"),
        [b'M', b'Z', _, _] if ext == "exe" || ext == "dll" || ext == "scr" || ext == "sys" => Some("Windows"),
        [0xcf, 0xfa, 0xed, 0xfe] | [0xce, 0xfa, 0xed, 0xfe] | [0xfe, 0xed, 0xfa, 0xce] | [0xfe, 0xed, 0xfa, 0xcf] => Some("macOS"),
        [b'P', b'K', 3, 4] if ext == "jar" => Some("Java"),
        _ => None,
    }
}
// #endregion
