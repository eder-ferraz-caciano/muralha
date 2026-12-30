//! O que a tela do Vigia pede, sem tela: examinar, fotografar, aprovar, desativar e reativar.
//! Na simulação, tudo roda sobre o cenário de exemplo (inofensivo) e nada é gravado no PC.

use super::autoexec::{self, Diferenca, Foto, Raizes, Tipo};
use super::config::{self, Config};
use super::desativar::{self, Desativado};
use super::modelo::{Aviso, Nivel, ordenar};
use super::projetos::{self, Dependencia, Opcoes};
use super::varredura::{self, Cache, Repo};
use super::{clamav, demo, integridade, osv};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

// #region Ambiente
/// Onde o Vigia olha: as pastas e as raízes da execução automática.
#[derive(Debug, Clone)]
pub struct Ambiente {
    pub pastas: Vec<PathBuf>,
    pub raizes: Raizes,
}

/// O cenário de exemplo da simulação (criado uma vez por execução).
static EXEMPLO: OnceLock<(PathBuf, Raizes)> = OnceLock::new();
/// O que a simulação guarda em memória (no real, vai para arquivo).
static MEMORIA: Mutex<Option<Memoria>> = Mutex::new(None);

#[derive(Default)]
struct Memoria {
    cache: Cache,
    base: Option<Foto>,
    desativados: Vec<Desativado>,
}

// O cenário de exemplo: repositórios, fotografia inicial e as mudanças "que apareceram depois"
fn exemplo() -> &'static (PathBuf, Raizes) {
    EXEMPLO.get_or_init(|| {
        limpar_exemplos_antigos();
        let base = demo::pasta_simulacao();
        let _ = std::fs::remove_dir_all(&base);
        demo::repositorios(&base.join("projetos"));
        let raizes = demo::sistema(&base.join("sistema"));
        let foto = autoexec::fotografar(&raizes);
        demo::mudancas_depois(&raizes);
        if let Ok(mut m) = MEMORIA.lock() {
            m.get_or_insert_with(Memoria::default).base = Some(foto);
        }
        (base.join("projetos"), raizes)
    })
}

// Apaga o cenário de exemplo deste processo (o --mcp chama ao sair)
pub fn limpar_exemplo_deste_processo() {
    if EXEMPLO.get().is_some() {
        let _ = std::fs::remove_dir_all(demo::pasta_simulacao());
    }
}

// Apaga cenários de exemplo de execuções que já terminaram
fn limpar_exemplos_antigos() {
    let Ok(entradas) = std::fs::read_dir(std::env::temp_dir()) else { return };
    for e in entradas.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if let Some(pid) = n.strip_prefix("muralha-vigia-exemplo-") {
            if pid.parse::<u32>().is_ok_and(|p| p != std::process::id() && !std::path::Path::new(&format!("/proc/{p}")).exists()) {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }
}

// Pasta existente (ou o erro em linguagem simples)
pub fn conferir_pasta(texto: &str) -> Result<PathBuf, String> {
    // Sem barra no fim (evita "//arquivo" nos caminhos mostrados)
    let t = texto.trim();
    let t = if t.len() > 1 { t.trim_end_matches('/') } else { t };
    if t.is_empty() {
        return Err("Escreva a pasta.".into());
    }
    let p = config::expandir(t);
    if p.is_file() {
        return Err(format!("\"{}\" é um arquivo, não uma pasta.", p.display()));
    }
    if !p.is_dir() {
        return Err(format!("A pasta \"{}\" não existe.", p.display()));
    }
    // Sem permissão de leitura, "nada encontrado" seria falsa tranquilidade
    if std::fs::read_dir(&p).is_err() {
        return Err(format!("Não tenho permissão para ler a pasta \"{}\": nada foi examinado.", p.display()));
    }
    Ok(p)
}

// Dentro de uma pasta do sistema (/usr/lib, /etc/ssh...): não é pasta de projetos nem de arquivos seus
pub fn do_sistema(c: &std::path::Path) -> bool {
    let partes: Vec<String> = c.components().skip(1).map(|x| x.as_os_str().to_string_lossy().to_string()).collect();
    let primeiro = partes.first().map(String::as_str).unwrap_or("");
    let var_tmp = primeiro == "var" && partes.get(1).is_some_and(|s| s == "tmp");
    ["usr", "etc", "lib", "lib64", "lib32", "bin", "sbin", "boot", "proc", "sys", "dev", "run", "var"].contains(&primeiro) && !var_tmp
}

// A raiz, pastas do primeiro nível (/home, /usr...) ou uma que contenha a pessoal: examinar levaria
// muitos minutos (e olharia outros usuários). Devolve o motivo da recusa
pub fn grande_demais(p: &std::path::Path) -> Option<String> {
    let canon = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let casa = std::env::var_os("HOME").map(PathBuf::from).map(|c| std::fs::canonicalize(&c).unwrap_or(c));
    let escrito: PathBuf = p.components().collect();
    (canon.components().count() <= 2 || escrito.components().count() <= 2 || do_sistema(&canon) || do_sistema(&escrito) || casa.is_some_and(|c| c.starts_with(&canon))).then(|| {
        format!("\"{}\" não serve aqui: é a raiz, uma pasta do sistema ou contém a pasta pessoal. Escolha a pasta dos seus projetos (por exemplo ~/Documentos/GitHub).", p.display())
    })
}

// Simulação ligada?
fn simulacao() -> bool {
    crate::compartilhado::conexao::simulacao_ativa()
}

// Onde olhar agora
pub fn ambiente(cfg: &Config) -> Ambiente {
    if simulacao() {
        let (projetos, raizes) = exemplo().clone();
        return Ambiente { pastas: vec![projetos], raizes };
    }
    Ambiente { pastas: cfg.pastas.iter().map(|p| config::expandir(p)).collect(), raizes: Raizes::reais() }
}

// Mexe na memória da simulação
fn com_memoria<T>(f: impl FnOnce(&mut Memoria) -> T) -> T {
    let mut g = MEMORIA.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Memoria::default))
}
// #endregion

