//! Painel de saúde: de onde cada zona recebe tráfego e o que fica exposto, em linguagem leiga.

use crate::modulos::firewall::modelo::{ConfigZona, Estado, Zona};
use crate::modulos::mudancas::validacao::{source_privada, tamanho_faixa};

// #region Tipos
/// Gravidade de um achado ou de uma mudança.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Nivel {
    Critico,
    Alto,
    Medio,
    Baixo,
    Info,
}

impl Nivel {
    // Nome em maiúsculas, como o QA e a tela usam
    pub fn nome(self) -> &'static str {
        match self {
            Nivel::Critico => "CRÍTICO",
            Nivel::Alto => "ALTO",
            Nivel::Medio => "MÉDIO",
            Nivel::Baixo => "BAIXO",
            Nivel::Info => "INFO",
        }
    }
}

/// De onde a zona recebe tráfego.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alcance {
    Internet,
    RedeDeCasa,
    Conteineres,
    Inativa,
}

impl Alcance {
    // Frase curta para a tela
    pub fn nome(self) -> &'static str {
        match self {
            Alcance::Internet => "Internet",
            Alcance::RedeDeCasa => "Só a rede de casa",
            Alcance::Conteineres => "Contêineres (Docker)",
            Alcance::Inativa => "Sem uso",
        }
    }
}

/// Uma coisa que o painel aponta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Achado {
    pub nivel: Nivel,
    pub zona: String,
    pub titulo: String,
    pub texto: String,
}
// #endregion

// #region Alcance
// Interface de contêiner ou máquina virtual (não fala com a internet direto)
pub fn interface_virtual(interface: &str) -> bool {
    ["docker", "br-", "veth", "virbr", "podman", "cni", "lo"]
        .iter()
        .any(|p| interface.starts_with(p))
}

// Quem chega nesta zona: internet, só a rede de casa, contêineres ou ninguém
pub fn alcance(estado: &Estado, zona: &Zona) -> Alcance {
    let cfg = &zona.runtime;
    let real = cfg.interfaces.iter().any(|i| !interface_virtual(i));
    let fonte_publica = cfg.sources.iter().any(|s| !source_privada(s));
    // A zona padrão recebe toda interface sem zona (um wifi novo cai nela): conta como internet
    if real || fonte_publica || zona.nome == estado.zona_padrao {
        return Alcance::Internet;
    }
    if !cfg.interfaces.is_empty() {
        return Alcance::Conteineres;
    }
    if !cfg.sources.is_empty() {
        return Alcance::RedeDeCasa;
    }
    Alcance::Inativa
}

// A primeira zona que só a rede de casa alcança (alvo dos presets)
pub fn zona_de_casa(estado: &Estado) -> Option<&Zona> {
    estado
        .zonas
        .iter()
        .find(|z| alcance(estado, z) == Alcance::RedeDeCasa)
}

// As zonas que a internet alcança
pub fn zonas_da_internet(estado: &Estado) -> Vec<&Zona> {
    estado
        .zonas
        .iter()
        .filter(|z| alcance(estado, z) == Alcance::Internet)
        .collect()
}
// #endregion

// #region Serviços
// O que o serviço faz, em uma frase; e se ele é inofensivo para entrada
pub fn explicar_servico(servico: &str) -> (&'static str, bool) {
    match servico {
        "dhcpv6-client" => ("recebe o endereço IPv6 do roteador", true),
        "mdns" => (
            "descoberta de aparelhos no mesmo wifi (impressora, Chromecast); não sai para a internet",
            true,
        ),
        "samba-client" => ("ver pastas compartilhadas de outros PCs", true),
        "ssh" => (
            "acesso remoto ao terminal deste PC (pede senha ou chave)",
            false,
        ),
        "samba" => ("compartilhar pastas deste PC", false),
        "http" | "https" => ("servidor web neste PC", false),
        "cockpit" => ("painel de administração web do sistema", false),
        "vnc-server" | "rdp" => ("acesso remoto à tela deste PC", false),
        "kdeconnect" => ("integração com o celular", false),
        _ => ("programa deste PC que recebe conexões (servidor)", false),
    }
}
// #endregion

