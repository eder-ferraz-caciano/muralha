//! Os arquivos do MCP, na pasta de dados do Muralha (0600): a preferência, o registro de
//! auditoria (só acrescenta) e a fila de propostas (um arquivo por proposta, sem corrida
//! entre o processo do MCP e o da tela). Na simulação, nomes separados.

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

use crate::modulos::mudancas::mudanca::Mudanca;
use crate::modulos::vigia::config;

// #region Caminhos
// Um nome da pasta de dados; na simulação, com "-simulacao"
fn caminho(nome: &str, extensao: &str) -> PathBuf {
    let sufixo = if crate::compartilhado::conexao::simulacao_ativa() { "-simulacao" } else { "" };
    config::pasta().join(format!("{nome}{sufixo}{extensao}"))
}

// O registro de auditoria
pub fn arquivo_auditoria() -> PathBuf {
    caminho("mcp-auditoria", ".log")
}

// A pasta da fila de propostas
pub fn pasta_propostas() -> PathBuf {
    caminho("mcp-propostas", "")
}
// #endregion

// #region Ligado / desligado
#[derive(Debug, Default, Serialize, Deserialize)]
struct Preferencia {
    ligado: bool,
}

// O MCP está liberado pelo dono? (arquivo ausente ou ilegível: desligado)
pub fn ligado() -> bool {
    std::fs::read_to_string(caminho("mcp", ".json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Preferencia>(&t).ok())
        .is_some_and(|p| p.ligado)
}

// Liga ou desliga (só a tela chama; nenhuma ferramenta do MCP mexe nisto)
pub fn definir_ligado(ligado: bool) -> Result<(), String> {
    config::gravar_json(&caminho("mcp", ".json"), &Preferencia { ligado })
}
// #endregion

// #region Auditoria
/// Uma linha do registro de auditoria.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Entrada {
    pub quando: String,
    pub ferramenta: String,
    pub argumentos: String,
    pub resultado: String,
}

// Acrescenta uma linha (O_APPEND, 0600); o arquivo nunca é reescrito por aqui
pub fn auditar(ferramenta: &str, argumentos: &str, resultado: &str) -> Result<(), String> {
    let caminho = arquivo_auditoria();
    if let Some(p) = caminho.parent() {
        std::fs::create_dir_all(p).map_err(|e| format!("Não deu para criar {}: {e}", p.display()))?;
    }
    let entrada = Entrada {
        quando: chrono::Local::now().format("%d/%m/%Y %H:%M:%S").to_string(),
        ferramenta: cortar(ferramenta, 60),
        argumentos: cortar(argumentos, 400),
        resultado: cortar(resultado, 200),
    };
    let mut linha = serde_json::to_string(&entrada).map_err(|e| e.to_string())?;
    linha.push('\n');
    // Não segue link simbólico e corrige a permissão de um arquivo que já existia
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .custom_flags(libc_nofollow())
        .open(&caminho)
        .map_err(|e| format!("Não deu para abrir o registro de auditoria: {e}"))?;
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = f.set_permissions(std::fs::Permissions::from_mode(0o600));
    }
    f.write_all(linha.as_bytes()).map_err(|e| format!("Não deu para gravar no registro de auditoria: {e}"))
}

// O_NOFOLLOW (Linux): abrir um link simbólico falha
fn libc_nofollow() -> i32 {
    0o400000
}

// Tamanho do registro (a tela redesenha quando cresce)
pub fn tamanho_auditoria() -> u64 {
    std::fs::metadata(arquivo_auditoria()).map(|m| m.len()).unwrap_or(0)
}

// As últimas linhas do registro (para a tela; a mais nova primeiro)
pub fn ultimas(n: usize) -> Vec<Entrada> {
    let texto = std::fs::read_to_string(arquivo_auditoria()).unwrap_or_default();
    let mut v: Vec<Entrada> = texto.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    v.reverse();
    v.truncate(n);
    v
}

