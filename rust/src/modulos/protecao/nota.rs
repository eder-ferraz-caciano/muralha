//! A nota geral de proteção (0 a 100) e os itens, cada um com a sua ação de 1 clique
//! quando existe uma segura (sempre um `Vec<Mudanca>` que passa pela confirmação).

use crate::modulos::firewall::modelo::{Estado, Porta};
use crate::modulos::mudancas::mudanca::Mudanca;
use crate::modulos::presets::presets::{cobre, portas_do_servico};
use crate::modulos::saude::exposicao::{Nivel, analisar, zonas_da_internet};
use crate::modulos::ssh::modelo::AlvoSsh;

/// Atualizações pendentes da última verificação (-1 = ainda não verificou).
pub static ATUALIZACOES: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(-1);

// #region Tipos
/// Um item do painel.
#[derive(Debug, Clone)]
pub struct Item {
    pub nivel: Nivel,
    pub titulo: String,
    pub texto: String,
    /// O botão de 1 clique: rótulo e o lote (pela confirmação).
    pub acao: Option<(String, Vec<Mudanca>)>,
}
// #endregion

// #region Nota
// Quanto cada nível tira da nota
fn peso(n: Nivel) -> u32 {
    match n {
        Nivel::Critico => 40,
        Nivel::Alto => 20,
        Nivel::Medio => 8,
        Nivel::Baixo => 3,
        _ => 0,
    }
}