// #region Análise
// Todos os achados do estado, do mais grave ao mais leve
pub fn analisar(estado: &Estado) -> Vec<Achado> {
    let mut achados = analisar_agora(estado);
    // O que passa a valer ao recarregar/reiniciar (o permanente): o pior ponto novo entra já
    if !estado.panico && estado.zonas.iter().any(|z| !diferencas(z).is_empty()) {
        let mut futuro = estado.clone();
        for z in &mut futuro.zonas {
            z.runtime = z.permanente.clone();
        }
        let novos: Vec<Achado> = analisar_agora(&futuro)
            .into_iter()
            .filter(|f| f.nivel <= Nivel::Alto && !achados.iter().any(|a| a.titulo == f.titulo && a.zona == f.zona))
            .collect();
        if let Some(pior) = novos.iter().map(|a| a.nivel).min() {
            let lista: Vec<String> = novos.iter().map(|a| a.titulo.clone()).collect();
            achados.push(achado(
                pior,
                &novos[0].zona,
                &format!("Ao recarregar ou reiniciar, passa a valer: {}", lista.join("; ")),
                "Isso está salvo no permanente e entra em vigor no próximo recarregar ou reinício do PC. Tire do permanente antes (Ações, camada \"Permanente\").",
            ));
            achados.sort_by_key(|a| a.nivel);
        }
    }
    achados
}

// Os pontos do estado como ele vale agora
fn analisar_agora(estado: &Estado) -> Vec<Achado> {
    let mut achados = Vec::new();
    // Com o pânico ligado nada entra: as zonas voltam a valer só quando ele sair
    let zonas: &[Zona] = if estado.panico { &[] } else { &estado.zonas };
    for zona in zonas {
        match alcance(estado, zona) {
            Alcance::Internet => analisar_internet(zona, estado.ssh.ativo, &mut achados),
            Alcance::RedeDeCasa => analisar_casa(zona, estado.ssh.ativo, &mut achados),
            _ => {}
        }
        if let Some(texto) = diferenca_texto(zona) {
            achados.push(achado(
                Nivel::Medio,
                &zona.nome,
                &format!(
                    "Zona {}: o que vale agora é diferente do permanente",
                    zona.nome
                ),
                &texto,
            ));
        }
    }
    if estado.log_negados == "off" {
        achados.push(achado(
            Nivel::Info,
            "",
            "Tentativas bloqueadas não são registradas",
            "O registro (LogDenied) está desligado: o firewall bloqueia, mas não anota. Ligue em Presets → \"Registrar tentativas bloqueadas\" para ver quem tenta entrar.",
        ));
    }
    // Modo pânico: o mesmo ALTO em todas as telas (a avaliação única)
    if estado.panico {
        achados.push(achado(
            Nivel::Alto,
            "",
            "Modo pânico ligado: o PC está sem rede",
            "Todo o tráfego de rede está cortado: nada entra nem sai (nem internet para você). Desligue quando o perigo passar.",
        ));
    }
    // SSH ligado e a internet chegando por uma zona que aceita tudo
    if estado.ssh.ativo && !estado.panico {
        for z in zonas_da_internet(estado).iter().filter(|z| z.runtime.target.eq_ignore_ascii_case("ACCEPT")) {
            achados.push(achado(
                if estado.ssh.tem_chave { Nivel::Alto } else { Nivel::Critico },
                &z.nome,
                if estado.ssh.tem_chave { "SSH ligado e a INTERNET alcança" } else { "SSH ligado sem chave e a INTERNET alcança" },
                "A zona aceita tudo, então o SSH ligado fica ao alcance de qualquer um na internet. Desligue o SSH ou tire a zona da internet.",
            ));
        }
    }
    // SSH ligado e sem chave, alcançado pela internet: crítico (igual à confirmação e à Proteção)
    if estado.ssh.ativo && !estado.ssh.tem_chave {
        let internet: Vec<String> = zonas_da_internet(estado).iter().map(|z| z.nome.clone()).collect();
        for a in &mut achados {
            if internet.contains(&a.zona) && (a.titulo.contains("ssh") || a.titulo.contains("SSH")) && a.nivel > Nivel::Critico {
                a.nivel = Nivel::Critico;
                a.texto = format!("Sem chave configurada, o servidor deve aceitar senha. {}", a.texto);
            }
        }
    }
    // Zona que só chega à internet por uma origem pública: o conserto é tirar a origem
    for a in &mut achados {
        if let Some(z) = estado.zona(&a.zona)
            && let Some(l) = crate::modulos::presets::presets::tirar_origens_publicas(estado, z, crate::modulos::firewall::modelo::Camada::Ambas)
        {
            let origens: Vec<String> = l
                .iter()
                .filter_map(|m| match m {
                    crate::modulos::mudancas::mudanca::Mudanca::MoverSource { source, .. } => Some(source.clone()),
                    _ => None,
                })
                .collect();
            a.texto = format!(
                "A zona {} é da rede de casa, mas recebeu a origem pública {}: por ela, a INTERNET alcança o que essa zona libera. O conserto é TIRAR essa origem (Ações → Mover origem, o botão de 1 clique na Proteção ou o preset \"Fechar tudo que vem da internet\", que nesse caso só tira a origem). Não feche a porta: isso cortaria também a rede de casa.",
                z.nome,
                origens.join(", ")
            );
        }
    }
    achados.sort_by_key(|a| a.nivel);
    achados
}