// #region Projetos
/// Resultado do exame dos projetos.
#[derive(Debug, Clone, Default)]
pub struct Exame {
    pub repos: Vec<Repo>,
    pub internet: Vec<Aviso>,
    pub erro_internet: Option<String>,
    pub reanalisados: usize,
}

// Examina as pastas vigiadas (incremental; `tudo` refaz do zero)
pub fn examinar(cfg: &Config, tudo: bool) -> Exame {
    let amb = ambiente(cfg);
    let mut cache = if simulacao() { com_memoria(|m| m.cache.clone()) } else { varredura::ler_cache() };
    if tudo {
        cache = Cache::default();
    }
    let mut opcoes = Opcoes { registro_cargo: registro_cargo(), checksums_gradle: None };
    let mut erro_internet = None;
    if cfg.consultas_internet && simulacao() {
        opcoes.checksums_gradle = Some(["checksum-oficial-de-exemplo".to_string()].into_iter().collect());
    } else if cfg.consultas_internet {
        match checksums_gradle(&amb.pastas) {
            Ok(s) => opcoes.checksums_gradle = Some(s),
            Err(e) => erro_internet = Some(e),
        }
    }
    let r = varredura::varrer(&amb.pastas, &mut cache, &opcoes);
    if simulacao() {
        com_memoria(|m| m.cache = cache);
    } else {
        let _ = varredura::gravar_cache(&cache);
    }
    let mut internet = Vec::new();
    let mut repos = r.repos;
    if cfg.consultas_internet {
        let deps: Vec<Dependencia> = repos.iter().flat_map(|x| x.dependencias.clone()).collect();
        match consultar_osv(&deps) {
            Ok(a) => internet = a,
            Err(e) => erro_internet = Some(e),
        }
        // Cada achado do OSV também vai para o repositório que usa o pacote (com o arquivo)
        for repo in &mut repos {
            let nome = repo.caminho.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            for a in &internet {
                if repo.dependencias.iter().any(|d| a.arquivo == format!("{} {}@{}", d.ecossistema, d.nome, d.versao)) {
                    let mut c = a.clone();
                    c.arquivo = format!("{} ({})", lock_de(&repo.caminho, &a.arquivo), a.arquivo);
                    repo.avisos.push(c);
                }
            }
            ordenar(&mut repo.avisos);
            for a in internet.iter_mut().filter(|a| repo.dependencias.iter().any(|d| a.arquivo.starts_with(&format!("{} {}@{}", d.ecossistema, d.nome, d.versao)))) {
                a.porque = format!("{} Usado em: {nome}.", a.porque.trim_end_matches(&format!(" Usado em: {nome}.")));
            }
        }
    }
    Exame { repos, internet, erro_internet, reanalisados: r.reanalisados }
}

// O arquivo de onde a versão saiu (lockfile ou requirements)
fn lock_de(raiz: &std::path::Path, alvo: &str) -> String {
    let opcoes: &[&str] = if alvo.starts_with("npm ") { &["package-lock.json", "npm-shrinkwrap.json"] } else if alvo.starts_with("crates.io ") { &["Cargo.lock"] } else { &["requirements.txt"] };
    opcoes.iter().find(|o| raiz.join(o).is_file()).map(|o| o.to_string()).unwrap_or_else(|| "dependências".into())
}

