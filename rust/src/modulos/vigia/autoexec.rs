//! Execução automática: tira uma fotografia de tudo que faz um programa rodar sozinho e mostra o
//! que mudou desde a fotografia aprovada. Só lê.

use super::heuristicas::comando_perigoso;
use super::modelo::{Aviso, Nivel, cortar};
use super::projetos::sha256_hex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// #region Tipos
/// Onde procurar (a pasta pessoal e a raiz do sistema; os testes trocam as duas).
#[derive(Debug, Clone)]
pub struct Raizes {
    pub home: PathBuf,
    pub sistema: PathBuf,
}

impl Raizes {
    // As do PC de verdade
    pub fn reais() -> Raizes {
        Raizes { home: std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/root")), sistema: PathBuf::from("/") }
    }
}

/// Que tipo de coisa roda sozinha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Hash)]
pub enum Categoria {
    SystemdUsuario,
    SystemdSistema,
    Autostart,
    Cron,
    Shell,
    ChaveSsh,
    Preload,
    ProgramaLocal,
    ExtensaoVscode,
    Repositorio,
}

impl Categoria {
    // Nome para a tela
    pub fn nome(self) -> &'static str {
        match self {
            Categoria::SystemdUsuario => "Serviço do seu usuário (systemd)",
            Categoria::SystemdSistema => "Serviço do sistema (systemd)",
            Categoria::Autostart => "Abre ao entrar na sessão",
            Categoria::Cron => "Tarefa agendada (cron)",
            Categoria::Shell => "Roda ao abrir o terminal",
            Categoria::ChaveSsh => "Chave que entra por SSH",
            Categoria::Preload => "Biblioteca carregada em todo programa",
            Categoria::ProgramaLocal => "Programa na sua pasta pessoal",
            Categoria::ExtensaoVscode => "Extensão do VS Code",
            Categoria::Repositorio => "Fonte de programas e pacotes",
        }
    }

    // Gravidade de algo novo ou alterado nessa categoria
    pub fn nivel(self) -> Nivel {
        match self {
            Categoria::Preload => Nivel::Critico,
            Categoria::ChaveSsh => Nivel::Alto,
            Categoria::SystemdUsuario | Categoria::SystemdSistema | Categoria::Autostart | Categoria::Cron | Categoria::Shell | Categoria::Repositorio => Nivel::Medio,
            Categoria::ProgramaLocal | Categoria::ExtensaoVscode => Nivel::Baixo,
        }
    }

    // Por que isso importa
    pub fn porque(self) -> &'static str {
        match self {
            Categoria::SystemdUsuario => "Um serviço de usuário roda sozinho a cada login, sem pedir senha. É o lugar preferido de programas maliciosos para continuar rodando.",
            Categoria::SystemdSistema => "Um serviço do sistema roda como administrador, desde o boot.",
            Categoria::Autostart => "Arquivos aqui abrem um programa toda vez que você entra na sessão.",
            Categoria::Cron => "O cron roda o comando sozinho no horário marcado.",
            Categoria::Shell => "Esse arquivo roda toda vez que você abre um terminal. Uma linha a mais aqui pode trocar comandos (sudo, git) por versões falsas.",
            Categoria::ChaveSsh => "Quem tem a chave privada correspondente entra neste PC por SSH sem senha.",
            Categoria::Preload => "/etc/ld.so.preload injeta uma biblioteca em TODOS os programas. Quase nunca é usado de propósito; é técnica clássica de rootkit.",
            Categoria::ProgramaLocal => "Programas em ~/.local/bin e ~/bin vêm antes dos do sistema no PATH: um \"sudo\" ou \"git\" aqui substitui o verdadeiro.",
            Categoria::ExtensaoVscode => "Extensões do VS Code rodam com o seu usuário e acesso total aos arquivos.",
            Categoria::Repositorio => "Uma fonte nova de instalação (dnf, flatpak, ~/.npmrc, ~/.cargo/config, pip, Gradle) pode entregar versões alteradas de programas e pacotes a todos os seus projetos.",
        }
    }

    // Desativar precisa de administrador?
    pub fn precisa_admin(self) -> bool {
        matches!(self, Categoria::SystemdSistema | Categoria::Cron | Categoria::Preload | Categoria::Repositorio)
    }
}

/// Um item que roda sozinho.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Item {
    pub categoria: Categoria,
    /// Arquivo (ou arquivo + linha) que faz rodar.
    pub caminho: String,
    /// Nome curto para a lista.
    pub nome: String,
    /// Hash do conteúdo (ou tamanho e data, para arquivos grandes).
    pub resumo: String,
    /// Conteúdo de texto pequeno (para mostrar as linhas novas).
    pub conteudo: Option<String>,
}