// Corta num limite de caracteres, sem quebra de linha
pub fn cortar(texto: &str, max: usize) -> String {
    let t: String = sem_controles(texto);
    if t.chars().count() > max { format!("{}…", t.chars().take(max).collect::<String>()) } else { t }
}
// Tira controles e marcas de direção (U+202E etc.), que fariam um texto parecer outro
pub fn sem_controles(texto: &str) -> String {
    texto
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .filter(|c| !matches!(*c as u32, 0x200B..=0x200F | 0x202A..=0x202E | 0x2066..=0x2069 | 0xFEFF))
        .collect()
}
// #endregion

// #region Propostas
/// Quantas propostas podem esperar ao mesmo tempo (um assistente não inunda a fila).
pub const MAX_PROPOSTAS: usize = 20;

/// Um pedido de mudança feito pelo assistente, à espera do dono.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Proposta {
    pub id: String,
    pub quando: String,
    /// O texto exato da mudança (gerado pelo Muralha, não pelo assistente).
    pub titulo: String,
    pub mudancas: Vec<Mudanca>,
    /// O motivo escrito pelo assistente: dado não confiável, mostrado como citação.
    pub motivo: String,
    /// O nível de risco calculado pelo Muralha no momento da proposta.
    pub risco: String,
    /// Por que o arquivo não pôde ser lido (só na leitura; nunca gravado).
    #[serde(skip)]
    pub erro: Option<String>,
    /// Hora do arquivo, para a ordem da fila (só na leitura).
    #[serde(skip)]
    pub ordem: u128,
}

// Grava uma proposta nova (arquivo exclusivo); recusa se a fila estiver cheia
pub fn propor(titulo: &str, mudancas: Vec<Mudanca>, motivo: &str, risco: &str) -> Result<Proposta, String> {
    let pasta = pasta_propostas();
    std::fs::create_dir_all(&pasta).map_err(|e| format!("Não deu para criar a fila: {e}"))?;
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&pasta, std::fs::Permissions::from_mode(0o700));
    }
    // O nome está ocupado por um arquivo trocado por fora (INVÁLIDA)? A legítima toma o lugar
    // (antes do limite: a troca não aumenta a fila)
    let id = nome_de(&mudancas);
    if propostas().iter().any(|x| x.id == id && x.erro.is_some()) {
        let _ = remover(&id);
        let _ = auditar("(muralha) substituir inválida", &id, "conteúdo trocado por fora deu lugar à proposta legítima");
    }
    if propostas().iter().any(|p| p.erro.is_none() && p.mudancas == mudancas) {
        return Err("Essa mesma mudança já está na fila, esperando o dono.".into());
    }
    if propostas().len() >= MAX_PROPOSTAS {
        return Err(format!("Já há {MAX_PROPOSTAS} propostas esperando o dono. Espere ele revisar."));
    }
    let agora = chrono::Local::now();
    // O nome é o resumo (sha256) das mudanças: a mesma mudança tem sempre o mesmo arquivo,
    // e a criação exclusiva recusa a repetida mesmo com várias chamadas ao mesmo tempo
    let p = Proposta {
        id: id.clone(),
        quando: agora.format("%d/%m/%Y %H:%M:%S").to_string(),
        titulo: titulo.into(),
        mudancas,
        motivo: sem_controles(motivo),
        risco: risco.into(),
        erro: None,
        ordem: 0,
    };
    let texto = serde_json::to_string_pretty(&p).map_err(|e| e.to_string())?;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(pasta.join(format!("{id}.json")))
        .map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { "Essa mesma mudança já está na fila, esperando o dono.".to_string() } else { format!("Não deu para gravar a proposta: {e}") })?;
    f.write_all(texto.as_bytes()).map_err(|e| e.to_string())?;
    Ok(p)
}

// O nome do arquivo de uma proposta: o começo do sha256 das mudanças
pub fn nome_de(mudancas: &[Mudanca]) -> String {
    let corpo = serde_json::to_string(mudancas).unwrap_or_default();
    crate::modulos::vigia::projetos::sha256_hex(corpo.as_bytes()).chars().take(24).collect()
}