// Inspeciona uma pasta antes de instalar (não precisa ser repositório git)
pub fn inspecionar(cfg: &Config, pasta: &str) -> Result<(Vec<Aviso>, Option<String>), String> {
    if pasta.trim().is_empty() {
        return Err("Escreva a pasta do projeto que você acabou de baixar.".into());
    }
    let p = conferir_pasta(pasta)?;
    if let Some(e) = grande_demais(&p) {
        return Err(e);
    }
    let mut opcoes = Opcoes { registro_cargo: None, checksums_gradle: None };
    let mut erro = None;
    if cfg.consultas_internet && simulacao() {
        opcoes.checksums_gradle = Some(["checksum-oficial-de-exemplo".to_string()].into_iter().collect());
    } else if cfg.consultas_internet {
        match checksums_gradle(std::slice::from_ref(&p)) {
            Ok(s) => opcoes.checksums_gradle = Some(s),
            Err(e) => erro = Some(e),
        }
    }
    let r = projetos::analisar(&p, &opcoes);
    let mut avisos = r.avisos;
    if cfg.consultas_internet {
        match consultar_osv(&r.dependencias) {
            Ok(a) => avisos.extend(a),
            Err(e) => erro = Some(e),
        }
    }
    ordenar(&mut avisos);
    Ok((avisos, erro))
}

// A pasta de crates baixadas pelo cargo (para o build.rs das incomuns)
fn registro_cargo() -> Option<PathBuf> {
    if simulacao() {
        return None;
    }
    let p = std::env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")))?.join("registry/src");
    p.is_dir().then_some(p)
}

// OSV de verdade, ou uma resposta de exemplo na simulação (sem rede)
fn consultar_osv(deps: &[Dependencia]) -> Result<Vec<Aviso>, String> {
    if simulacao() {
        // Respostas de exemplo: maliciosos e falhas conhecidas (sem rede)
        let resposta = serde_json::json!({ "results": deps.iter().map(|d| match (d.nome.as_str(), d.versao.as_str()) {
            ("raect", _) | ("event-stream", "3.3.6") => serde_json::json!({"vulns":[{"id":"MAL-0000-exemplo"}]}),
            ("lodash", v) if v != "4.17.21" => serde_json::json!({"vulns":[{"id":"GHSA-exemplo-lodash"}]}),
            ("minimist", "0.0.8") | ("requests", "2.31.0") => serde_json::json!({"vulns":[{"id":"GHSA-exemplo"}]}),
            _ => serde_json::json!({}),
        }).collect::<Vec<_>>() });
        return Ok(osv::interpretar(deps, &resposta));
    }
    if deps.is_empty() {
        return Ok(Vec::new());
    }
    osv::consultar(deps)
}

// Os SHA-256 oficiais das versões do Gradle usadas nos repositórios
fn checksums_gradle(pastas: &[PathBuf]) -> Result<HashSet<String>, String> {
    let mut versoes = HashSet::new();
    for raiz in varredura::descobrir(pastas).into_iter().chain(pastas.iter().cloned()) {
        if let Some(t) = projetos::ler(&raiz.join("gradle/wrapper/gradle-wrapper.properties")) {
            if let Some(v) = versao_gradle(&t) {
                versoes.insert(v);
            }
        }
    }
    let mut somas = HashSet::new();
    for v in versoes {
        somas.insert(osv::checksum_gradle(&v).map_err(|e| format!("Não deu para conferir o Gradle {v}: {e}"))?);
    }
    Ok(somas)
}

// "gradle-8.5-bin.zip" → "8.5"
pub fn versao_gradle(propriedades: &str) -> Option<String> {
    let url = propriedades.lines().find(|l| l.trim_start().starts_with("distributionUrl"))?;
    let nome = url.rsplit('/').next()?;
    let v = nome.strip_prefix("gradle-")?.trim_end_matches(".zip").trim_end_matches("-bin").trim_end_matches("-all");
    (!v.is_empty()).then(|| v.to_string())
}
// #endregion

// #region Execução automática
/// O estado da execução automática.
#[derive(Debug, Clone, Default)]
pub struct Automatica {
    pub diferencas: Vec<Diferenca>,
    pub total: usize,
    pub primeira: bool,
    pub desativados: Vec<Desativado>,
}