/// A fotografia: chave → item.
pub type Foto = BTreeMap<String, Item>;

/// Tipo de diferença.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Novo,
    Alterado,
    Removido,
}

/// Uma diferença em relação à fotografia aprovada.
#[derive(Debug, Clone)]
pub struct Diferenca {
    pub chave: String,
    pub tipo: Tipo,
    pub item: Item,
    pub aviso: Aviso,
    /// Linhas novas inteiras (o desativar comenta exatamente estas).
    pub novas: Vec<String>,
}
// #endregion

// #region Fotografia
// Fotografa tudo que roda sozinho
pub fn fotografar(r: &Raizes) -> Foto {
    let mut f = Foto::new();
    let h = |s: &str| r.home.join(s);
    let s = |p: &str| r.sistema.join(p.trim_start_matches('/'));
    units(&mut f, Categoria::SystemdUsuario, &h(".config/systemd/user"));
    units(&mut f, Categoria::SystemdSistema, &s("/etc/systemd/system"));
    pasta(&mut f, Categoria::Autostart, &h(".config/autostart"), |n| n.ends_with(".desktop"));
    pasta(&mut f, Categoria::Autostart, &s("/etc/xdg/autostart"), |n| n.ends_with(".desktop"));
    arquivo(&mut f, Categoria::Cron, &s("/etc/crontab"));
    for c in ["/etc/cron.d", "/etc/cron.hourly", "/etc/cron.daily", "/etc/cron.weekly", "/etc/cron.monthly", "/var/spool/cron"] {
        pasta(&mut f, Categoria::Cron, &s(c), |_| true);
    }
    for rc in [".bashrc", ".bash_profile", ".bash_login", ".profile", ".zshrc", ".zprofile", ".zshenv", ".config/fish/config.fish"] {
        arquivo(&mut f, Categoria::Shell, &h(rc));
    }
    pasta(&mut f, Categoria::Shell, &h(".bashrc.d"), |_| true);
    pasta(&mut f, Categoria::Shell, &s("/etc/profile.d"), |_| true);
    chaves_ssh(&mut f, &h(".ssh/authorized_keys"));
    arquivo(&mut f, Categoria::Preload, &s("/etc/ld.so.preload"));
    pasta(&mut f, Categoria::ProgramaLocal, &h(".local/bin"), |_| true);
    pasta(&mut f, Categoria::ProgramaLocal, &h("bin"), |_| true);
    for e in [".vscode/extensions", ".vscode-oss/extensions", ".var/app/com.visualstudio.code/data/vscode/extensions", ".var/app/com.vscodium.codium/data/codium/extensions"] {
        extensoes(&mut f, &h(e));
    }
    for cfg in [".npmrc", ".yarnrc", ".yarnrc.yml", ".cargo/config.toml", ".cargo/config", ".config/pip/pip.conf", ".pip/pip.conf", ".gradle/init.gradle", ".gradle/gradle.properties"] {
        arquivo(&mut f, Categoria::Repositorio, &h(cfg));
    }
    pasta(&mut f, Categoria::Repositorio, &h(".gradle/init.d"), |_| true);
    pasta(&mut f, Categoria::Repositorio, &s("/etc/yum.repos.d"), |n| n.ends_with(".repo"));
    remotos_flatpak(&mut f, &s("/var/lib/flatpak/repo/config"));
    remotos_flatpak(&mut f, &h(".local/share/flatpak/repo/config"));
    f
}

// Guarda um arquivo na fotografia
fn arquivo(f: &mut Foto, cat: Categoria, p: &Path) {
    let Ok(m) = std::fs::symlink_metadata(p) else { return };
    let caminho = p.to_string_lossy().into_owned();
    let nome = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let (resumo, conteudo) = if m.file_type().is_symlink() {
        let alvo = std::fs::read_link(p).map(|a| a.to_string_lossy().into_owned()).unwrap_or_default();
        (format!("link:{alvo}"), Some(format!("→ {alvo}")))
    } else if m.len() <= 256 * 1024 {
        match std::fs::read(p) {
            Ok(b) => {
                let texto = std::str::from_utf8(&b).ok().filter(|_| m.len() <= 64 * 1024).map(str::to_string);
                (sha256_hex(&b), texto)
            }
            Err(_) => ("ilegível".into(), None),
        }
    } else {
        let t = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
        (format!("{}:{t}", m.len()), None)
    };
    f.insert(format!("{cat:?}|{caminho}"), Item { categoria: cat, caminho, nome, resumo, conteudo });
}

