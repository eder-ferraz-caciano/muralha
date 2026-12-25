//! Teste de matriz da fonte única de risco: em toda combinação de SSH (ligado/desligado ×
//! com/sem chave) × origem pública na casa × zona × ação, a prévia, a confirmação, a Saúde e
//! a Proteção têm de concordar, o texto tem de citar os motivos e o desfazer tem de devolver
//! exatamente o estado anterior. Qualquer divergência falha o teste (com a lista completa).

use muralha::modulos::firewall::falso::FirewallFalso;
use muralha::modulos::firewall::modelo::{Camada, Estado, Porta};
use muralha::modulos::firewall::porta::{Firewall, aplicar_lote};
use muralha::modulos::mudancas::mudanca::{Mudanca, inverso_do_lote};
use muralha::modulos::mudancas::precondicao::lote_aplicavel;
use muralha::modulos::mudancas::risco::{risco, risco_do_lote, simular};
use muralha::modulos::presets::presets::montar;
use muralha::modulos::protecao::nota::avaliar;
use muralha::modulos::saude::exposicao::{Nivel, analisar};
use muralha::modulos::ssh::modelo::AlvoSsh;

// #region Cenários
const ZONAS: [&str; 4] = ["public", "home", "trusted", "drop"];

// O PC simulado no cenário pedido
fn cenario(ssh_ligado: bool, chave: bool, origem_publica: bool) -> FirewallFalso {
    let mut fw = FirewallFalso::exemplo();
    fw.estado.ssh.tem_chave = chave;
    if ssh_ligado {
        let de = fw.estado.ssh.alvo();
        fw.aplicar(&Mudanca::SshDefinir { de, para: AlvoSsh { ativo: true, no_boot: false } }).unwrap();
    }
    if origem_publica {
        fw.aplicar(&Mudanca::MoverSource {
            source: "0.0.0.0/1".into(),
            de: String::new(),
            para: "home".into(),
            camada: Camada::Ambas,
        })
        .unwrap();
    }
    fw.aplicadas.clear();
    fw
}

// Todas as ações (cada uma um lote, como as telas montam) sobre o estado
fn acoes(e: &Estado) -> Vec<(String, Vec<Mudanca>)> {
    let mut v: Vec<(String, Vec<Mudanca>)> = Vec::new();
    // Tela SSH: ligar/desligar, com e sem o boot
    let de = e.ssh.alvo();
    for no_boot in [false, true] {
        let para = AlvoSsh { ativo: !de.ativo, no_boot: if no_boot { !de.ativo } else { de.no_boot } };
        if para != de {
            v.push((format!("ssh {:?}", para), vec![Mudanca::SshDefinir { de, para }]));
        }
    }
    // Presets
    for (id, porta) in [("porta-dev-casa", "8000"), ("porta-dev-casa", "22"), ("ssh-so-casa", ""), ("fechar-internet", ""), ("samba-casa", ""), ("registrar-bloqueios", "")] {
        if let Ok(l) = montar(id, e, porta)
            && !l.is_empty()
        {
            v.push((format!("preset {id} {porta}"), l));
        }
    }
    // Ações, em cada zona
    let iface = "wlp2s0".to_string();
    let de_iface = e.zona_da_interface(&iface).unwrap_or("").to_string();
    for z in ZONAS {
        if z != de_iface && !(de_iface.is_empty() && z == e.zona_padrao) {
            v.push((format!("mover {iface} → {z}"), vec![Mudanca::MoverInterface { interface: iface.clone(), de: de_iface.clone(), para: z.into(), camada: Camada::Ambas }]));
        }
        for porta in ["22", "8080", "5170-5180", "1-65535"] {
            let p = Porta::nova(porta, "tcp");
            if !e.zona(z).is_some_and(|x| x.runtime.portas.contains(&p)) {
                v.push((format!("abrir {porta} em {z}"), vec![Mudanca::AbrirPorta { zona: z.into(), porta: p, camada: Camada::Ambas }]));
            }
        }
        if !e.zona(z).is_some_and(|x| x.runtime.servicos.iter().any(|s| s == "ssh")) {
            v.push((format!("liberar ssh em {z}"), vec![Mudanca::AbrirServico { zona: z.into(), servico: "ssh".into(), camada: Camada::Ambas }]));
        }
    }
    // Modo pânico
    v.push((format!("pânico {}", !e.panico), vec![Mudanca::Panico { ligar: !e.panico }]));
    // Tirar a origem pública
    for z in &e.zonas {
        for s in z.runtime.sources.iter().filter(|s| *s == "0.0.0.0/1") {
            v.push((format!("tirar {s} de {}", z.nome), vec![Mudanca::MoverSource { source: s.clone(), de: z.nome.clone(), para: String::new(), camada: Camada::Ambas }]));
        }
    }
    v
}