// O que a internet consegue alcançar nesta zona
fn analisar_internet(zona: &Zona, ssh_ativo: bool, achados: &mut Vec<Achado>) {
    let servidor = if ssh_ativo { " O servidor SSH está LIGADO: dá para tentar entrar agora." } else { " O servidor SSH está desligado hoje, mas fica exposto assim que for ligado." };
    let cfg = &zona.runtime;
    let z = zona.nome.as_str();
    if cfg.target.eq_ignore_ascii_case("ACCEPT") {
        achados.push(achado(
            Nivel::Critico,
            z,
            &format!("A zona {z} aceita TUDO que vem da internet"),
            "O alvo da zona é ACCEPT: qualquer porta deste PC fica aberta para quem estiver na internet. Tire dela a interface ou a origem que a liga à internet (Ações → Mover) ou use o preset \"Fechar tudo que vem da internet\".",
        ));
    }
    for porta in &cfg.portas {
        if tamanho_faixa(porta) > 1000 {
            achados.push(achado(
                Nivel::Critico,
                z,
                &format!("Faixa enorme {} aberta para a internet", porta.texto()),
                &format!(
                    "São {} portas abertas para qualquer um na internet: na prática é quase igual a aceitar tudo. Feche a faixa (botão na Proteção ou Ações → Fechar porta).",
                    tamanho_faixa(porta)
                ),
            ));
            continue;
        }
        if crate::modulos::presets::presets::cobre(porta, &crate::modulos::firewall::modelo::Porta::nova("22", "tcp")) {
            achados.push(achado(
                Nivel::Alto,
                z,
                &if porta.porta == "22" {
                    format!("Porta {} (a do SSH) aberta para a internet", porta.texto())
                } else {
                    format!("Faixa {} (inclui a 22, do SSH) aberta para a internet", porta.texto())
                },
                &format!("A porta 22 é a do acesso remoto ao terminal (SSH).{servidor} Use o preset \"SSH só pela rede de casa\" ou a seção SSH → \"Só para a rede de casa\"."),
            ));
            continue;
        }
        achados.push(achado(
            Nivel::Alto,
            z,
            &format!("Porta {} aberta para a internet", porta.texto()),
            &format!(
                "Qualquer pessoa na internet pode tentar falar com {} deste PC pela zona {z}. Feche em Ações → Fechar porta. Se é para dev, o preset \"Porta de dev só para a rede de casa\" fecha aqui e abre só para casa.",
                descrever_porta(porta)
            ),
        ));
    }
    for servico in &cfg.servicos {
        let (o_que, inofensivo) = explicar_servico(servico);
        if !inofensivo {
            achados.push(achado(
                Nivel::Alto,
                z,
                &format!("Serviço {servico} aberto para a internet"),
                &format!(
                    "{}. Na zona {z}, isso fica exposto a qualquer um na internet.{}",
                    {
                        let mut c = o_que.chars();
                        c.next().map(|p| p.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
                    },
                    if servico == "ssh" { servidor } else { "" }
                ),
            ));
        }
    }
    for encaminhamento in &cfg.encaminhamentos {
        achados.push(achado(
            Nivel::Alto,
            z,
            "Encaminhamento de porta vindo da internet",
            &format!("A regra {encaminhamento} repassa conexões de fora para dentro."),
        ));
    }
    for protocolo in &cfg.protocolos {
        achados.push(achado(
            Nivel::Medio,
            z,
            &format!("Protocolo {protocolo} liberado inteiro"),
            "Todo o protocolo entra, sem filtro de porta.",
        ));
    }
    for regra in &cfg.regras_ricas {
        if regra.contains("accept") {
            achados.push(achado(
                Nivel::Medio,
                z,
                "Regra especial (rich rule) que libera entrada",
                &format!("Confira se ainda precisa: {regra}"),
            ));
        }
    }
    if cfg.masquerade {
        achados.push(achado(
            Nivel::Medio,
            z,
            "Este PC está fazendo papel de roteador (masquerade)",
            "O masquerade traduz endereços de outra rede para a internet. Só faz sentido se o PC compartilha a conexão.",
        ));
    }
}

// O que os aparelhos da rede de casa alcançam nesta zona
fn analisar_casa(zona: &Zona, ssh_ativo: bool, achados: &mut Vec<Achado>) {
    let cfg = &zona.runtime;
    let z = zona.nome.as_str();
    let rede = cfg.sources.join(", ");
    if cfg.target.eq_ignore_ascii_case("ACCEPT") {
        achados.push(achado(
            Nivel::Alto,
            z,
            &format!("A rede de casa ({rede}) entra em qualquer porta"),
            "O alvo da zona é ACCEPT: todo aparelho do wifi (inclusive de visita) alcança qualquer serviço deste PC.",
        ));
    }
    if cfg.servicos.iter().any(|s| s == "ssh") {
        achados.push(achado(
            Nivel::Medio,
            z,
            "SSH aberto para a rede de casa",
            &format!(
                "Qualquer aparelho de {rede} pode tentar entrar no terminal deste PC{}. Use chave em vez de senha, ou feche se não usa.",
                if ssh_ativo { "" } else { " quando o servidor SSH estiver ligado (hoje está desligado)" }
            ),
        ));
    }
    for porta in &cfg.portas {
        if tamanho_faixa(porta) > 1000 {
            achados.push(achado(
                Nivel::Info,
                z,
                &format!("Faixa larga {} aberta para a rede de casa", porta.texto()),
                &format!("Bom para dev, mas vale para todo aparelho de {rede}, inclusive visita no wifi. Da internet, não entra."),
            ));
        }
    }
}

// "o serviço da porta 8080" / "as portas 3000 a 3010"
fn descrever_porta(porta: &crate::modulos::firewall::modelo::Porta) -> String {
    match porta.porta.split_once('-') {
        Some((a, b)) => format!("as portas {a} a {b} ({})", porta.protocolo),
        None => format!("o programa da porta {} ({})", porta.porta, porta.protocolo),
    }
}

// Monta um achado
fn achado(nivel: Nivel, zona: &str, titulo: &str, texto: &str) -> Achado {
    Achado {
        nivel,
        zona: zona.into(),
        titulo: titulo.into(),
        texto: texto.into(),
    }
}
// #endregion

// #region Runtime × permanente
/// Uma diferença entre o que vale agora e o que volta ao reiniciar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diferenca {
    pub o_que: String,
    pub so_agora: Vec<String>,
    pub so_permanente: Vec<String>,
}

