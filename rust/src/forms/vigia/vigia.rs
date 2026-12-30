//! Tela do Vigia: repositórios e dependências suspeitos, o que roda sozinho (com aprovar,
//! investigar e desativar com desfazer), integridade dos programas e ClamAV opcional.
//! Tudo pesado roda em segundo plano; nada daqui executa arquivo dos repositórios.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::avisos;
use crate::compartilhado::texto::{item, marca, md, plural};
use crate::generated::{BannerStyle, FrmVigia};
use crate::modulos::vigia::autoexec::{Tipo};
use crate::modulos::vigia::config::{self, Config};
use crate::modulos::vigia::modelo::{Aviso, Nivel};
use crate::modulos::vigia::servico::{self, Automatica, Exame};
use std::sync::Mutex;

// #region Estado
/// O estado do form (não usado: o Vigia guarda o seu em `TELA`, que os retornos de segundo plano leem).
#[derive(Default)]
pub struct Data {}

/// O que a tela mostra.
#[derive(Default)]
struct Tela {
    exame: Option<Exame>,
    inspecao: Option<(String, Vec<Aviso>)>,
    auto: Option<Automatica>,
    integridade: Option<Result<Vec<Aviso>, String>>,
    clam: Option<Result<Vec<Aviso>, String>>,
    examinando: bool,
    minutos: u32,
    /// Chave do item em "Investigar" (só ele mostra o detalhe longo).
    investigando: Option<String>,
    /// Chave do item para o qual o "Entendi" vale.
    entendi: Option<String>,
    /// Depois de uma ação, nada fica escolhido (o segundo clique não pega outro item).
    sem_selecao: bool,
    /// Mudança escolhida, pela chave: None = ainda não escolheu (abre no primeiro); Some(None) = nada.
    escolhida: Option<Option<String>>,
    /// Hora da última ação (cliques repetidos em menos de meio segundo são ignorados).
    ultima_acao: Option<std::time::Instant>,
}

static TELA: Mutex<Option<Tela>> = Mutex::new(None);