// A nota (0 a 100) e os itens, do mais grave ao mais leve
pub fn avaliar(estado: &Estado) -> (u32, Vec<Item>) {
    let mut itens = Vec::new();
    let item = |nivel, titulo: &str, texto: &str, acao| Item { nivel, titulo: titulo.into(), texto: texto.into(), acao };

    // O firewall (os achados da Saúde)
    for a in analisar(estado) {
        if matches!(a.nivel, Nivel::Critico | Nivel::Alto | Nivel::Medio) {
            let acao = acao_do_achado(estado, &a);
            let titulo = if a.zona.is_empty() { a.titulo.clone() } else { format!("Firewall: {} (zona {})", a.titulo, a.zona) };
            itens.push(item(a.nivel, &titulo, &a.texto, acao));
        }
    }
    let p = &estado.protecao;


    // Programas escutando que a internet alcança (substitui o achado do firewall da mesma porta)
    for e in p.escutando.iter().filter(|e| !e.so_local) {
        let fechar = fechar_na_internet(estado, e.porta, &e.protocolo);
        if !fechar.is_empty() && !estado.panico {
            let texto_porta = format!("{}/{}", e.porta, e.protocolo);
            let alvo = Porta::nova(&e.porta.to_string(), &e.protocolo);
            let mesma = |i: &Item| {
                i.titulo.starts_with("Firewall:")
                    && (i.titulo.contains(&texto_porta)
                        || zonas_da_internet(estado)
                            .iter()
                            .flat_map(|z| z.runtime.portas.iter())
                            .any(|p| *p == alvo && i.titulo.contains(&p.texto()))
                        || zonas_da_internet(estado).iter().flat_map(|z| z.runtime.servicos.iter()).any(|s| {
                            i.titulo.contains(&format!(" {s} ")) && portas_do_servico(s).iter().any(|p| cobre(p, &alvo))
                        }))
            };
            // O item do programa herda a gravidade e o título do achado que ele substitui
            let tirados: Vec<Item> = itens.iter().filter(|i| mesma(i)).cloned().collect();
            itens.retain(|i| !mesma(i));
            let mut nivel = tirados.iter().map(|i| i.nivel).min().unwrap_or(Nivel::Alto).min(Nivel::Alto);
            // SSH ligado por senha e alcançado pela internet: crítico (igual à tela SSH)
            if e.porta == 22 && e.protocolo == "tcp" && estado.ssh.ativo && !estado.ssh.tem_chave {
                nivel = Nivel::Critico;
            }
            let extra = tirados
                .first()
                .map(|i| format!(" — {}", i.titulo.trim_start_matches("Firewall: ")))
                .unwrap_or_default();
            itens.push(item(
                nivel,
                &if e.processo == "do sistema" {
                    format!("Porta {}/{} alcançada pela INTERNET{extra}", e.porta, e.protocolo)
                } else {
                    format!("Porta {}/{} ({}) alcançada pela INTERNET{extra}", e.porta, e.protocolo, e.processo)
                },
                "Um programa está esperando conexões e o firewall deixa gente de fora chegar nele.",
                Some((rotulo_do_lote(&fechar, e.porta, &e.protocolo), fechar)),
            ));
        }
    }

    // O achado do SSH na rede de casa só conta com o servidor ligado, e aí vira um item só
    itens.retain(|i: &Item| !(i.titulo.starts_with("Firewall:") && i.titulo.contains("SSH") && i.nivel == Nivel::Medio));
    // SSH ligado
    if estado.ssh.ativo {
        let de = estado.ssh.alvo();
        let (nivel_ssh, titulo_ssh) = (Nivel::Medio, "Servidor SSH ligado");
        itens.push(item(
            nivel_ssh,
            titulo_ssh,
            &format!(
                "Outros aparelhos podem tentar entrar no terminal deste PC.{} Se você não usa, desligue (a seção SSH mostra quem alcança).",
                if estado.ssh.tem_chave { "" } else { " Não há chave configurada: o servidor deve aceitar SENHA (só o administrador confirma)." }
            ),
            Some(("Desligar o SSH".into(), vec![Mudanca::SshDefinir { de, para: AlvoSsh { ativo: false, no_boot: false } }])),
        ));
    }

    // Atualizações pendentes (da última verificação)
    let n = ATUALIZACOES.load(std::sync::atomic::Ordering::Relaxed);
    if n > 0 {
        itens.push(item(
            Nivel::Medio,
            &if n == 1 { "1 atualização pendente".to_string() } else { format!("{n} atualizações pendentes") },
            "Atualizações corrigem falhas de segurança. Instale pelo Software (botão \"Abrir o Software\" no card Atualizações).",
            None,
        ));
    }

    // SELinux, Secure Boot, disco, tela
    match p.selinux {
        Some(false) => itens.push(item(Nivel::Alto, "SELinux não está barrando nada", "O SELinux limita o estrago se um programa for invadido. Ele está em modo permissivo ou desligado. Para religar: `sudo setenforce 1` e, no arquivo /etc/selinux/config, SELINUX=enforcing.", None)),
        None => itens.push(item(Nivel::Baixo, "Não deu para ler o SELinux", "Pode estar desligado de vez.", None)),
        _ => {}
    }
    if p.secure_boot == Some(false) {
        itens.push(item(Nivel::Medio, "Secure Boot desligado", "Com ele ligado, o PC só inicia sistemas assinados: dificulta vírus que se escondem na inicialização. Liga-se na configuração da placa-mãe (BIOS/UEFI).", None));
    }
    if p.disco_cripto == Some(false) {
        itens.push(item(Nivel::Medio, "O disco não está criptografado", "Se o PC (ou o disco) for roubado, os seus arquivos podem ser lidos em outro computador. Criptografar exige reinstalar o Fedora marcando \"Criptografar meus dados\" (faça backup antes).", None));
    }
    match p.bloqueio_tela {
        Some(false) => itens.push(item(Nivel::Medio, "A tela não bloqueia sozinha", "Quem sentar no PC com você longe usa a sua conta. Ligue em Configurações → Privacidade → Bloqueio de tela.", None)),
        _ if p.espera_tela == Some(0) => itens.push(item(Nivel::Baixo, "A tela nunca apaga sozinha", "Sem apagar, ela também não bloqueia. Ajuste em Configurações → Energia → Tela em branco.", None)),
        _ => {}
    }

    // Compartilhamentos ligados
    // O Samba liberado de propósito para a rede de casa (e não para a internet) não é problema
    let samba_de_proposito = estado.zonas.iter().any(|z| {
        crate::modulos::saude::exposicao::alcance(estado, z) == crate::modulos::saude::exposicao::Alcance::RedeDeCasa
            && z.runtime.servicos.iter().any(|s| s == "samba")
    }) && !zonas_da_internet(estado).iter().any(|z| z.runtime.servicos.iter().any(|s| s == "samba"));
    for c in p
        .compartilhamentos
        .iter()
        .filter(|c| c.instalado && c.ativo)
        .filter(|c| !(samba_de_proposito && (c.unit == "smb.service" || c.unit == "nmb.service")))
    {
        let nivel = match c.unit.as_str() {
            "smb.service" | "nfs-server.service" | "cockpit.socket" => Nivel::Medio,
            "avahi-daemon.service" | "nmb.service" => Nivel::Baixo,
            _ => continue,
        };
        let de = AlvoSsh { ativo: true, no_boot: c.no_boot };
        let para = AlvoSsh { ativo: false, no_boot: false };
        itens.push(item(
            nivel,
            &format!("{} ligado", c.nome),
            &format!("O {} {}. Se você não usa, desligue: menos coisas esperando conexão.", c.nome, c.o_que),
            Some((format!("Desligar {}", c.nome), vec![Mudanca::Unidade { unit: c.unit.clone(), nome: c.nome.clone(), de, para }])),
        ));
    }
    if p.kdeconnect {
        itens.push(item(Nivel::Baixo, "KDE Connect rodando", "Ele conversa com o celular pela rede (portas 1714-1764). Se não usa, desligue nas configurações do KDE Connect.", None));
    }

    itens.sort_by_key(|i| i.nivel);
    let perda: u32 = itens.iter().map(|i| peso(i.nivel)).sum();
    // Qualquer CRÍTICO deixa a nota abaixo de qualquer cenário só com ALTO
    let mut nota = 100u32.saturating_sub(perda);
    if itens.iter().any(|i| i.nivel == Nivel::Critico) {
        nota = nota.min(20);
    } else if itens.iter().any(|i| i.nivel == Nivel::Alto) {
        nota = nota.clamp(25, 60);
    }
    (nota, itens)
}