// Guarda cada arquivo de uma pasta
fn pasta(f: &mut Foto, cat: Categoria, p: &Path, filtro: impl Fn(&str) -> bool) {
    let Ok(entradas) = std::fs::read_dir(p) else { return };
    for e in entradas.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if filtro(&n) && !n.starts_with('.') && !e.file_type().is_ok_and(|t| t.is_dir()) {
            arquivo(f, cat, &e.path());
        }
    }
}

// Units do systemd: arquivos .service/.timer/.socket/.path e os links de "ligado" (*.wants)
fn units(f: &mut Foto, cat: Categoria, raiz: &Path) {
    let Ok(entradas) = std::fs::read_dir(raiz) else { return };
    for e in entradas.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        let p = e.path();
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            if n.ends_with(".wants") || n.ends_with(".requires") || n.ends_with(".d") {
                pasta(f, cat, &p, |_| true);
            }
        } else if [".service", ".timer", ".socket", ".path"].iter().any(|x| n.ends_with(x)) {
            arquivo(f, cat, &p);
        }
    }
}

// Uma entrada por chave de ~/.ssh/authorized_keys (chave nova aparece sozinha)
fn chaves_ssh(f: &mut Foto, p: &Path) {
    let Some(texto) = std::fs::read_to_string(p).ok() else { return };
    for l in texto.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let impressao = sha256_hex(l.as_bytes());
        let comentario = l.split_whitespace().last().unwrap_or("").to_string();
        let tipo = l.split_whitespace().find(|p| p.starts_with("ssh-") || p.starts_with("ecdsa-") || p.starts_with("sk-")).unwrap_or("chave");
        let caminho = format!("{}#{}", p.display(), &impressao[..12]);
        f.insert(format!("{:?}|{caminho}", Categoria::ChaveSsh), Item {
            categoria: Categoria::ChaveSsh,
            caminho,
            nome: format!("{tipo} {comentario}"),
            resumo: impressao,
            conteudo: Some(cortar(l, 120)),
        });
    }
}

// Extensões do VS Code (uma pasta por extensão, com versão no nome)
fn extensoes(f: &mut Foto, p: &Path) {
    let Ok(entradas) = std::fs::read_dir(p) else { return };
    for e in entradas.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if !e.file_type().is_ok_and(|t| t.is_dir()) || n.starts_with('.') {
            continue;
        }
        let base = n.rsplit_once('-').filter(|(_, v)| v.starts_with(|c: char| c.is_ascii_digit())).map(|(b, _)| b.to_string()).unwrap_or(n.clone());
        let caminho = p.join(&base).to_string_lossy().into_owned();
        f.insert(format!("{:?}|{caminho}", Categoria::ExtensaoVscode), Item {
            categoria: Categoria::ExtensaoVscode,
            caminho,
            nome: base,
            resumo: n.clone(),
            conteudo: Some(n),
        });
    }
}

// Remotos do flatpak ([remote "nome"] url=...)
fn remotos_flatpak(f: &mut Foto, p: &Path) {
    let Some(texto) = std::fs::read_to_string(p).ok() else { return };
    let mut atual: Option<String> = None;
    for l in texto.lines().map(str::trim) {
        if let Some(n) = l.strip_prefix("[remote \"").and_then(|x| x.strip_suffix("\"]")) {
            atual = Some(n.to_string());
        } else if let (Some(n), Some(url)) = (&atual, l.strip_prefix("url=")) {
            let caminho = format!("{}#{n}", p.display());
            f.insert(format!("{:?}|{caminho}", Categoria::Repositorio), Item {
                categoria: Categoria::Repositorio,
                caminho,
                nome: format!("flatpak: {n}"),
                resumo: url.to_string(),
                conteudo: Some(format!("{n} = {url}")),
            });
        }
    }
}
// #endregion

// #region Diferenças
// O que mudou entre a fotografia aprovada e a de agora
pub fn diferencas(base: &Foto, atual: &Foto) -> Vec<Diferenca> {
    let mut saida = Vec::new();
    for (k, item) in atual {
        match base.get(k) {
            None => saida.push(diferenca(k, Tipo::Novo, item, None)),
            Some(antes) if antes.resumo != item.resumo => saida.push(diferenca(k, Tipo::Alterado, item, Some(antes))),
            _ => {}
        }
    }
    for (k, item) in base {
        if !atual.contains_key(k) {
            saida.push(diferenca(k, Tipo::Removido, item, None));
        }
    }
    saida.sort_by(|a, b| a.aviso.nivel.cmp(&b.aviso.nivel).then(a.item.caminho.cmp(&b.item.caminho)));
    saida
}