// Fotografa e compara com a aprovada (a primeira fotografia vira a aprovada)
pub fn automatica(cfg: &Config) -> Automatica {
    let amb = ambiente(cfg);
    let atual = autoexec::fotografar(&amb.raizes);
    let (base, desativados) = if simulacao() { com_memoria(|m| (m.base.clone(), m.desativados.clone())) } else { (autoexec::ler_base(), desativar::ler_lista()) };
    let mut primeira = false;
    let base = match base {
        Some(b) => b,
        None => {
            primeira = true;
            guardar_base(&atual);
            atual.clone()
        }
    };
    let chaves: HashSet<&String> = desativados.iter().map(|d| &d.chave).collect();
    let diferencas = autoexec::diferencas(&base, &atual).into_iter().filter(|d| !chaves.contains(&d.chave)).collect();
    Automatica { diferencas, total: atual.len(), primeira, desativados }
}

// Só lê: compara com a fotografia aprovada, sem criar uma (None se ainda não houver aprovada).
// É o que o MCP usa: um assistente nunca aprova o estado atual sem o dono ver.
pub fn automatica_leitura(cfg: &Config) -> Option<Automatica> {
    let amb = ambiente(cfg);
    let base = if simulacao() { com_memoria(|m| m.base.clone()) } else { autoexec::ler_base() }?;
    let desativados = if simulacao() { com_memoria(|m| m.desativados.clone()) } else { desativar::ler_lista() };
    let atual = autoexec::fotografar(&amb.raizes);
    let chaves: HashSet<&String> = desativados.iter().map(|d| &d.chave).collect();
    let diferencas = autoexec::diferencas(&base, &atual).into_iter().filter(|d| !chaves.contains(&d.chave)).collect();
    Some(Automatica { diferencas, total: atual.len(), primeira: false, desativados })
}

// Grava a fotografia aprovada (memória na simulação)
fn guardar_base(f: &Foto) {
    if simulacao() {
        com_memoria(|m| m.base = Some(f.clone()));
    } else {
        let _ = autoexec::gravar_base(f);
    }
}

// Aprova uma diferença
pub fn aprovar(d: &Diferenca) -> Result<(), String> {
    let mut base = if simulacao() { com_memoria(|m| m.base.clone()) } else { autoexec::ler_base() }.unwrap_or_default();
    autoexec::aprovar(&mut base, d);
    if simulacao() {
        com_memoria(|m| m.base = Some(base));
        Ok(())
    } else {
        autoexec::gravar_base(&base)
    }
}

// Desativa um item (falso na simulação) e guarda como desfazer
pub fn desativar(d: &Diferenca) -> Result<(), String> {
    if crate::compartilhado::conexao::e_somente_leitura() {
        return Err("Este processo é só de leitura (servidor MCP).".into());
    }
    if d.tipo == Tipo::Removido {
        return Err("Esse item já saiu do PC; aprove para atualizar a fotografia.".into());
    }
    let ja = if simulacao() { com_memoria(|m| m.desativados.iter().any(|x| x.chave == d.chave)) } else { desativar::ler_lista().iter().any(|x| x.chave == d.chave) };
    if ja {
        return Err("Esse item já está desativado (veja a lista de desativados).".into());
    }
    if let Some(cmd) = comando_admin(&d.item) {
        return Err(format!("Precisa de administrador, e o Muralha não usa sudo. Se tiver certeza, rode no terminal:\n{cmd}"));
    }
    let linhas: Vec<String> = match d.item.categoria {
        autoexec::Categoria::ChaveSsh => vec![chave_inteira(&d.item)],
        _ if d.tipo == Tipo::Alterado => d.novas.clone(),
        _ => Vec::new(),
    };
    let desfazer = desativar::em_uso().desativar(&d.item, &linhas)?;
    let novo = Desativado { chave: d.chave.clone(), item: d.item.clone(), desfazer, quando: chrono::Local::now().format("%d/%m %H:%M").to_string() };
    if simulacao() {
        com_memoria(|m| m.desativados.push(novo));
        Ok(())
    } else {
        let mut l = desativar::ler_lista();
        l.push(novo);
        desativar::gravar_lista(&l)
    }
}

// Itens em arquivo de root: o comando para o usuário rodar (None = o Muralha desativa)
pub fn comando_admin(item: &autoexec::Item) -> Option<String> {
    use autoexec::Categoria::*;
    let home = if simulacao() { exemplo().1.home.to_string_lossy().into_owned() } else { std::env::var("HOME").unwrap_or_default() };
    let do_usuario = !home.is_empty() && item.caminho.starts_with(&home);
    match item.categoria {
        Cron | Preload | Repositorio if !do_usuario => Some(desativar::comando_admin(item)),
        Autostart if !do_usuario => Some(desativar::comando_admin(item)),
        _ => None,
    }
}