// A ação de 1 clique de um achado do firewall: tirar a origem pública, abrir mão da zona que aceita tudo,
// ou fechar na zona o serviço/porta que o título cita
fn acao_do_achado(estado: &Estado, a: &crate::modulos::saude::exposicao::Achado) -> Option<(String, Vec<Mudanca>)> {
    use crate::modulos::firewall::modelo::Camada;
    if a.titulo.starts_with("SSH ligado") {
        let de = estado.ssh.alvo();
        return Some(("Desligar o SSH".into(), vec![Mudanca::SshDefinir { de, para: AlvoSsh { ativo: false, no_boot: false } }]));
    }
    if a.titulo.starts_with("Modo pânico") {
        return Some(("Desligar o modo pânico".into(), vec![Mudanca::Panico { ligar: false }]));
    }
    let z = estado.zona(&a.zona)?;
    if let Some(l) = crate::modulos::presets::presets::tirar_origens_publicas(estado, z, Camada::Ambas) {
        return Some((rotulo_do_lote(&l, 0, ""), l));
    }
    if a.titulo.contains("aceita TUDO") {
        let l = crate::modulos::presets::presets::montar("fechar-internet", estado, "").ok()?;
        return (!l.is_empty()).then(|| ("Fechar tudo que vem da internet".to_string(), l));
    }
    if !zonas_da_internet(estado).iter().any(|zi| zi.nome == z.nome) {
        return None;
    }
    let mut l = Vec::new();
    for p in z.runtime.portas.iter().filter(|p| a.titulo.contains(&p.texto())) {
        l.push(Mudanca::FecharPorta { zona: z.nome.clone(), porta: p.clone(), camada: Camada::Ambas });
    }
    for s in z.runtime.servicos.iter().filter(|s| a.titulo.contains(&format!(" {s} "))) {
        l.push(Mudanca::FecharServico { zona: z.nome.clone(), servico: s.clone(), camada: Camada::Ambas });
    }
    (!l.is_empty()).then(|| (rotulo_do_lote(&l, 0, ""), l))
}