// Monta a diferença com o aviso (evidência = linhas novas)
fn diferenca(chave: &str, tipo: Tipo, item: &Item, antes: Option<&Item>) -> Diferenca {
    let novas = linhas_novas(antes.and_then(|a| a.conteudo.as_deref()), item.conteudo.as_deref());
    let perigo = comando_perigoso(&novas);
    let cat = item.categoria;
    let (nivel, titulo) = match tipo {
        Tipo::Removido => (Nivel::Info, format!("Saiu: {}", crate::compartilhado::texto::nome(&item.nome))),
        _ if perigo.is_some() => (Nivel::Critico, format!("{}: {}", if tipo == Tipo::Novo { "Novo" } else { "Mudou" }, crate::compartilhado::texto::nome(&item.nome))),
        Tipo::Novo if cat == Categoria::ProgramaLocal && SOMBRA.contains(&item.nome.as_str()) => (Nivel::Alto, format!("Novo: {} (passa na frente do {} do sistema)", crate::compartilhado::texto::nome(&item.nome), item.nome)),
        Tipo::Novo => (cat.nivel(), format!("Novo: {}", crate::compartilhado::texto::nome(&item.nome))),
        Tipo::Alterado => (cat.nivel(), format!("Mudou: {}", crate::compartilhado::texto::nome(&item.nome))),
    };
    let n = novas.to_lowercase().replace(' ', "");
    let sem_assinatura = n.contains("gpgcheck=0") || n.contains("gpg-verify=false");
    let sem_https = n.contains("=http://") || n.contains("sslverify=0");
    let fraco = cat == Categoria::Repositorio && tipo != Tipo::Removido && (sem_assinatura || sem_https);
    let falta = match (sem_assinatura, sem_https) {
        (true, true) => "sem assinatura e sem HTTPS",
        (true, false) => "sem assinatura",
        _ => "sem HTTPS",
    };
    let (nivel, titulo) = if fraco && nivel > Nivel::Alto { (Nivel::Alto, format!("{titulo} ({falta})")) } else { (nivel, titulo) };
    let porque = match perigo {
        Some(m) => format!("O conteúdo novo {m}. {}", cat.porque()),
        None if cat == Categoria::ProgramaLocal && SOMBRA.contains(&item.nome.as_str()) => format!("Um \"{}\" na sua pasta pessoal é usado no lugar do verdadeiro em todo terminal: é um jeito clássico de capturar senhas (sudo) ou alterar o que o git faz. {}", item.nome, cat.porque()),
        None if fraco => format!("Essa fonte desliga a conferência de assinatura (gpgcheck=0) ou baixa sem criptografia (http://): um pacote trocado no caminho seria instalado sem aviso. {}", cat.porque()),
        None if tipo == Tipo::Removido => "Saiu desde a fotografia aprovada. Normal ao desinstalar algo; aprove para atualizar a fotografia.".into(),
        None => cat.porque().to_string(),
    };
    let trecho = if novas.is_empty() { item.conteudo.clone().unwrap_or_default() } else { novas.clone() };
    let lista = novas.lines().map(str::to_string).collect();
    Diferenca { chave: chave.to_string(), tipo, item: item.clone(), aviso: Aviso::novo(nivel, "autoexec", titulo, item.caminho.split('#').next().unwrap_or(&item.caminho), &trecho, porque), novas: lista }
}

/// Comandos que, se aparecerem em ~/.local/bin ou ~/bin, substituem o do sistema.
const SOMBRA: &[&str] = &["sudo", "su", "pkexec", "doas", "git", "ssh", "scp", "ls", "ps", "passwd", "bash", "sh", "zsh", "python", "python3", "node", "npm", "npx", "pip", "pip3", "cargo", "gpg", "curl", "wget", "systemctl", "dnf", "flatpak", "code"];

// As linhas que estão no novo e não estavam no antigo
pub fn linhas_novas(antes: Option<&str>, depois: Option<&str>) -> String {
    let Some(d) = depois else { return String::new() };
    let velhas: std::collections::HashSet<&str> = antes.map(|a| a.lines().map(str::trim).collect()).unwrap_or_default();
    d.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#') && !velhas.contains(l)).collect::<Vec<_>>().join("\n")
}

// Lê a fotografia aprovada
pub fn ler_base() -> Option<Foto> {
    std::fs::read_to_string(super::config::arquivo("vigia-base.json")).ok().and_then(|t| serde_json::from_str(&t).ok())
}

// Grava a fotografia aprovada
pub fn gravar_base(f: &Foto) -> Result<(), String> {
    super::config::gravar_json(&super::config::arquivo("vigia-base.json"), f)
}

// Aprova uma diferença: a fotografia passa a aceitar o estado de agora desse item
pub fn aprovar(base: &mut Foto, d: &Diferenca) {
    match d.tipo {
        Tipo::Removido => {
            base.remove(&d.chave);
        }
        _ => {
            base.insert(d.chave.clone(), d.item.clone());
        }
    }
}
// #endregion