// Mexe no estado da tela
fn tela<T>(f: impl FnOnce(&mut Tela) -> T) -> T {
    let mut g = TELA.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Tela::default))
}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmVigia {
    // #region Geral
    // A seção apareceu: lê as preferências e, na primeira vez, examina tudo
    pub fn frmVigia_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        let cfg = config::ler();
        self.edtPastas.set_text(ui, cfg.pastas.join("; "));
        self.swtInternet.set_checked(ui, cfg.consultas_internet);
        if let Some(p) = cfg.pastas.iter().find(|p| !config::expandir(p).is_dir()) {
            avisos::erro(ui, "Pasta vigiada não existe mais", &format!("\"{p}\" não existe. Corrija a lista de pastas e clique em Salvar."));
        }
        if tela(|t| t.exame.is_none() && !t.examinando) {
            examinar(ui, false);
        }
        fotografar(ui);
        mostrar(ui);
    }

    // A cada minuto: varredura agendada (incremental) no intervalo escolhido
    pub fn tmrVigia_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        let cfg = config::ler();
        let vez = tela(|t| {
            t.minutos += 1;
            let _ = t;
            cfg.intervalo_min > 0 && t.minutos >= cfg.intervalo_min && !t.examinando
        });
        // A fotografia é leve: a cada minuto
        fotografar(ui);
        if vez {
            tela(|t| t.minutos = 0);
            examinar(ui, false);
        }
    }

    // Troca a aba interna
    pub fn segVigia_change(&mut self, ui: &mut Ui, _sender: crate::generated::SegmentedControl, value: i64) {
        self.pnlProjetos.set_visible(ui, value == 0);
        self.pnlAuto.set_visible(ui, value == 1);
        self.pnlIntegridade.set_visible(ui, value == 2);
        self.pnlClam.set_visible(ui, value == 3);
        mostrar(ui);
    }
    // #endregion

    // #region Projetos
    // Examina agora (só o que mudou)
    pub fn btnExaminar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        examinar(ui, false);
    }

    // Esquece a memória e examina tudo de novo
    pub fn btnExaminarTudo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        examinar(ui, true);
    }

    // Inspeciona uma pasta recém-clonada antes de instalar qualquer coisa
    pub fn btnInspecionar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let pasta = self.edtInspecionar.text(ui);
        let cfg = config::ler();
        sender.set_enabled(ui, false);
        self.lblExame.set_text(ui, "Inspecionando (só lendo os arquivos)…");
        ui.background(self.form.id, move || servico::inspecionar(&cfg, &pasta).map(|r| (pasta, r)), move |ui, r| {
            sender.set_enabled(ui, true);
            match r {
                Ok((pasta, (avisos, erro))) => {
                    let n = avisos.iter().filter(|a| a.nivel <= Nivel::Medio).count();
                    let pior = avisos.iter().map(|a| a.nivel).min().filter(|n| *n <= Nivel::Medio);
                    tela(|t| t.inspecao = Some((std::path::Path::new(pasta.trim()).components().collect::<std::path::PathBuf>().display().to_string(), avisos)));
                    if let Some(t) = FrmVigia::components(ui) {
                        t.lstRepos.set_item_index(ui, 0);
                        t.lblExame.set_text(ui, match (n, erro) {
                            (_, Some(e)) => format!("Inspeção feita, mas a consulta na internet falhou: {e}"),
                            (0, None) => "Inspeção feita: nada médio ou pior. Ainda assim, leia os scripts antes de instalar.".into(),
                            (n, None) => format!("Inspeção feita: {}, o pior {}. Leia antes de instalar.", plural(n, "aviso", "avisos"), pior.map(|p| p.nome()).unwrap_or("MÉDIO")),
                        });
                    }
                    mostrar(ui);
                }
                Err(e) => {
                    if let Some(t) = FrmVigia::components(ui) {
                        t.lblExame.set_text(ui, format!("✖ {e}"));
                    }
                }
            }
        });
    }

    // Liga ou desliga as consultas na internet (com explicação)
    pub fn swtInternet_change(&mut self, ui: &mut Ui, _sender: crate::generated::Switch, value: bool) {
        let mut cfg = config::ler();
        if cfg.consultas_internet == value {
            return;
        }
        cfg.consultas_internet = value;
        match config::gravar(&cfg) {
            Ok(()) if value => avisos::sucesso(ui, "Consultas ligadas", "No próximo exame, o Muralha manda ao osv.dev só o ecossistema, o nome e a versão de cada pacote (nunca caminho nem nome de projeto) e confere o gradle-wrapper.jar no site do Gradle."),
            Ok(()) => avisos::sucesso(ui, "Consultas desligadas", "Nada mais sai deste PC; o exame continua só com as regras locais."),
            Err(e) => avisos::erro(ui, "Não deu para salvar", &e),
        }
    }

    // Salva as pastas vigiadas e examina
    pub fn btnPastas_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let texto = self.edtPastas.text(ui);
        let inteiro = texto.trim().to_string();
        let pastas: Vec<String> = if !inteiro.is_empty() && config::expandir(&inteiro).is_dir() { vec![inteiro] } else { texto.split([';', ',']).map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect() };
        if pastas.is_empty() {
            avisos::erro(ui, "Nenhuma pasta", "Escreva pelo menos uma pasta (por exemplo ~/Documentos/GitHub).");
            return;
        }
        if let Some(e) = pastas.iter().find_map(|p| servico::conferir_pasta(p).err().or_else(|| servico::grande_demais(&config::expandir(p)))) {
            avisos::erro(ui, "Pasta inválida", &e);
            return;
        }
        let mut cfg = config::ler();
        cfg.pastas = pastas;
        if let Err(e) = config::gravar(&cfg) {
            avisos::erro(ui, "Não deu para salvar", &e);
            return;
        }
        if crate::compartilhado::conexao::simulacao_ativa() {
            avisos::sucesso(ui, "Pastas salvas", "Na simulação, o exame usa os repositórios de exemplo; no modo real, estas pastas.");
        }
        examinar(ui, false);
    }

    // Mostra os avisos do repositório escolhido
    pub fn lstRepos_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox, _value: String) {
        self.lstAvisos.set_item_index(ui, 0);
        mostrar(ui);
    }

    // Mostra o aviso escolhido
    pub fn lstAvisos_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox, _value: String) {
        mostrar_aviso(ui);
    }
    // #endregion

    // #region O que roda sozinho
    // Mostra a mudança escolhida
    pub fn lstMudancas_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox, _value: String) {
        let i = usize::try_from(self.lstMudancas.item_index(ui)).ok();
        let chave = tela(|x| i.and_then(|i| x.auto.as_ref().and_then(|a| a.diferencas.get(i).map(|d| d.chave.clone()))));
        tela(|x| x.escolhida = Some(chave));
        mostrar_mudanca(ui);
    }

    // Aprova: a fotografia passa a aceitar esse item como está
    pub fn btnAprovar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if repetido() {
            return;
        }
        let Some(d) = mudanca_escolhida(ui) else { return };
        if !liberado(&d) {
            return;
        }
        match servico::aprovar(&d) {
            Ok(()) => {
                tela(|t| { t.sem_selecao = true; t.entendi = None; t.escolhida = Some(None); });
                self.lstMudancas.set_item_index(ui, -1);
                avisos::sucesso(ui, "Aprovado", &format!("\"{}\" entrou na fotografia aprovada.", d.item.nome));
                fotografar(ui);
            }
            Err(e) => avisos::erro(ui, "Não deu para aprovar", &e),
        }
    }

    // Investigar: mostra tudo que se sabe e como olhar mais de perto
    pub fn btnInvestigar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(d) = mudanca_escolhida(ui) {
            tela(|t| t.investigando = Some(d.chave));
        }
        mostrar_mudanca(ui);
    }

    // Desativa (falso na simulação), com desfazer na lista de desativados
    pub fn btnDesativar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if repetido() {
            return;
        }
        let Some(d) = mudanca_escolhida(ui) else { return };
        if !liberado(&d) {
            return;
        }
        // Dois cliques: o primeiro pede confirmação (desativar muda o que roda sozinho no PC)
        let pedido = DESATIVAR_PEDIDO.lock().ok().and_then(|g| g.clone());
        if pedido.as_ref() != Some(&d.chave) {
            if let Ok(mut g) = DESATIVAR_PEDIDO.lock() {
                *g = Some(d.chave.clone());
            }
            self.btnDesativar.set_text(ui, "Confirmar");
            avisos::sucesso(ui, "Confirme para desativar", &format!("Clique em \"Confirmar\" para desativar \"{}\". Dá para desfazer em \"Reativar\".", d.item.nome));
            return;
        }
        if let Ok(mut g) = DESATIVAR_PEDIDO.lock() {
            *g = None;
        }
        self.btnDesativar.set_text(ui, "Desativar");
        match servico::desativar(&d) {
            Ok(()) => {
                tela(|t| { t.sem_selecao = true; t.entendi = None; t.escolhida = Some(None); });
                self.lstMudancas.set_item_index(ui, -1);
                let sim = crate::compartilhado::conexao::simulacao_ativa();
                avisos::sucesso(ui, if sim { "Desativado (simulação)" } else { "Desativado" }, &format!("\"{}\" foi desativado. Dá para desfazer em \"Reativar\".", d.item.nome));
                fotografar(ui);
            }
            Err(e) => avisos::erro(ui, "Não desativado", &e),
        }
    }

    // Desfaz um desativado
    pub fn btnReativar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if repetido() {
            return;
        }
        let i = self.lstDesativados.item_index(ui);
        let Ok(i) = usize::try_from(i) else {
            avisos::erro(ui, "Nada escolhido", "Escolha um item da lista de desativados.");
            return;
        };
        match servico::reativar(i) {
            Ok(()) => {
                tela(|t| t.sem_selecao = true);
                self.lstDesativados.set_item_index(ui, -1);
                avisos::sucesso(ui, "Reativado", "O item voltou como estava.");
                fotografar(ui);
            }
            Err(e) => avisos::erro(ui, "Não reativado", &e),
        }
    }

    // Tira uma fotografia nova e compara
    pub fn btnFotografar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        fotografar(ui);
    }
    // #endregion

    // #region Integridade e ClamAV
    // rpm -Va filtrado, em segundo plano e com prioridade baixa
    pub fn btnIntegridade_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        sender.set_enabled(ui, false);
        self.lblIntegridade.set_text(ui, "Verificando… pode levar alguns minutos (prioridade baixa: o PC continua usável).");
        ui.background(self.form.id, servico::integridade, move |ui, r| {
            sender.set_enabled(ui, true);
            tela(|t| t.integridade = Some(r));
            mostrar(ui);
        });
    }

    // ClamAV numa pasta (só se já estiver instalado)
    pub fn btnClam_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let pasta = self.edtClamPasta.text(ui);
        sender.set_enabled(ui, false);
        self.lblClam.set_text(ui, "Examinando com o ClamAV (prioridade baixa)…");
        ui.background(self.form.id, move || servico::clamav(&pasta), move |ui, r| {
            sender.set_enabled(ui, true);
            tela(|t| t.clam = Some(r));
            mostrar(ui);
        });
    }
    // #endregion

    // "Entendi" libera Aprovar e Desativar de um item grave
    pub fn chkVigiaEntendi_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        let chave = mudanca_escolhida(ui).map(|d| d.chave);
        tela(|t| t.entendi = if value { chave } else { None });
        mostrar_mudanca(ui);
    }
}

