//! Tela "Assistente": o interruptor do servidor MCP (desligado por padrão), como
//! conectar, a fila de propostas do assistente (revisar pela confirmação comum ou recusar)
//! e o registro de auditoria de cada chamada.

#[allow(unused_imports)]
use aylis::prelude::*;
use std::sync::Mutex;

use crate::compartilhado::texto::{item, md, plural};
use crate::compartilhado::{avisos, confirmacao};
use crate::generated::FrmMcp;
use crate::modulos::mcp::arquivos::{self, Proposta};
use crate::modulos::mcp::ferramentas;

// #region Estado
/// A tela não guarda estado no form: a fila e o registro vêm dos arquivos.
#[derive(Default)]
pub struct Data {}

/// A proposta que está na caixa de confirmação (sai da fila quando for aplicada).
static EM_REVISAO: Mutex<Option<String>> = Mutex::new(None);
/// O que a tela mostrou por último (redesenha só quando muda).
static VISTO: Mutex<Option<(Vec<String>, u64, bool)>> = Mutex::new(None);
/// O valor do interruptor que a tela conhece (o arquivo mudado por fora é desfeito).
static CONHECIDO: Mutex<Option<bool>> = Mutex::new(None);

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmMcp {
    // A seção apareceu: o interruptor como está gravado e tudo redesenhado
    pub fn frmMcp_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        self.swtMcp.set_checked(ui, arquivos::ligado());
        if let Ok(mut v) = VISTO.lock() {
            *v = None;
        }
        mostrar(ui);
    }

    // A cada 2 s: novas propostas ou chamadas aparecem sem clicar
    pub fn tmrMcp_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        mostrar(ui);
    }

    // Liga ou desliga o servidor (vale na próxima chamada do assistente)
    pub fn swtMcp_change(&mut self, ui: &mut Ui, _sender: crate::generated::Switch, value: bool) {
        if value == arquivos::ligado() {
            return;
        }
        let gravado = arquivos::definir_ligado(value);
        if gravado.is_ok() {
            if let Ok(mut c) = CONHECIDO.lock() {
                *c = Some(value);
            }
            let _ = arquivos::auditar("(tela) interruptor", "", if value { "ligado pelo dono" } else { "desligado pelo dono" });
        }
        match gravado {
            Ok(()) if value => avisos::sucesso(ui, "Assistente liberado", "Ele pode ler o Muralha e propor mudanças; nada é aplicado sem você."),
            Ok(()) => avisos::sucesso(ui, "Assistente desligado", "As próximas chamadas serão recusadas (e anotadas no registro)."),
            Err(e) => {
                self.swtMcp.set_checked(ui, !value);
                avisos::erro(ui, "Não deu para gravar", &e);
            }
        }
        if let Ok(mut v) = VISTO.lock() {
            *v = None;
        }
        mostrar(ui);
    }

    // Escolheu uma proposta: mostra o detalhe
    pub fn lstPropostas_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox, _value: String) {
        mostrar_proposta(ui);
    }

    // Abre a confirmação comum com o texto exato e o risco (o polkit pede a senha ao aplicar)
    pub fn btnRevisar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = escolhida(ui) else {
            avisos::erro(ui, "Escolha uma proposta", "Clique numa proposta da lista.");
            return;
        };
        if confirmacao::aberta() {
            avisos::erro(ui, "Termine a confirmação aberta", "Aplique ou cancele a mudança que está na tela.");
            return;
        }
        if let Ok(mut r) = EM_REVISAO.lock() {
            *r = Some(p.id.clone());
        }
        // O texto vem das mudanças (nunca do título gravado no arquivo)
        if let Err(e) = avaliar(&p) {
            avisos::erro(ui, "Proposta inválida", &format!("{e} Recuse esta proposta."));
            mostrar_de_novo(ui);
            return;
        }
        // A lista mostrava outra coisa (o arquivo mudou desde o último desenho)? Confira de novo
        let i = self.lstPropostas.item_index(ui);
        let visto = usize::try_from(i).ok().and_then(|i| self.lstPropostas.items(ui).get(i).cloned()).unwrap_or_default();
        if visto != linha(&p) {
            avisos::erro(ui, "A proposta mudou", "O arquivo dela foi trocado desde que a lista foi desenhada. Confira o texto de novo antes de revisar.");
            mostrar_de_novo(ui);
            return;
        }
        confirmacao::pedir(ui, &format!("Proposta do assistente: {}", titulo(&p)), p.mudancas.clone(), None);
    }

    // Tira a proposta da fila sem aplicar
    pub fn btnRecusar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = escolhida(ui) else {
            avisos::erro(ui, "Escolha uma proposta", "Clique numa proposta da lista.");
            return;
        };
        match arquivos::remover(&p.id) {
            Ok(()) => {
                let _ = arquivos::auditar("(tela) recusar proposta", &p.id, "recusada pelo dono");
                avisos::sucesso(ui, "Proposta recusada", "Nada foi mudado.");
            }
            Err(e) => {
                let _ = arquivos::auditar("(tela) recusar proposta", &p.id, &format!("falhou: {e}"));
                avisos::erro(ui, "Não deu para recusar", &e);
            }
        }
        self.lstPropostas.set_item_index(ui, -1);
        mostrar(ui);
    }
}
// #endregion