// O estado comparável: listas ordenadas (a ordem interna não importa ao firewall)
fn normal(e: &Estado) -> String {
    let mut zonas: Vec<String> = e
        .zonas
        .iter()
        .map(|z| {
            let c = |cfg: &muralha::modulos::firewall::modelo::ConfigZona| {
                let mut s = cfg.servicos.clone();
                s.sort();
                let mut p: Vec<String> = cfg.portas.iter().map(|p| p.texto()).collect();
                p.sort();
                let mut i = cfg.interfaces.clone();
                i.sort();
                let mut o = cfg.sources.clone();
                o.sort();
                format!("{} s{s:?} p{p:?} i{i:?} o{o:?}", cfg.target)
            };
            format!("{}: R[{}] P[{}]", z.nome, c(&z.runtime), c(&z.permanente))
        })
        .collect();
    zonas.sort();
    format!("{zonas:?} ssh{:?} log{} panico{}", e.ssh.alvo(), e.log_negados, e.panico)
}
// #endregion

// #region Matriz
#[test]
fn matriz_da_fonte_unica_de_risco() {
    let mut falhas: Vec<String> = Vec::new();
    let mut casos = 0;
    for ssh_ligado in [false, true] {
        for chave in [false, true] {
            for origem in [false, true] {
                let base = cenario(ssh_ligado, chave, origem);
                let nome_cen = format!("[ssh={ssh_ligado} chave={chave} origem={origem}]");
                for (acao, lote) in acoes(&base.estado) {
                    casos += 1;
                    let ctx = format!("{nome_cen} {acao}");
                    conferir(&base, &lote, &ctx, &mut falhas, true);
                }
            }
        }
    }
    assert!(casos > 100, "poucos casos: {casos}");
    assert!(falhas.is_empty(), "{} divergência(s) em {casos} casos:\n{}", falhas.len(), falhas.join("\n"));
}