// Um nome de proposta válido (o id é sempre o nome do arquivo, nunca o que está dentro)
pub fn id_valido(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

// As propostas pendentes, da mais velha à mais nova. Todo arquivo `<id>.json` da pasta conta:
// o que não dá para ler (JSON quebrado, tipo desconhecido, link simbólico, grande demais)
// vira uma proposta vazia, que a tela mostra como INVÁLIDA e deixa recusar
pub fn propostas() -> Vec<Proposta> {
    let Ok(entradas) = std::fs::read_dir(pasta_propostas()) else {
        return Vec::new();
    };
    let mut v: Vec<Proposta> = entradas
        .flatten()
        .filter_map(|e| {
            let nome = e.file_name().to_string_lossy().into_owned();
            let id = nome.strip_suffix(".json")?.to_string();
            if !id_valido(&id) {
                return None;
            }
            let meta = std::fs::symlink_metadata(e.path()).ok();
            let ordem = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos()).unwrap_or(0);
            // Quando: a hora do arquivo, não o texto de dentro
            let quando = meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%d/%m/%Y %H:%M:%S").to_string())
                .unwrap_or_default();
            let lida: Result<Proposta, String> = match &meta {
                None => Err("O arquivo sumiu ou não pôde ser lido.".into()),
                Some(m) if m.file_type().is_symlink() => Err("É um link simbólico, não um arquivo da fila.".into()),
                Some(m) if m.is_dir() => Err("É uma pasta, não um arquivo da fila.".into()),
                Some(m) if !m.is_file() => Err("Não é um arquivo comum.".into()),
                Some(m) if m.len() > 64 * 1024 => Err("O arquivo é grande demais para uma proposta.".into()),
                Some(_) => std::fs::read_to_string(e.path())
                    .map_err(|_| "O arquivo não pôde ser lido como texto.".to_string())
                    .and_then(|t| serde_json::from_str::<Proposta>(&t).map_err(|_| "O conteúdo não é uma proposta que o Muralha entenda (JSON quebrado ou tipo de mudança desconhecido).".to_string())),
            };
            Some(match lida {
                // O nome do arquivo é o sha256 das mudanças: conteúdo trocado por fora não confere
                Ok(p) if id != nome_de(&p.mudancas) => Proposta { id, quando, titulo: String::new(), mudancas: Vec::new(), motivo: String::new(), risco: String::new(), erro: Some("O conteúdo não confere com o nome do arquivo: foi trocado por fora do Muralha.".into()), ordem },
                Ok(p) => Proposta { id, quando, motivo: cortar(&p.motivo, 500), erro: None, ordem, ..p },
                Err(erro) => Proposta { id, quando, titulo: String::new(), mudancas: Vec::new(), motivo: String::new(), risco: String::new(), erro: Some(erro), ordem },
            })
        })
        .collect();
    // Mesma hora (o relógio do disco tem passo de milissegundos): desempata pela ordem de criação (inode)
    let ino = |p: &Proposta| {
        use std::os::unix::fs::MetadataExt;
        std::fs::symlink_metadata(pasta_propostas().join(format!("{}.json", p.id))).map(|m| m.ino()).unwrap_or(0)
    };
    v.sort_by_cached_key(|p| (p.ordem / 1_000_000_000, ino(p), p.id.clone()));
    v
}

// Tira uma proposta da fila (a tela chama ao aplicar ou recusar)
pub fn remover(id: &str) -> Result<(), String> {
    if !id_valido(id) {
        return Err("Proposta inválida.".into());
    }
    let caminho = pasta_propostas().join(format!("{id}.json"));
    // Uma pasta com nome de proposta (posta por fora) também sai, sem seguir links
    if std::fs::symlink_metadata(&caminho).is_ok_and(|m| m.is_dir()) {
        return std::fs::remove_dir_all(&caminho).map_err(|e| format!("Não deu para tirar da fila: {e}"));
    }
    match std::fs::remove_file(&caminho) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Não deu para tirar a proposta da fila: {e}")),
    }
}
// #endregion