// #region Ações em segundo plano
// O botão Atualizar do cabeçalho: examina (só o que mudou) e fotografa de novo
pub fn atualizar(ui: &mut Ui) {
    if FrmVigia::components(ui).is_some() {
        examinar(ui, false);
        fotografar(ui);
    }
}

// Clique repetido em menos de meio segundo?
fn repetido() -> bool {
    tela(|t| {
        let agora = std::time::Instant::now();
        let rep = t.ultima_acao.is_some_and(|u| agora.duration_since(u).as_millis() < 500);
        if !rep {
            t.ultima_acao = Some(agora);
        }
        rep
    })
}

// Examina as pastas vigiadas em segundo plano
fn examinar(ui: &mut Ui, tudo: bool) {
    let Some(t) = FrmVigia::components(ui) else { return };
    if tela(|x| std::mem::replace(&mut x.examinando, true)) {
        return;
    }
    let cfg: Config = config::ler();
    t.btnExaminar.set_enabled(ui, false);
    t.btnExaminarTudo.set_enabled(ui, false);
    t.lblExame.set_text(ui, "Examinando (só lendo arquivos; repositórios sem mudança são pulados)…");
    ui.background(t.form.id, move || servico::examinar(&cfg, tudo), move |ui, exame| {
        let n = exame.repos.len();
        let re = exame.reanalisados;
        let erro = exame.erro_internet.clone();
        tela(|x| {
            x.examinando = false;
            x.exame = Some(exame);
        });
        if let Some(t) = FrmVigia::components(ui) {
            t.btnExaminar.set_enabled(ui, true);
            t.btnExaminarTudo.set_enabled(ui, true);
            let hora = chrono::Local::now().format("%H:%M");
            t.lblExame.set_text(ui, match erro {
                Some(e) => format!("Examinado às {hora}: {}. A consulta na internet falhou: {e}", plural(n, "projeto", "projetos")),
                None if re == n => format!("Examinado às {hora}: {}, todos lidos.", plural(n, "projeto", "projetos")),
                None if re == 0 => format!("Examinado às {hora}: {}, nenhum mudou desde o último exame.", plural(n, "projeto", "projetos")),
                None => format!("Examinado às {hora}: {}; {} relido(s) porque mudou.", plural(n, "projeto", "projetos"), re).replace(" relido(s) porque mudou", if re == 1 { " relido porque mudou" } else { " relidos porque mudaram" }),
            });
        }
        mostrar(ui);
    });
}