// As diferenças da zona, item por item
pub fn diferencas(zona: &Zona) -> Vec<Diferenca> {
    let (r, p) = (&zona.runtime, &zona.permanente);
    let mut lista = Vec::new();
    let mut comparar = |o_que: &str, a: Vec<String>, b: Vec<String>| {
        let so_agora: Vec<String> = a.iter().filter(|x| !b.contains(x)).cloned().collect();
        let so_permanente: Vec<String> = b.iter().filter(|x| !a.contains(x)).cloned().collect();
        if !so_agora.is_empty() || !so_permanente.is_empty() {
            lista.push(Diferenca {
                o_que: o_que.into(),
                so_agora,
                so_permanente,
            });
        }
    };
    let portas = |c: &ConfigZona| c.portas.iter().map(|p| p.texto()).collect();
    comparar("serviços", r.servicos.clone(), p.servicos.clone());
    comparar("portas", portas(r), portas(p));
    comparar(
        "regras especiais",
        r.regras_ricas.clone(),
        p.regras_ricas.clone(),
    );
    comparar("origens", r.sources.clone(), p.sources.clone());
    comparar(
        "masquerade",
        vec![r.masquerade.to_string()],
        vec![p.masquerade.to_string()],
    );
    comparar("alvo", vec![r.target.clone()], vec![p.target.clone()]);
    lista
}