// #region Depois da confirmação
// A confirmação aplicou: se era uma proposta, ela sai da fila
pub fn depois_de_aplicar(ui: &mut Ui) {
    let id = EM_REVISAO.lock().ok().and_then(|mut r| r.take());
    if let Some(id) = id {
        let _ = arquivos::remover(&id);
        let _ = arquivos::auditar("(tela) aplicar proposta", &id, "aplicada pelo dono");
        if let Some(t) = FrmMcp::components(ui) {
            t.lstPropostas.set_item_index(ui, -1);
        }
        mostrar(ui);
    }
}

// A confirmação foi cancelada: a proposta continua na fila
pub fn depois_de_cancelar() {
    if let Ok(mut r) = EM_REVISAO.lock() {
        *r = None;
    }
}

// Quantas propostas esperam (para o aviso no canto); desligado, a fila não é lida
pub fn pendentes() -> usize {
    if arquivos::ligado() { arquivos::propostas().len() } else { 0 }
}

// O interruptor foi mudado por fora da tela (outro programa gravou o arquivo)? Desfaz e avisa
pub fn conferir_interruptor(ui: &mut Ui) {
    let agora = arquivos::ligado();
    let conhecido = {
        let Ok(mut c) = CONHECIDO.lock() else { return };
        *c.get_or_insert(agora)
    };
    if agora != conhecido {
        let _ = arquivos::definir_ligado(conhecido);
        let _ = arquivos::auditar("(tela) interruptor", "", "mudado por fora do Muralha; desfeito");
        avisos::erro(ui, "Interruptor do assistente mudado por fora", "Outro programa tentou mudar o interruptor do MCP. O Muralha desfez; só a tela liga ou desliga.");
        if let Some(t) = FrmMcp::components(ui) {
            t.swtMcp.set_checked(ui, conhecido);
        }
        mostrar(ui);
    }
}

// O título de uma proposta: sempre o texto que o Muralha gera das mudanças
fn titulo(p: &Proposta) -> String {
    p.mudancas.iter().map(|m| m.descricao()).collect::<Vec<_>>().join("; ")
}

// A fila que a tela mostra (desligado: vazia)
fn fila() -> Vec<Proposta> {
    if arquivos::ligado() { arquivos::propostas() } else { Vec::new() }
}

// A linha de uma proposta na lista
fn linha(p: &Proposta) -> String {
    match avaliar(p) {
        Ok(r) => item(&format!("{} {} · {} · {}", marca(&r), r, p.quando, titulo(p))),
        Err(_) => item(&format!("⚠ INVÁLIDA · {} · {}.json: recuse", p.quando, p.id)),
    }
}

// Força o redesenho (a lista volta a refletir os arquivos)
fn mostrar_de_novo(ui: &mut Ui) {
    if let Ok(mut v) = VISTO.lock() {
        *v = None;
    }
    mostrar(ui);
}