// Fotografa o que roda sozinho em segundo plano
fn fotografar(ui: &mut Ui) {
    let Some(t) = FrmVigia::components(ui) else { return };
    let cfg = config::ler();
    ui.background(t.form.id, move || servico::automatica(&cfg), move |ui, a| {
        tela(|x| x.auto = Some(a));
        mostrar(ui);
    });
}
// #endregion

// #region Montagem
/// Uma linha da lista de repositórios: rótulo e avisos.
struct Grupo {
    rotulo: String,
    avisos: Vec<Aviso>,
}

// Os grupos da lista da esquerda: inspeção, internet e cada repositório (pior primeiro)
fn grupos(t: &Tela) -> Vec<Grupo> {
    let mut g = Vec::new();
    if let Some((pasta, a)) = &t.inspecao {
        g.push(Grupo { rotulo: format!("Inspeção: {}", crate::compartilhado::texto::nome(pasta)), avisos: a.clone() });
    }
    let Some(e) = &t.exame else { return g };
    let maliciosos: Vec<Aviso> = e.internet.iter().filter(|a| a.regra == "osv-malicioso").cloned().collect();
    let falhas: Vec<Aviso> = e.internet.iter().filter(|a| a.regra != "osv-malicioso").cloned().collect();
    if !maliciosos.is_empty() {
        g.push(Grupo { rotulo: "OSV: pacotes MALICIOSOS conhecidos (não rode)".into(), avisos: maliciosos });
    }
    if !falhas.is_empty() {
        g.push(Grupo { rotulo: "OSV: falhas de segurança conhecidas (atualize)".into(), avisos: falhas });
    }
    let mut repos: Vec<Grupo> = e
        .repos
        .iter()
        .map(|r| {
            let nome = r.caminho.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let novo = match r.situacao {
                crate::modulos::vigia::varredura::Situacao::Novo => " · novo",
                crate::modulos::vigia::varredura::Situacao::Alterado => " · mudou",
                _ => "",
            };
            Grupo { rotulo: format!("{}{novo}", crate::compartilhado::texto::nome(&nome)), avisos: r.avisos.clone() }
        })
        .collect();
    repos.sort_by(|a, b| servico::pior(&a.avisos).unwrap_or(Nivel::Info).cmp(&servico::pior(&b.avisos).unwrap_or(Nivel::Info)).then(a.rotulo.cmp(&b.rotulo)));
    g.extend(repos);
    g
}

// Linha de lista de um grupo
fn linha_grupo(g: &Grupo) -> String {
    let relevantes = g.avisos.len();
    match servico::pior(&g.avisos).filter(|n| *n <= Nivel::Baixo) {
        Some(n) => format!("{} {} · {} · {}", marca(n), n.nome(), g.rotulo, plural(relevantes, "aviso", "avisos")),
        None => format!("✓ Nada encontrado · {}", g.rotulo),
    }
}