// A linha inteira da chave em authorized_keys (o conteúdo guardado é cortado para a tela)
fn chave_inteira(item: &autoexec::Item) -> String {
    let arquivo = item.caminho.split('#').next().unwrap_or("");
    let impressao = item.caminho.rsplit('#').next().unwrap_or("");
    std::fs::read_to_string(arquivo)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .find(|l| projetos::sha256_hex(l.as_bytes()).starts_with(impressao))
        .unwrap_or_default()
        .to_string()
}

// Reativa (desfaz) um item desativado
pub fn reativar(indice: usize) -> Result<(), String> {
    let mut l = if simulacao() { com_memoria(|m| m.desativados.clone()) } else { desativar::ler_lista() };
    let Some(d) = l.get(indice).cloned() else { return Err("Escolha um item da lista de desativados.".into()) };
    desativar::em_uso().reativar(&d.desfazer)?;
    l.remove(indice);
    if simulacao() {
        com_memoria(|m| m.desativados = l);
        Ok(())
    } else {
        desativar::gravar_lista(&l)
    }
}
// #endregion

// #region Integridade e ClamAV
/// Saída de exemplo do rpm -Va para a simulação.
const RPM_EXEMPLO: &str = "S.5....T.  c /etc/ssh/sshd_config\n..5......    /usr/bin/sudo\n.M.......    /usr/bin/passwd\nmissing     /usr/sbin/ferramenta-antiga\n";

// rpm -Va filtrado (exemplo na simulação)
pub fn integridade() -> Result<Vec<Aviso>, String> {
    if simulacao() {
        std::thread::sleep(std::time::Duration::from_millis(600));
        return Ok(integridade::interpretar(RPM_EXEMPLO));
    }
    integridade::verificar()
}

/// O ClamAV está aí?
pub fn clamav_instalado() -> bool {
    simulacao() || clamav::instalado().is_some()
}

// Varre uma pasta com o ClamAV (exemplo na simulação)
pub fn clamav(pasta: &str) -> Result<Vec<Aviso>, String> {
    if pasta.trim().is_empty() {
        return Err("Escreva a pasta a examinar.".into());
    }
    // Sem "//" no meio do caminho mostrado
    let p: PathBuf = conferir_pasta(pasta)?.components().collect();
    // O antivírus aceita /tmp, /media, /mnt ou ~/Downloads; não a raiz, a pessoal inteira, pastas do
    // sistema de primeiro nível (/usr, /etc) nem as virtuais (/proc, /sys, /dev, /run)
    let canon = std::fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
    // Vale para o caminho resolvido e para o escrito (/lib é link para /usr/lib)
    let recusa = |c: &std::path::Path| {
        let primeiro = c.components().nth(1).map(|x| x.as_os_str().to_string_lossy().to_string()).unwrap_or_default();
        ["proc", "sys", "dev", "run"].contains(&primeiro.as_str())
            || (c.components().count() <= 2 && !["tmp", "media", "mnt", "srv"].contains(&primeiro.as_str()))
    };
    if recusa(&canon) || recusa(&p) || do_sistema(&canon) || do_sistema(&p) {
        return Err(format!("\"{}\" não serve para o antivírus: escolha uma pasta com arquivos seus, como ~/Downloads.", p.display()));
    }
    let casa = std::env::var_os("HOME").map(PathBuf::from).map(|c| std::fs::canonicalize(&c).unwrap_or(c));
    if canon == std::path::Path::new("/") || casa.is_some_and(|c| c.starts_with(&canon)) {
        return Err(format!("\"{}\" é grande demais para o antivírus: escolha uma pasta, como ~/Downloads.", p.display()));
    }
    if simulacao() {
        std::thread::sleep(std::time::Duration::from_millis(600));
        return Ok(clamav::interpretar(&format!("{}: Win.Trojan.Exemplo-0 FOUND\n", p.join("fatura.pdf.exe").display())));
    }
    let Some(bin) = clamav::instalado() else {
        return Err(format!("O ClamAV não está instalado. Para instalar, rode no terminal:\n{}", clamav::COMO_INSTALAR));
    };
    clamav::varrer(&bin, &p)
}
// #endregion

// #region Resumo
// O nível mais grave de uma lista
pub fn pior(avisos: &[Aviso]) -> Option<Nivel> {
    avisos.iter().map(|a| a.nivel).min()
}
// #endregion