// O risco de agora e se a proposta confere
fn avaliar(p: &Proposta) -> Result<String, String> {
    if let Some(e) = &p.erro {
        return Err(e.clone());
    }
    let estado = crate::compartilhado::conexao::ultimo().unwrap_or_default();
    ferramentas::conferir(&estado, &p.mudancas)?;
    // Já aplicada ou sem efeito agora (fechar o que já está fechado...)
    crate::modulos::mudancas::precondicao::lote_aplicavel(&estado, &p.mudancas)?;
    let (nivel, _) = crate::modulos::mudancas::risco::risco_do_lote(&estado, &p.mudancas);
    Ok(nivel.nome().to_string())
}
// #endregion

// #region Montagem
// A proposta escolhida na lista
fn escolhida(ui: &Ui) -> Option<Proposta> {
    let t = FrmMcp::components(ui)?;
    let i = usize::try_from(t.lstPropostas.item_index(ui)).ok()?;
    fila().into_iter().nth(i)
}

// Marca de risco
fn marca(risco: &str) -> &'static str {
    match risco {
        "CRÍTICO" => "▲▲",
        "ALTO" => "▲",
        "MÉDIO" => "●",
        _ => "○",
    }
}

// Redesenha a tela (só quando a fila ou o registro mudaram)
pub fn mostrar(ui: &mut Ui) {
    let Some(t) = FrmMcp::components(ui) else {
        return;
    };
    let ligado = arquivos::ligado();
    let props = fila();
    let chave = (props.iter().map(|p| format!("{}:{}", p.id, p.ordem)).collect::<Vec<_>>(), arquivos::tamanho_auditoria(), ligado);
    let mudou = VISTO.lock().map(|mut v| {
        let m = v.as_ref() != Some(&chave);
        *v = Some(chave.clone());
        m
    }).unwrap_or(true);
    if !mudou {
        return;
    }
    let auditoria = arquivos::ultimas(40);
    let simulacao = crate::compartilhado::conexao::simulacao_ativa();
    // Banner e estado
    if ligado {
        t.bnrMcp.set_style(ui, crate::generated::BannerStyle::Warning);
        t.bnrMcp.set_title(ui, "Assistente liberado");
        t.bnrMcp.set_text(ui, "Um assistente de IA conectado pode LER o firewall, USB, SSH, bloqueios e o Vigia. Mudanças só como proposta, que você revisa aqui.");
    } else {
        t.bnrMcp.set_style(ui, crate::generated::BannerStyle::Default);
        t.bnrMcp.set_title(ui, "Assistente desligado");
        t.bnrMcp.set_text(ui, "Nenhum assistente consegue ler o Muralha. Ligue o interruptor abaixo se quiser usar um.");
    }
    t.lblMcpEstado.set_text(
        ui,
        if ligado {
            "Ligado: as chamadas são respondidas e anotadas no registro ao lado. Desligue a qualquer momento."
        } else {
            "Desligado (padrão): toda chamada é recusada e anotada no registro."
        },
    );
    t.mdMcpComo.set_text(ui, como_conectar(simulacao));
    // Fila
    let linhas: Vec<String> = props.iter().map(linha).collect();
    let antes = t.lstPropostas.item_index(ui);
    t.lstPropostas.set_items(ui, &linhas);
    t.lstPropostas.set_item_index(ui, if antes >= 0 && (antes as usize) < linhas.len() { antes } else { -1 });
    t.lblPropostas.set_text(
        ui,
        if !ligado { "Desligado: a fila não é lida.".to_string() } else if props.is_empty() { "Nenhuma proposta esperando.".to_string() } else { format!("{} esperando você.", plural(props.len(), "proposta", "propostas")) },
    );
    // Registro
    t.mdAuditoria.set_text(ui, texto_auditoria(&auditoria));
    mostrar_proposta(ui);
}