// Linha de lista de um aviso
fn linha_aviso(a: &Aviso) -> String {
    format!("{} {} · {}", marca(a.nivel), a.nivel.nome(), a.titulo)
}

// O que fazer, pela regra e pelo nível
fn o_que_fazer(a: &Aviso) -> &'static str {
    if a.regra == "autoexec" {
        return match a.nivel {
            Nivel::Critico | Nivel::Alto => "Se não foi você que pôs isso, clique em Desativar (tem desfazer) e investigue; troque as senhas usadas neste PC se achar que foi invadido.",
            Nivel::Medio | Nivel::Baixo => "Se reconhece (um programa que você instalou), aprove. Se não, investigue antes.",
            Nivel::Info => "Se foi você que desinstalou, aprove para atualizar a fotografia.",
        };
    }
    if a.regra.starts_with("rpm-") {
        return "Reinstale o pacote dono do arquivo (você roda: sudo dnf reinstall $(rpm -qf ARQUIVO)) e investigue como isso aconteceu.";
    }
    if a.regra == "clamav" {
        return "Não abra o arquivo. Apague-o (ou mova para a lixeira) se não tiver certeza do que é.";
    }
    match a.nivel {
        Nivel::Critico => "Não rode nada deste projeto (install, build, abrir no editor). Se já rodou, troque senhas e tokens usados neste PC e peça ajuda.",
        Nivel::Alto => "Leia o arquivo apontado antes de instalar ou abrir o projeto. Se não reconhece, não use.",
        Nivel::Medio => "Confira se faz sentido para este projeto. Na dúvida, pergunte a quem mantém.",
        Nivel::Baixo => "Normalmente é legítimo; só confirme que você reconhece.",
        Nivel::Info => "Só para saber.",
    }
}

// Detalhe de um aviso: evidência, porquê e o que fazer
pub fn detalhe(a: &Aviso) -> String {
    let mut s = format!("### {}\n\n**Gravidade:** {} {}\n\n", md(&a.titulo), marca(a.nivel), a.nivel.nome());
    if !a.arquivo.is_empty() {
        s += &format!("**Onde:** `{}`\n\n", a.arquivo.replace('`', "'"));
    }
    if !a.trecho.is_empty() {
        s += &format!("**Trecho:**\n\n```\n{}\n```\n\n", a.trecho.replace("```", "'''"));
    }
    s += &format!("**Por que importa:** {}\n\n**O que fazer:** {}\n", md(&a.porque), o_que_fazer(a));
    s
}

// O grupo escolhido
fn grupo_escolhido(ui: &Ui, g: &[Grupo]) -> Option<usize> {
    let t = FrmVigia::components(ui)?;
    usize::try_from(t.lstRepos.item_index(ui)).ok().filter(|i| *i < g.len())
}