// O rótulo do botão diz exatamente o que o lote faz
fn rotulo_do_lote(lote: &[Mudanca], porta: u16, protocolo: &str) -> String {
    let origens: Vec<String> = lote
        .iter()
        .filter_map(|m| match m {
            Mudanca::MoverSource { source, de, .. } => Some(format!("{source} da zona {de}")),
            _ => None,
        })
        .collect();
    if !origens.is_empty() {
        return format!("Tirar a origem da internet {}", origens.join(", "));
    }
    if porta == 0 {
        let nomes: Vec<String> = lote
            .iter()
            .filter_map(|m| match m {
                Mudanca::FecharPorta { zona, porta, .. } => Some(format!("{} (zona {zona})", porta.texto())),
                Mudanca::FecharServico { zona, servico, .. } => Some(format!("{servico} (zona {zona})")),
                _ => None,
            })
            .collect();
        return format!("Fechar na internet: {}", nomes.join(", "));
    }
    let exata = format!("{porta}/{protocolo}");
    if let Some(Mudanca::FecharPorta { porta: p, .. }) = lote.iter().find(|m| matches!(m, Mudanca::FecharPorta { porta: p, .. } if p.texto() != exata)) {
        return format!("Fechar a faixa {} inteira na internet", p.texto());
    }
    format!("Fechar {exata} na internet")
}

// A internet chega nessa porta? (porta/serviço liberado ou zona da internet que aceita tudo; pânico corta tudo)
pub fn internet_alcanca(estado: &Estado, porta: u16, protocolo: &str) -> bool {
    !estado.panico
        && (!fechar_na_internet(estado, porta, protocolo).is_empty()
            || zonas_da_internet(estado).iter().any(|z| z.runtime.target == "ACCEPT"))
}

// Fecha a porta nas zonas da internet que a liberam (porta solta ou serviço); vazio se nenhuma libera
pub fn fechar_na_internet(estado: &Estado, porta: u16, protocolo: &str) -> Vec<Mudanca> {
    let alvo = Porta::nova(&porta.to_string(), protocolo);
    let mut lote = Vec::new();
    for z in zonas_da_internet(estado) {
        let libera = z.runtime.portas.iter().any(|p| cobre(p, &alvo))
            || z.runtime.servicos.iter().any(|s| portas_do_servico(s).iter().any(|p| cobre(p, &alvo)));
        // Zona que só chega à internet por origem pública: tira a origem
        if libera && let Some(t) = crate::modulos::presets::presets::tirar_origens_publicas(estado, z, crate::modulos::firewall::modelo::Camada::Ambas) {
            lote.extend(t);
            continue;
        }
        for p in z.runtime.portas.iter().filter(|p| cobre(p, &alvo)) {
            lote.push(Mudanca::FecharPorta { zona: z.nome.clone(), porta: p.clone(), camada: crate::modulos::firewall::modelo::Camada::Ambas });
        }
        for s in z.runtime.servicos.iter().filter(|s| portas_do_servico(s).iter().any(|p| cobre(p, &alvo))) {
            lote.push(Mudanca::FecharServico { zona: z.nome.clone(), servico: s.clone(), camada: crate::modulos::firewall::modelo::Camada::Ambas });
        }
    }
    lote
}
// #endregion

// #region Comparação
// O assunto de um ponto: as portas citadas e o SSH (o mesmo assunto com outro título não é novo)
fn assunto(titulo: &str) -> Vec<String> {
    let mut v: Vec<String> = titulo
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')' || c == ',' || c == ';' || c == ':')
        .filter(|w| w.ends_with("/tcp") || w.ends_with("/udp"))
        .map(|w| w.to_string())
        .collect();
    if titulo.to_lowercase().contains("ssh") {
        v.push("ssh".into());
    }
    v
}

// O ponto é novo em relação à lista de antes (nem o mesmo título nem o mesmo assunto, no mesmo nível ou pior)?
pub fn e_novo(antes: &[Item], i: &Item) -> bool {
    let meu = assunto(&i.titulo);
    !antes.iter().any(|a| {
        a.nivel <= i.nivel && (a.titulo == i.titulo || (!meu.is_empty() && meu.iter().all(|t| assunto(&a.titulo).contains(t))))
    })
}
// #endregion
