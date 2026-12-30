//! Tela de Proteção: a nota geral do PC, o que melhorar (com ação de 1 clique pela
//! confirmação comum), o estado do sistema, os programas esperando conexão e as
//! atualizações (só leitura).

#[allow(unused_imports)]
use aylis::prelude::handles::Handle;
use aylis::prelude::*;

use crate::compartilhado::texto::{marca, md};
use crate::compartilhado::{avisos, conexao, confirmacao};
use crate::generated::{BannerStyle, FrmProtecao};
use crate::modulos::firewall::modelo::Estado;
use crate::modulos::protecao::nota::{Item, avaliar};
use crate::modulos::saude::exposicao::Nivel;

// #region Estado
/// A tela não guarda estado próprio: recalcula do último estado.
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmProtecao {
    // A seção apareceu: desenha com o último estado lido
    pub fn frmProtecao_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(estado) = conexao::ultimo() {
            mostrar(ui, &estado);
        }
    }

    // Mostra o item escolhido
    pub fn lstItens_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox, _value: String) {
        if let Some(estado) = conexao::ultimo() {
            mostrar_item(ui, &avaliar(&estado).1);
        }
    }

    // A ação de 1 clique do item (pela confirmação)
    pub fn btnFazerItem_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(estado) = conexao::ultimo() else {
            return;
        };
        let itens = avaliar(&estado).1;
        if let Some(Item { acao: Some((rotulo, lote)), .. }) = escolhido(ui, &itens).cloned() {
            confirmacao::pedir(ui, &rotulo, lote, None);
        }
    }

    // Lista as atualizações pelo PackageKit (só leitura, em segundo plano)
    pub fn btnVerAtualizacoes_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        sender.set_enabled(ui, false);
        self.lblAtualizacoes.set_text(ui, "Perguntando ao sistema… (a primeira vez pode levar um minuto)");
        ui.background(self.form.id(), contar_atualizacoes, move |ui, r| {
            sender.set_enabled(ui, true);
            if let Ok(n) = &r {
                crate::modulos::protecao::nota::ATUALIZACOES.store(*n as i64, std::sync::atomic::Ordering::Relaxed);
            }
            if let Some(estado) = conexao::ultimo() {
                mostrar(ui, &estado);
            }
            if let Some(t) = FrmProtecao::components(ui) {
                t.lblAtualizacoes.set_text(
                    ui,
                    match r {
                        Ok(0) => "✓ Tudo em dia: nenhuma atualização pendente.".to_string(),
                        Ok(1) => "▲ 1 atualização pendente. Instale pelo Software.".to_string(),
                        Ok(n) => format!("▲ {n} atualizações pendentes. Instale pelo Software: elas corrigem falhas de segurança."),
                        Err(e) => format!("✖ {e}"),
                    },
                );
            }
        });
    }

    // Abre o GNOME Software na página de atualizações (o app não instala nada)
    pub fn btnAbrirSoftware_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if conexao::simulacao_ativa() {
            avisos::sucesso(ui, "Simulação", "No modo real, isto abre o GNOME Software nas atualizações.");
            return;
        }
        if let Err(e) = std::process::Command::new("gnome-software").arg("--mode=updates").spawn() {
            avisos::erro(ui, "Não abriu o Software", &e.to_string());
        }
    }
}
// #endregion

// #region Atualizações
// `pkcon get-updates` com argumentos fixos; conta as linhas de pacote
fn contar_atualizacoes() -> Result<usize, String> {
    if conexao::simulacao_ativa() {
        std::thread::sleep(std::time::Duration::from_millis(400));
        return Ok(7);
    }
    let saida = std::process::Command::new("pkcon")
        .args(["get-updates", "--plain", "--noninteractive"])
        .output()
        .map_err(|e| format!("Não consegui perguntar ao PackageKit: {e}"))?;
    let texto = String::from_utf8_lossy(&saida.stdout);
    if texto.contains("There are no updates") {
        return Ok(0);
    }
    Ok(texto
        .lines()
        .filter(|l| {
            let l = l.trim_start();
            ["Security", "Bug fix", "Enhancement", "Normal", "Important", "Low"].iter().any(|t| l.starts_with(t))
        })
        .count())
}
// #endregion

// #region Montagem
// O item escolhido na lista
fn escolhido<'a>(ui: &Ui, itens: &'a [Item]) -> Option<&'a Item> {
    let t = FrmProtecao::components(ui)?;
    usize::try_from(t.lstItens.item_index(ui)).ok().and_then(|i| itens.get(i))
}

// Sim / não / desconhecido
fn talvez(v: Option<bool>, sim: &str, nao: &str) -> String {
    match v {
        Some(true) => format!("✓ {sim}"),
        Some(false) => format!("✖ {nao}"),
        None => "– não deu para saber".into(),
    }
}