// Redesenha a tela inteira
pub fn mostrar(ui: &mut Ui) {
    let Some(t) = FrmVigia::components(ui) else { return };
    let (gs, auto, integ, clam, examinando) = tela(|x| (grupos(x), x.auto.clone(), x.integridade.clone(), x.clam.clone(), x.examinando));
    let todos: Vec<&Aviso> = gs.iter().flat_map(|g| g.avisos.iter()).chain(auto.iter().flat_map(|a| a.diferencas.iter().map(|d| &d.aviso))).chain(integ.iter().flatten().flatten()).chain(clam.iter().flatten().flatten()).collect();
    let graves = todos.iter().filter(|a| a.nivel <= Nivel::Alto).count();
    let n_repos = tela(|x| x.exame.as_ref().map(|e| e.repos.len()).unwrap_or(0));
    let mudancas = auto.as_ref().map(|a| a.diferencas.len()).unwrap_or(0);
    let alterados = integ.as_ref().and_then(|r| r.as_ref().ok()).map(|v| v.len()).unwrap_or(0);
    t.kpiRepos.set_value(ui, n_repos as f64);
    t.kpiGravesVigia.set_value(ui, graves as f64);
    t.kpiMudancas.set_value(ui, mudancas as f64);
    t.kpiIntegridade.set_value(ui, alterados as f64);
    let pior = todos.iter().map(|a| a.nivel).min();
    let (titulo, texto, estilo) = match pior {
        _ if examinando && n_repos == 0 => ("Examinando…", "Lendo os repositórios e o que roda sozinho. Nada é executado.", BannerStyle::Default),
        Some(Nivel::Critico) => ("Perigo", "Há avisos CRÍTICOS. Veja a evidência nas abas abaixo (os mais graves ficam no topo de cada lista).", BannerStyle::Danger),
        Some(Nivel::Alto) => ("Atenção", "Há avisos ALTOS. Leia a evidência nas abas abaixo antes de instalar ou abrir esses projetos.", BannerStyle::Warning),
        Some(Nivel::Medio) => ("Alguns pontos para conferir", "Nada grave, mas há itens que vale a pena olhar.", BannerStyle::Warning),
        _ => ("Nada suspeito", "Nada médio ou pior nos repositórios, no que roda sozinho e nas verificações feitas.", BannerStyle::Success),
    };
    t.bnrVigia.set_title(ui, titulo);
    t.bnrVigia.set_text(ui, texto);
    t.bnrVigia.set_style(ui, estilo);

    // Projetos
    let linhas: Vec<String> = gs.iter().map(|g| item(&linha_grupo(g))).collect();
    let antes = t.lstRepos.item_index(ui);
    let mudou = t.lstRepos.items(ui) != linhas;
    t.lstRepos.set_items(ui, &linhas);
    let i = if linhas.is_empty() { -1 } else if antes >= 0 && (antes as usize) < linhas.len() && !mudou { antes } else if antes >= 0 && (antes as usize) < linhas.len() { antes } else { 0 };
    t.lstRepos.set_item_index(ui, i);
    let avisos_g: Vec<String> = grupo_escolhido(ui, &gs).map(|i| gs[i].avisos.iter().map(|a| item(&linha_aviso(a))).collect()).unwrap_or_default();
    let antes_a = t.lstAvisos.item_index(ui);
    let mudou_a = t.lstAvisos.items(ui) != avisos_g;
    t.lstAvisos.set_items(ui, &avisos_g);
    t.lstAvisos.set_item_index(ui, if avisos_g.is_empty() { -1 } else if !mudou_a && antes_a >= 0 && (antes_a as usize) < avisos_g.len() { antes_a } else { 0 });
    mostrar_aviso(ui);

    // O que roda sozinho
    let lin_m: Vec<String> = auto.as_ref().map(|a| a.diferencas.iter().map(|d| item(&format!("{} {} · {} · {}", marca(d.aviso.nivel), d.aviso.nivel.nome(), d.item.categoria.nome(), d.aviso.titulo))).collect()).unwrap_or_default();
    let sem = tela(|x| std::mem::take(&mut x.sem_selecao)) && auto.is_some();
    let escolhida = tela(|x| x.escolhida.clone());
    t.lstMudancas.set_items(ui, &lin_m);
    let idx = match escolhida {
        None => if lin_m.is_empty() { -1 } else { 0 },
        Some(None) => -1,
        Some(Some(k)) => auto.as_ref().and_then(|a| a.diferencas.iter().position(|d| d.chave == k)).map(|i| i as i64).unwrap_or(-1),
    };
    t.lstMudancas.set_item_index(ui, idx);
    let lin_d: Vec<String> = auto.as_ref().map(|a| a.desativados.iter().map(|d| item(&format!("{} · {} · {}", d.quando, d.item.categoria.nome(), d.item.nome))).collect()).unwrap_or_default();
    let antes_d = if sem { -1 } else { t.lstDesativados.item_index(ui) };
    t.lstDesativados.set_items(ui, &lin_d);
    t.lstDesativados.set_item_index(ui, if lin_d.is_empty() { -1 } else if antes_d >= 0 && (antes_d as usize) < lin_d.len() { antes_d } else { -1 });
    t.btnReativar.set_enabled(ui, !lin_d.is_empty());
    mostrar_mudanca(ui);

    // Integridade
    let texto_int = match &integ {
        None => "Ainda não verificado. O botão roda `rpm -Va` com prioridade baixa e mostra só programas e bibliotecas alterados.".to_string(),
        Some(Err(e)) => format!("✖ {}", md(e)),
        Some(Ok(v)) if v.is_empty() => format!("✓ Nenhum programa ou biblioteca do sistema alterado.\n\n_{}_", crate::modulos::vigia::integridade::legenda()),
        Some(Ok(v)) => {
            let mut s = format!("**{} do que o pacote instalou:**\n\n", if v.len() == 1 { "1 item diferente".to_string() } else { format!("{} itens diferentes", v.len()) });
            for a in v {
                s += &format!("- {} **{}** — `{}` — rpm: `{}`  \n  {}\n", marca(a.nivel), a.nivel.nome(), a.arquivo.replace('`', "'"), a.trecho.split_whitespace().next().unwrap_or("").replace('`', "'"), md(&a.porque));
            }
            s + &format!("\n_{}_\n\nPara reinstalar um pacote suspeito (você roda): `sudo dnf reinstall $(rpm -qf ARQUIVO)`", crate::modulos::vigia::integridade::legenda())
        }
    };
    t.mdIntegridade.set_text(ui, texto_int);
    if integ.is_some() {
        t.lblIntegridade.set_text(ui, "Verificação concluída. Só lê; nada foi alterado.");
    }

    // ClamAV
    let instalado = servico::clamav_instalado();
    t.btnClam.set_enabled(ui, instalado);
    let texto_clam = match (&clam, instalado) {
        (_, false) => format!("– **O ClamAV não está instalado.** O Muralha não instala nada. Se quiser, rode no terminal:\n\n```\n{}\n```\n\nDepois volte aqui: o exame é só sob demanda, com prioridade baixa.", crate::modulos::vigia::clamav::COMO_INSTALAR),
        (None, true) => "Escolha uma pasta (por exemplo, Downloads) e clique em Examinar. O ClamAV só lê os arquivos.".into(),
        (Some(Err(e)), _) => format!("✖ {}", md(e)),
        (Some(Ok(v)), _) if v.is_empty() => "✓ Nada reconhecido como malicioso nessa pasta.".into(),
        (Some(Ok(v)), _) => v.iter().map(detalhe).collect::<Vec<_>>().join("\n---\n"),
    };
    t.mdClam.set_text(ui, texto_clam);
    let erro_clam = matches!(clam, Some(Err(_)));
    t.lblClam.set_text(ui, if erro_clam { "" } else if crate::compartilhado::conexao::simulacao_ativa() { "Simulação: resultado de exemplo." } else if instalado { "ClamAV encontrado." } else { "" });
}