// Resumo das diferenças em uma frase (None se iguais)
pub fn diferenca_texto(zona: &Zona) -> Option<String> {
    let lista = diferencas(zona);
    if lista.is_empty() {
        return None;
    }
    let partes: Vec<String> = lista
        .iter()
        .map(|d| {
            let mut t = d.o_que.clone();
            if !d.so_agora.is_empty() {
                t += &format!(
                    " — {} vale só agora e some ao recarregar ou reiniciar",
                    d.so_agora.join(", ")
                );
            }
            if !d.so_permanente.is_empty() {
                t += &format!(
                    "{} {} passa a valer ao recarregar ou reiniciar",
                    if d.so_agora.is_empty() { ":" } else { ";" },
                    d.so_permanente.join(", ")
                );
            }
            t
        })
        .collect();
    Some(partes.join(" · "))
}
// #endregion

// #region Resumo
/// As duas frases do topo do painel.
pub struct Resumo {
    pub internet: Vec<String>,
    pub casa: Vec<String>,
    pub pior: Option<Nivel>,
}

// O que cada lado (internet, casa) alcança, item por item
pub fn resumir(estado: &Estado) -> Resumo {
    let mut internet = Vec::new();
    let mut casa = Vec::new();
    for zona in &estado.zonas {
        let destino = match alcance(estado, zona) {
            Alcance::Internet => &mut internet,
            Alcance::RedeDeCasa => &mut casa,
            _ => continue,
        };
        if zona.runtime.target.eq_ignore_ascii_case("ACCEPT") {
            destino.push(format!("TUDO (zona {} aceita qualquer porta)", zona.nome));
        }
        destino.extend(zona.runtime.servicos.iter().cloned());
        destino.extend(zona.runtime.portas.iter().map(|p| p.texto()));
    }
    if estado.panico {
        internet.clear();
        casa.clear();
    }
    // O mesmo item por duas zonas aparece uma vez só
    for v in [&mut internet, &mut casa] {
        let mut vistos = std::collections::HashSet::new();
        v.retain(|x| vistos.insert(x.clone()));
    }
    let pior = analisar(estado).first().map(|a| a.nivel);
    Resumo {
        internet,
        casa,
        pior,
    }
}
// #endregion