// Redesenha a tela inteira
pub fn mostrar(ui: &mut Ui, estado: &Estado) {
    let Some(t) = FrmProtecao::components(ui) else {
        return;
    };
    let (nota, itens) = avaliar(estado);
    let graves = itens.iter().filter(|i| matches!(i.nivel, Nivel::Critico | Nivel::Alto)).count();
    let medios = itens.iter().filter(|i| i.nivel == Nivel::Medio).count();
    let p = &estado.protecao;
    let de_fora = p.escutando.iter().filter(|e| !e.so_local).count();
    t.kpiNota.set_value(ui, nota as f64);
    t.kpiGraves.set_value(ui, graves as f64);
    t.kpiMedios.set_value(ui, medios as f64);
    t.kpiEscutando.set_value(ui, de_fora as f64);
    let criticos = itens.iter().any(|i| i.nivel == Nivel::Critico);
    let (titulo, texto, estilo) = match nota {
        _ if estado.panico => ("Modo pânico ligado", "O PC está sem rede de propósito. Desligue no primeiro item quando o perigo passar.", BannerStyle::Danger),
        _ if criticos => ("Perigo", "Há um ponto CRÍTICO: comece pelo primeiro da lista.", BannerStyle::Danger),
        _ if graves == 0 && nota < 90 => ("Quase lá", "Nada grave, mas alguns pontos merecem atenção. Os de cima são os mais importantes.", BannerStyle::Warning),
        90.. => ("Bem protegido", "Nada grave. Veja abaixo os detalhes que ainda dá para melhorar.", BannerStyle::Success),
        70..=89 => ("Quase lá", "Alguns pontos merecem atenção. Os de cima são os mais importantes.", BannerStyle::Warning),
        _ => ("Precisa de atenção", "Há pontos graves. Comece pelo primeiro da lista.", BannerStyle::Danger),
    };
    t.bnrProtecao.set_title(ui, format!("{titulo} — nota {nota}"));
    t.bnrProtecao.set_text(ui, texto);
    t.bnrProtecao.set_style(ui, estilo);

    // A lista de itens
    let antes = t.lstItens.item_index(ui);
    let linhas: Vec<String> = itens.iter().map(|i| format!("{} {} · {}", marca(i.nivel), i.nivel.nome(), i.titulo)).collect();
    // Se a lista mudou, volta ao primeiro (o mais grave)
    let mudou = t.lstItens.items(ui) != linhas;
    t.lstItens.set_items(ui, &linhas);
    let i = if linhas.is_empty() { -1 } else if !mudou && antes >= 0 && (antes as usize) < linhas.len() { antes } else { 0 };
    t.lstItens.set_item_index(ui, i);
    mostrar_item(ui, &itens);

    // O sistema
    let espera = match p.espera_tela {
        Some(0) => "nunca".to_string(),
        Some(s) if s % 60 == 0 => format!("{} min sem uso", s / 60),
        Some(s) => format!("{s} s sem uso"),
        None => "não deu para saber".into(),
    };
    t.mdSistema.set_text(
        ui,
        format!(
            "- **SELinux:** {}\n- **Secure Boot:** {}\n- **Disco:** {}\n- **Bloqueio de tela:** {} (apaga com {espera})\n- **SSH:** {}\n- **USB:** {}\n",
            talvez(p.selinux, "barrando (enforcing)", "não barra (permissivo/desligado)"),
            talvez(p.secure_boot, "ligado", "desligado"),
            talvez(p.disco_cripto, "criptografado", "SEM criptografia"),
            talvez(p.bloqueio_tela, "ligado", "desligado"),
            if estado.ssh.ativo { "● ligado (MÉDIO: veja \"O que melhorar\")" } else { "✓ desligado" },
            if estado.usb.disponivel { "✓ controlado pelo USBGuard" } else { "– sem controle (USBGuard não instalado)" },
        ),
    );

    // Programas esperando conexão
    let mut esc = String::new();
    for e in &p.escutando {
        esc += &format!(
            "- `{}/{}` — {} · {}\n",
            e.porta,
            e.protocolo,
            md(&e.processo),
            if e.so_local {
                "– só deste PC"
            } else if estado.panico {
                "– cortado pelo modo pânico"
            } else if crate::modulos::protecao::nota::internet_alcanca(estado, e.porta, &e.protocolo) {
                "▲ a INTERNET alcança"
            } else {
                "aceita da rede (o firewall decide quem chega)"
            }
        );
    }
    if esc.is_empty() {
        esc = "Nenhum programa esperando conexão.".into();
    }
    t.mdEscutando.set_text(ui, esc);
}

// O detalhe e o botão do item escolhido
fn mostrar_item(ui: &mut Ui, itens: &[Item]) {
    let Some(t) = FrmProtecao::components(ui) else {
        return;
    };
    match escolhido(ui, itens) {
        Some(i) => {
            t.mdItem.set_text(ui, format!("### {}\n\n{}", md(&i.titulo), i.texto));
            match &i.acao {
                Some((rotulo, _)) => {
                    t.btnFazerItem.set_enabled(ui, true);
                    t.btnFazerItem.set_text(ui, rotulo.as_str());
                    t.btnFazerItem.set_hint(ui, "Abre a confirmação com o texto exato e o risco");
                    t.lblItemDica.set_text(ui, "Abre a confirmação com o texto exato e o risco; tem desfazer no Histórico.");
                }
                None => {
                    t.btnFazerItem.set_enabled(ui, false);
                    t.btnFazerItem.set_text(ui, "Fazer agora");
                    t.btnFazerItem.set_hint(ui, "Este ponto não tem ação automática: siga a explicação ao lado");
                    t.lblItemDica.set_text(ui, "Este ponto não tem ação automática segura: siga a explicação acima.");
                }
            }
        }
        None => {
            t.mdItem.set_text(ui, "✓ Nada a melhorar agora.");
            t.btnFazerItem.set_enabled(ui, false);
            t.lblItemDica.set_text(ui, "");
        }
    }
}
// #endregion