// O detalhe do aviso escolhido
fn mostrar_aviso(ui: &mut Ui) {
    let Some(t) = FrmVigia::components(ui) else { return };
    let gs = tela(|x| grupos(x));
    let texto = match grupo_escolhido(ui, &gs) {
        None if tela(|x| x.examinando) => "Examinando…".to_string(),
        None => "Nenhum repositório nas pastas vigiadas. Confira as pastas abaixo.".into(),
        Some(gi) => {
            let av = &gs[gi].avisos;
            match usize::try_from(t.lstAvisos.item_index(ui)).ok().and_then(|i| av.get(i)) {
                Some(a) => detalhe(a),
                None => "✓ Nada encontrado neste repositório.".into(),
            }
        }
    };
    t.mdAviso.set_text(ui, texto);
}

// A mudança escolhida
fn mudanca_escolhida(ui: &Ui) -> Option<crate::modulos::vigia::autoexec::Diferenca> {
    let t = FrmVigia::components(ui)?;
    let i = usize::try_from(t.lstMudancas.item_index(ui)).ok()?;
    tela(|x| x.auto.as_ref().and_then(|a| a.diferencas.get(i).cloned()))
}

/// O item que já recebeu o primeiro clique em Desativar (o segundo confirma).
static DESATIVAR_PEDIDO: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