// Confere um lote: prévia = confirmação, Saúde = Proteção, motivos no texto, desfazer exato
fn conferir(base: &FirewallFalso, lote: &[Mudanca], ctx: &str, falhas: &mut Vec<String>, com_desfazer: bool) {
    let antes = &base.estado;
    if lote_aplicavel(antes, lote).is_err() {
        return;
    }
    // A prévia (presets) e a confirmação usam o lote passo a passo: o pior tem de ser igual
    let (pior, riscos) = risco_do_lote(antes, lote);
    let mut e = antes.clone();
    let mut pior_passos = Nivel::Info;
    for m in lote {
        let r = risco(&e, m);
        pior_passos = pior_passos.min(r.nivel);
        match simular(&e, m) {
            Some(d) => e = d,
            None => {
                falhas.push(format!("{ctx}: o passo \"{}\" não se aplica", m.descricao()));
                return;
            }
        }
    }
    if pior != pior_passos {
        falhas.push(format!("{ctx}: prévia {:?} ≠ confirmação {:?}", pior_passos, pior));
    }
    // Aplica de verdade (no falso) e confere com a avaliação única
    let mut fw = FirewallFalso::exemplo();
    fw.estado = antes.clone();
    if let Err(erro) = aplicar_lote(&mut fw, lote) {
        falhas.push(format!("{ctx}: não aplicou: {erro}"));
        return;
    }
    let depois = &fw.estado;
    let (_, itens_antes) = avaliar(antes);
    let (_, itens) = avaliar(depois);
    let texto: String = riscos.iter().map(|r| r.texto.clone()).collect::<Vec<_>>().join(" ");
    for i in itens.iter().filter(|i| i.nivel <= Nivel::Medio) {
        let novo = muralha::modulos::protecao::nota::e_novo(&itens_antes, i);
        if novo && i.nivel < pior {
            falhas.push(format!("{ctx}: a confirmação diz {:?}, mas a Proteção passa a mostrar {:?} \"{}\"", pior, i.nivel, i.titulo));
        }
        if novo && !texto.contains(i.titulo.trim_start_matches("Firewall: ")) {
            falhas.push(format!("{ctx}: o texto não cita o motivo \"{}\"", i.titulo));
        }
    }
    // A confirmação também não pode ser MAIS grave do que o PC fica (nível sem motivo)
    let pior_depois = itens.iter().map(|i| i.nivel).min().unwrap_or(Nivel::Info);
    if pior <= Nivel::Alto && pior < pior_depois {
        falhas.push(format!("{ctx}: a confirmação diz {:?}, mas depois o pior ponto do PC é {:?}", pior, pior_depois));
    }
    // Saúde e Proteção: o mesmo pior nível do firewall/SSH
    let saude = analisar(depois).iter().map(|a| a.nivel).min().unwrap_or(Nivel::Info);
    let prot_crit = itens.iter().any(|i| i.nivel == Nivel::Critico);
    if (saude == Nivel::Critico) != prot_crit {
        falhas.push(format!("{ctx}: Saúde {:?} × Proteção crítico={prot_crit}", saude));
    }
    // Desfazer: existe e devolve exatamente o estado anterior
    if com_desfazer {
        let Some(inverso) = inverso_do_lote(lote) else {
            falhas.push(format!("{ctx}: sem desfazer"));
            return;
        };
        if let Err(erro) = lote_aplicavel(depois, &inverso) {
            falhas.push(format!("{ctx}: desfazer recusado: {erro}"));
            return;
        }
        // O próprio desfazer também passa pelas mesmas conferências
        conferir(&fw, &inverso, &format!("{ctx} (desfazer)"), falhas, false);
        if let Err(erro) = aplicar_lote(&mut fw, &inverso) {
            falhas.push(format!("{ctx}: desfazer falhou: {erro}"));
            return;
        }
        if normal(&fw.estado) != normal(antes) {
            falhas.push(format!("{ctx}: o desfazer não devolveu o estado\n  antes:  {}\n  depois: {}", normal(antes), normal(&fw.estado)));
        }
    }
}
// #endregion

// #region Zona padrão
// Mover uma interface que segue a zona padrão (sem zona própria) tem desfazer e ele a devolve
#[test]
fn desfazer_interface_da_zona_padrao() {
    let mut fw = FirewallFalso::exemplo();
    let padrao = fw.estado.zona_padrao.clone();
    // Uma interface sem zona própria: tira a enp3s0 de onde estiver (ela passa a seguir a padrão)
    for z in &mut fw.estado.zonas {
        z.runtime.interfaces.retain(|i| i != "enp3s0");
        z.permanente.interfaces.retain(|i| i != "enp3s0");
    }
    assert_eq!(fw.estado.zona_da_interface("enp3s0"), None);
    // Como a tela Ações monta: "de" vazio (segue a padrão)
    let de = fw.estado.zona_da_interface("enp3s0").unwrap_or("").to_string();
    let lote = vec![Mudanca::MoverInterface { interface: "enp3s0".into(), de, para: "drop".into(), camada: Camada::Ambas }];
    lote_aplicavel(&fw.estado, &lote).expect("aplicável");
    aplicar_lote(&mut fw, &lote).unwrap();
    assert_eq!(fw.estado.zona_da_interface("enp3s0"), Some("drop"));
    let inverso = inverso_do_lote(&lote).expect("tem desfazer");
    lote_aplicavel(&fw.estado, &inverso).expect("desfazer aplicável");
    aplicar_lote(&mut fw, &inverso).unwrap();
    // Volta a SEGUIR a zona padrão (sem zona própria), não como membro fixo dela
    assert_eq!(fw.estado.zona_da_interface("enp3s0"), None);
    let _ = padrao;
}
// #endregion