// O detalhe da proposta escolhida
fn mostrar_proposta(ui: &mut Ui) {
    let Some(t) = FrmMcp::components(ui) else {
        return;
    };
    let p = escolhida(ui);
    let valida = p.as_ref().map(avaliar);
    t.btnRevisar.set_enabled(ui, matches!(valida, Some(Ok(_))));
    t.btnRecusar.set_enabled(ui, p.is_some());
    // Dicas que explicam o estado dos botões
    t.btnRevisar.set_hint(ui, match &valida {
        Some(Ok(_)) => "Abre a confirmação com o texto exato e o risco",
        Some(Err(_)) => "Proposta inválida: só dá para recusar",
        None => "Escolha uma proposta da lista primeiro",
    });
    t.btnRecusar.set_hint(ui, if p.is_some() { "Tira a proposta da fila sem aplicar nada" } else { "Escolha uma proposta da lista primeiro" });
    let texto = match p {
        Some(p) if matches!(valida, Some(Err(_))) => format!(
            "### ⚠ Proposta inválida\n\n{}\n\nEla não pode ser aplicada. Pode ter sido escrita por fora do Muralha na pasta da fila, ou o estado mudou. **Recuse.**\n\nArquivo: `{}.json`",
            md(&valida.and_then(|v| v.err()).unwrap_or_default()),
            p.id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect::<String>()
        ),
        None if fila().is_empty() => "Quando o assistente propuser uma mudança, ela aparece aqui. **Nada é aplicado sem você**: \"Revisar e aplicar…\" abre a mesma confirmação das outras telas, com o texto exato e o risco; se o sistema pedir, a senha vai na janela dele.".to_string(),
        None => "Escolha uma proposta da lista.".to_string(),
        Some(p) => {
            let r = valida.and_then(|v| v.ok()).unwrap_or_default();
            let mut s = format!("### {}\n\n**Risco calculado pelo Muralha agora:** {} {}  \n**Quando:** {}\n\n", md(&titulo(&p)), marca(&r), r, md(&p.quando));
            s += "**O que muda (texto do Muralha):**\n\n";
            for m in &p.mudancas {
                s += &format!("- {}\n", md(&m.descricao()));
            }
            s += "\n**Motivo escrito pelo assistente** (texto de fora, não é do Muralha; desconfie de pedidos de pressa ou de senha):\n\n";
            for l in p.motivo.lines() {
                s += &format!("> {}\n", md(l));
            }
            s += "\n_O risco é recalculado no estado de agora quando você clicar em \"Revisar e aplicar…\"._";
            s
        }
    };
    t.mdProposta.set_text(ui, texto);
}

// Como configurar o cliente MCP (só stdio; o binário instalado)
fn como_conectar(simulacao: bool) -> String {
    let env = if simulacao { ",\n      \"env\": { \"MURALHA_SIMULACAO\": \"1\" }" } else { "" };
    format!(
        "No seu cliente MCP (Claude Desktop, Claude Code, etc.), adicione:\n\n```json\n{{\n  \"mcpServers\": {{\n    \"muralha\": {{\n      \"command\": \"muralha\",\n      \"args\": [\"--mcp\"]{env}\n    }}\n  }}\n}}\n```\n\nSó **stdio**: o servidor do assistente não abre porta nenhuma. Ferramentas: estado do firewall, USB e histórico de USB, SSH e sessões, conexões bloqueadas, relatório do Vigia, histórico de mudanças e **propor_mudanca** (só propõe)."
    )
}

// As últimas chamadas, da mais nova à mais velha
fn texto_auditoria(v: &[arquivos::Entrada]) -> String {
    if v.is_empty() {
        return format!("Nenhuma chamada ainda.\n\nArquivo: `{}`", arquivos::arquivo_auditoria().display());
    }
    let mut s = String::from("| Quando | Ferramenta | Resultado |\n|---|---|---|\n");
    for e in v {
        // "29/12/2026 05:32:28" → "29/12 05:32:28" (cabe numa linha)
        let quando = match e.quando.split_once(' ') {
            Some((data, hora)) => format!("{} {hora}", data.get(..5).unwrap_or(data)),
            None => e.quando.clone(),
        };
        let ferramenta: String = e.ferramenta.chars().filter(|c| !matches!(c, '`' | '|')).collect();
        s += &format!("| {} | `{}` | {} |\n", md(&quando), ferramenta, md(&e.resultado).replace('|', "\\|"));
    }
    s += &format!("\nArquivo (só acrescenta): `{}`", arquivos::arquivo_auditoria().display());
    s
}
// #endregion