// O detalhe da mudança escolhida (com "investigar" mostra o conteúdo inteiro)
fn mostrar_mudanca(ui: &mut Ui) {
    let Some(t) = FrmVigia::components(ui) else { return };
    let d = mudanca_escolhida(ui);
    let (auto, investigando_chave, entendi) = tela(|x| (x.auto.clone(), x.investigando.clone(), x.entendi.clone()));
    let investigando = d.as_ref().is_some_and(|d| investigando_chave.as_ref() == Some(&d.chave));
    let tem = d.is_some();
    let grave = d.as_ref().is_some_and(|d| d.aviso.nivel <= Nivel::Alto && d.tipo != Tipo::Removido);
    let ok = d.as_ref().is_some_and(|d| entendi.as_ref() == Some(&d.chave));
    t.chkVigiaEntendi.set_visible(ui, grave);
    if t.chkVigiaEntendi.checked(ui) != ok {
        t.chkVigiaEntendi.set_checked(ui, ok);
    }
    t.btnAprovar.set_enabled(ui, tem && (!grave || ok));
    t.btnInvestigar.set_enabled(ui, tem);
    let admin = d.as_ref().is_some_and(|d| servico::comando_admin(&d.item).is_some());
    t.btnDesativar.set_enabled(ui, d.as_ref().is_some_and(|d| d.tipo != Tipo::Removido) && (!grave || ok) && !admin);
    // O pedido de confirmação vale só para o item em que foi feito
    let pedido = DESATIVAR_PEDIDO.lock().ok().and_then(|g| g.clone());
    if pedido.is_some() && pedido != d.as_ref().map(|d| d.chave.clone()) {
        if let Ok(mut g) = DESATIVAR_PEDIDO.lock() {
            *g = None;
        }
        t.btnDesativar.set_text(ui, "Desativar");
    }
    // Dicas que explicam por que um botão está desligado
    let porque = if !tem {
        "Escolha um item da lista primeiro"
    } else if grave && !ok {
        "Item grave: marque \"Entendi\" para liberar"
    } else {
        ""
    };
    t.btnAprovar.set_hint(ui, if porque.is_empty() { "Aceita o item como está na fotografia aprovada" } else { porque });
    t.btnInvestigar.set_hint(ui, if tem { "Mostra o arquivo e o conteúdo, no topo do detalhe" } else { "Escolha um item da lista primeiro" });
    t.btnDesativar.set_hint(
        ui,
        if admin {
            "Precisa de administrador: rode o comando mostrado no detalhe"
        } else if d.as_ref().is_some_and(|d| d.tipo == Tipo::Removido) {
            "O item já foi removido: não há o que desativar"
        } else if porque.is_empty() {
            "Desativa o item (com confirmação e desfazer em Reativar)"
        } else {
            porque
        },
    );
    let texto = match (d, auto) {
        (_, None) => "Fotografando o que roda sozinho…".to_string(),
        (None, Some(a)) if a.primeira => format!("✓ Primeira fotografia tirada: {} que rodam sozinhos. A partir de agora, o que aparecer de novo ou mudar vem para esta lista.", plural(a.total, "item", "itens")),
        (None, Some(a)) if !a.diferencas.is_empty() => format!("Escolha um item da lista ao lado ({}).", plural(a.diferencas.len(), "mudança", "mudanças")),
        (None, Some(a)) => format!("✓ Nada mudou desde a fotografia aprovada ({} vigiados).", plural(a.total, "item", "itens")),
        (Some(d), _) => {
            let mut s = String::new();
            if investigando {
                s += &format!("#### Investigar\n\n**Arquivo:** `{}`\n\n", d.item.caminho.split('#').next().unwrap_or("").replace('`', "'"));
                match &d.item.conteudo {
                    Some(c) => s += &format!("**Conteúdo atual:**\n\n```\n{}\n```\n\n", c.lines().take(40).collect::<Vec<_>>().join("\n").replace("```", "'''")),
                    None => s += "Conteúdo grande ou binário: não mostrado.\n\n",
                }
                s += &format!("**Para olhar mais (você roda, só lê):** `{}`\n\n---\n\n", comando_investigar(&d.item));
            }
            s += &detalhe(&d.aviso);
            s += &format!("\n**Tipo:** {}\n", d.item.categoria.nome());
            let admin = servico::comando_admin(&d.item);
            if admin.is_some() {
                s = s.replace("clique em Desativar (tem desfazer) e investigue", "rode o comando abaixo e investigue");
            }
            match &admin {
                Some(cmd) => s += &format!("\n**Para desativar** (precisa de administrador; o Muralha não usa sudo), rode você mesmo:\n\n```\n{cmd}\n```\n"),
                None if d.item.categoria == crate::modulos::vigia::autoexec::Categoria::SystemdSistema => s += "\n_Desativar pede a senha de administrador na janela do sistema (polkit); o Muralha nunca vê a senha._\n",
                None => {}
            }
            if d.aviso.nivel <= Nivel::Alto && d.tipo != Tipo::Removido {
                s += if admin.is_some() { "\n_Item grave: marque \"Entendi\" para liberar Aprovar. Desativar fica com você (comando acima)._\n" } else { "\n_Item grave: marque \"Entendi\" para liberar Aprovar e Desativar._\n" };
            }
            s
        }
    };
    t.mdMudanca.set_text(ui, texto);
}

// Ação liberada? (item grave pede "Entendi" marcado para ele)
fn liberado(d: &crate::modulos::vigia::autoexec::Diferenca) -> bool {
    d.aviso.nivel > Nivel::Alto || d.tipo == Tipo::Removido || tela(|t| t.entendi.as_ref() == Some(&d.chave))
}

// Um comando só de leitura para o usuário investigar
fn comando_investigar(item: &crate::modulos::vigia::autoexec::Item) -> String {
    use crate::modulos::vigia::autoexec::Categoria::*;
    let arquivo = item.caminho.split('#').next().unwrap_or(&item.caminho);
    match item.categoria {
        SystemdUsuario => format!("systemctl --user status {}", item.nome),
        SystemdSistema => format!("systemctl status {}", item.nome),
        ProgramaLocal => format!("file '{arquivo}'; rpm -qf '{arquivo}'"),
        ChaveSsh => "ssh-keygen -lf ~/.ssh/authorized_keys".into(),
        _ => format!("ls -l '{arquivo}'; rpm -qf '{arquivo}'"),
    }
}
// #endregion
