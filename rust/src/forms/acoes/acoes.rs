//! Tela de Ações: abrir/fechar porta ou serviço, mover interface ou origem, modo pânico,
//! recarregar e o registro de bloqueios. Nada é aplicado aqui: tudo vira um lote que passa
//! pela confirmação.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::{confirmacao, conexao};
use crate::generated::FrmAcoes;
use crate::modulos::firewall::modelo::{Camada, Estado, Porta};
use crate::modulos::mudancas::mudanca::{Mudanca, nome_log};
use crate::modulos::mudancas::validacao::{
    ler_interface, ler_porta, ler_servico, ler_source, ler_zona,
};

thread_local! {
    // Ligado no clique em Revisar: o on_change adiado do campo não apaga o erro
    static REVISANDO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// #region Estado
/// As ações do seletor, na ordem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    AbrirPorta,
    FecharPorta,
    LiberarServico,
    TirarServico,
    MoverInterface,
    MoverOrigem,
}

impl Acao {
    // A ação pelo índice do seletor
    pub fn do_indice(i: i64) -> Acao {
        match i {
            1 => Acao::FecharPorta,
            2 => Acao::LiberarServico,
            3 => Acao::TirarServico,
            4 => Acao::MoverInterface,
            5 => Acao::MoverOrigem,
            _ => Acao::AbrirPorta,
        }
    }
}

/// Opção do combo de zona que tira a origem de qualquer zona.
const SEM_ZONA: &str = "(nenhuma — tirar da zona)";

/// A tela não guarda estado próprio.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmAcoes {
    // #region Formulário
    // Troca a ação: rótulos, opções e a dica
    pub fn segAcao_change(&mut self, ui: &mut Ui, _sender: crate::generated::SegmentedControl, _value: i64) {
        self.lblErroAcao.set_text(ui, "");
        self.cmbItem.set_value(ui, "");
        self.cmbItem.set_item_index(ui, -1);
        if let Some(estado) = conexao::ultimo() {
            montar_campos(ui, &estado);
        }
    }

    // Troca a zona: as opções de "fechar"/"tirar" dependem dela
    pub fn cmbZona_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox) {
        let acao = Acao::do_indice(self.segAcao.item_index(ui));
        if matches!(acao, Acao::FecharPorta | Acao::TirarServico | Acao::LiberarServico)
            && let Some(estado) = conexao::ultimo()
        {
            preencher_itens(ui, &estado, acao);
        }
    }

    // Digitou: some o erro antigo
    pub fn cmbItem_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox) {
        // A mudança que vem do próprio clique em Revisar não apaga o erro recém-mostrado
        if REVISANDO.with(|r| r.replace(false)) {
            return;
        }
        self.lblErroAcao.set_text(ui, "");
    }

    // Valida e abre a confirmação
    pub fn btnRevisar_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        // O foco sai do campo: o texto digitado (sem Enter) é aceito antes de ler
        self.lblErroAcao.set_text(ui, "");
        REVISANDO.with(|r| r.set(true));
        ui.set_focus(aylis::prelude::handles::Handle::id(&sender));
        let Some(estado) = conexao::ultimo() else {
            self.lblErroAcao.set_text(ui, "✖ O firewall ainda não foi lido. Clique em Atualizar.");
            return;
        };
        match montar_mudanca(ui, &estado) {
            Ok(m) => {
                // "Agora e permanente" age só na camada onde o item existe (como a confirmação faz)
                let m = crate::modulos::mudancas::precondicao::ajustar_camadas(&estado, vec![m]).remove(0);
                // "Nada a fazer" (já está assim) aparece aqui, no formulário
                if let Err(erro) = crate::modulos::mudancas::precondicao::lote_aplicavel(&estado, std::slice::from_ref(&m)) {
                    self.lblErroAcao.set_text(ui, format!("✖ {erro}"));
                    return;
                }
                self.lblErroAcao.set_text(ui, "");
                let titulo = m.descricao();
                confirmacao::pedir(ui, &titulo, vec![m], None);
            }
            Err(erro) => self.lblErroAcao.set_text(ui, format!("✖ {erro}")),
        }
    }
    // #endregion

    // #region Ações rápidas
    // Liga ou desliga o modo pânico (pela confirmação)
    pub fn btnPanico_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let ligar = !conexao::ultimo().is_some_and(|e| e.panico);
        let m = Mudanca::Panico { ligar };
        let titulo = if ligar { "Ligar o modo pânico" } else { "Desligar o modo pânico" };
        confirmacao::pedir(ui, titulo, vec![m], None);
    }

    // Recarrega o firewall (pela confirmação)
    pub fn btnRecarregar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        confirmacao::pedir(ui, "Recarregar o firewall", vec![Mudanca::Recarregar], None);
    }

    // Muda o LogDenied (pela confirmação)
    pub fn btnLog_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(estado) = conexao::ultimo() else {
            return;
        };
        let para = self.cmbLog.value(ui);
        if para.is_empty() || para == estado.log_negados {
            crate::compartilhado::avisos::erro(
                ui,
                "Nada a fazer",
                &format!("O registro já está em \"{}\". Escolha outro valor antes de aplicar.", nome_log(&estado.log_negados)),
            );
            return;
        }
        let m = Mudanca::LogNegados {
            de: estado.log_negados.clone(),
            para,
        };
        confirmacao::pedir(ui, "Mudar o registro de bloqueios", vec![m], None);
    }
    // #endregion

    // A seção apareceu: desenha com o último estado lido
    pub fn frmAcoes_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(estado) = conexao::ultimo() {
            mostrar(ui, &estado);
        }
    }
}

// #region Montagem
// Redesenha com o estado novo (mantém a ação e a zona escolhidas)
pub fn mostrar(ui: &mut Ui, estado: &Estado) {
    let Some(t) = FrmAcoes::components(ui) else {
        return;
    };
    montar_campos(ui, estado);
    if estado.panico {
        t.btnPanico.set_text(ui, "Desligar modo pânico");
        t.btnPanico.set_style(ui, crate::generated::ButtonStyle::Default);
        t.lblPanico.set_text(ui, "LIGADO: toda a rede está cortada. Desligue quando o perigo passar.");
    } else {
        t.btnPanico.set_text(ui, "Ligar modo pânico");
        t.btnPanico.set_style(ui, crate::generated::ButtonStyle::Danger);
        t.lblPanico.set_text(ui, "Corta toda a rede na hora, de entrada e de saída. Use se achar que o PC está sendo atacado.");
    }
    t.cmbLog.set_value(ui, estado.log_negados.clone());
    t.lblLog.set_text(
        ui,
        format!("Hoje: {}. Anota no registro do sistema (journal) o que o firewall bloqueia (veja em Bloqueios).", nome_log(&estado.log_negados)),
    );
}

// Rótulos, opções e dica conforme a ação
fn montar_campos(ui: &mut Ui, estado: &Estado) {
    let Some(t) = FrmAcoes::components(ui) else {
        return;
    };
    let acao = Acao::do_indice(t.segAcao.item_index(ui));
    let zona_antes = t.cmbZona.value(ui);
    let mut zonas: Vec<String> = estado.zonas.iter().map(|z| z.nome.clone()).collect();
    if acao == Acao::MoverOrigem {
        zonas.push(SEM_ZONA.into());
    }
    t.cmbZona.set_items(ui, &zonas);
    t.cmbZona.set_values(ui, "");
    // Sem escolha anterior, abrir porta começa pela rede de casa (o caminho mais seguro)
    let casa = crate::modulos::saude::exposicao::zona_de_casa(estado).map(|z| z.nome.clone());
    let escolhida = if zonas.contains(&zona_antes) {
        zona_antes
    } else if acao == Acao::AbrirPorta && let Some(c) = casa {
        c
    } else {
        estado.zona_padrao.clone()
    };
    t.cmbZona.set_value(ui, escolhida);
    let movendo = matches!(acao, Acao::MoverInterface | Acao::MoverOrigem);
    t.cmbZona.set_label(ui, if movendo { "Para a zona" } else { "Zona" });
    t.cmbProtocolo.set_visible(ui, acao == Acao::AbrirPorta);
    let (rotulo, livre, exemplo) = match acao {
        Acao::AbrirPorta => ("Porta ou faixa", true, "8080 ou 3000-3010"),
        Acao::FecharPorta => ("Porta aberta", true, "escolha ou digite a porta"),
        Acao::LiberarServico => ("Serviço", true, "escolha ou digite o serviço"),
        Acao::TirarServico => ("Serviço liberado", true, "escolha ou digite o serviço"),
        Acao::MoverInterface => ("Interface", true, "escolha ou digite a interface"),
        Acao::MoverOrigem => ("Origem (endereço ou rede)", true, "192.168.50.0/24"),
    };
    t.cmbItem.set_label(ui, rotulo);
    t.cmbItem.set_free_text(ui, livre);
    t.cmbItem.set_placeholder(ui, exemplo);
    preencher_itens(ui, estado, acao);
    t.mdDica.set_text(ui, dica(acao));
}

// As opções do campo de item
fn preencher_itens(ui: &mut Ui, estado: &Estado, acao: Acao) {
    let Some(t) = FrmAcoes::components(ui) else {
        return;
    };
    let zona = estado.zona(&t.cmbZona.value(ui));
    let itens: Vec<String> = match acao {
        Acao::AbrirPorta => ["8080", "3000", "5173", "8000", "5432"].iter().map(|s| s.to_string()).collect(),
        Acao::FecharPorta => {
            let mut v: Vec<String> = zona
                .map(|z| z.runtime.portas.iter().chain(&z.permanente.portas).map(Porta::texto).collect())
                .unwrap_or_default();
            v.dedup();
            v
        }
        Acao::LiberarServico => estado
            .servicos_conhecidos
            .iter()
            .filter(|s| !zona.is_some_and(|z| z.runtime.servicos.contains(s)))
            .cloned()
            .collect(),
        Acao::TirarServico => {
            let mut v: Vec<String> = zona
                .map(|z| z.runtime.servicos.iter().chain(&z.permanente.servicos).cloned().collect())
                .unwrap_or_default();
            v.sort();
            v.dedup();
            v
        }
        Acao::MoverInterface => interfaces_conhecidas(estado),
        Acao::MoverOrigem => estado.zonas.iter().flat_map(|z| z.runtime.sources.clone()).collect(),
    };
    let antes = t.cmbItem.value(ui);
    t.cmbItem.set_items(ui, &itens);
    t.cmbItem.set_values(ui, "");
    if itens.contains(&antes) || (t.cmbItem.free_text(ui) && !antes.is_empty()) {
        t.cmbItem.set_value(ui, antes);
    } else {
        t.cmbItem.set_item_index(ui, -1);
    }
}

// As interfaces das zonas e as do sistema (/sys/class/net), sem a lo
fn interfaces_conhecidas(estado: &Estado) -> Vec<String> {
    let mut v: Vec<String> = estado.zonas.iter().flat_map(|z| z.runtime.interfaces.clone()).collect();
    if let Ok(pasta) = std::fs::read_dir("/sys/class/net") {
        for e in pasta.flatten() {
            let nome = e.file_name().to_string_lossy().to_string();
            if nome != "lo" && !v.contains(&nome) && ler_interface(&nome).is_ok() {
                v.push(nome);
            }
        }
    }
    v
}
// #endregion

// #region Validação
// A mudança pedida, validada (erro em português simples)
pub fn montar_mudanca(ui: &mut Ui, estado: &Estado) -> Result<Mudanca, String> {
    let t = FrmAcoes::components(ui).ok_or("tela fechada")?;
    let acao = Acao::do_indice(t.segAcao.item_index(ui));
    let camada = match t.segCamada.item_index(ui) {
        0 => Camada::Runtime,
        1 => Camada::Permanente,
        _ => Camada::Ambas,
    };
    let zona_texto = t.cmbZona.value(ui);
    let item: String = t.cmbItem.value(ui).trim().chars().take(64).collect();
    if item.is_empty() && t.cmbItem.items(ui).is_empty() && !t.cmbItem.free_text(ui) {
        return Err("Não há nada para escolher nesta zona (a lista está vazia).".into());
    }
    if item.is_empty() && !t.cmbItem.free_text(ui) {
        return Err(format!(
            "Escolha uma opção da lista em \"{}\" (o texto digitado precisa ser um item da lista).",
            t.cmbItem.label(ui)
        ));
    }
    if item.is_empty() {
        return Err(format!("Preencha o campo \"{}\".", t.cmbItem.label(ui)));
    }
    let zona = |z: &str| ler_zona(estado, z);
    Ok(match acao {
        Acao::AbrirPorta => {
            // "22/tcp" também vale: o protocolo digitado ganha do seletor
            let proto_sel = t.cmbProtocolo.value(ui);
            let (p, proto) = item.split_once('/').unwrap_or((item.as_str(), proto_sel.as_str()));
            Mudanca::AbrirPorta {
                zona: zona(&zona_texto)?,
                porta: ler_porta(p, proto)?,
                camada,
            }
        }
        Acao::FecharPorta => {
            // Sem protocolo digitado, vale o TCP
            let (p, proto) = item.split_once('/').unwrap_or((item.as_str(), "tcp"));
            let nome = zona(&zona_texto)?;
            let porta = ler_porta(p, proto)?;
            let tem = estado.zona(&nome).is_some_and(|z| {
                z.runtime.portas.contains(&porta) || z.permanente.portas.contains(&porta)
            });
            let faixa = estado.zona(&nome).and_then(|z| {
                z.runtime
                    .portas
                    .iter()
                    .find(|p| crate::modulos::presets::presets::cobre(p, &porta))
                    .map(|p| p.texto())
            });
            if !tem && let Some(faixa) = faixa {
                return Err(format!(
                    "A porta {} ESTÁ aberta na zona {nome}, mas pela faixa {faixa}. O firewall não fecha só um pedaço da faixa: para fechá-la, feche a faixa {faixa} inteira (e reabra o que ainda precisar).",
                    porta.texto()
                ));
            }
            if !tem {
                return Err(format!("A zona {nome} não tem a porta {} liberada; não há o que fechar.", porta.texto()));
            }
            Mudanca::FecharPorta {
                zona: nome,
                porta,
                camada,
            }
        }
        Acao::LiberarServico => Mudanca::AbrirServico {
            zona: zona(&zona_texto)?,
            servico: ler_servico(estado, &item)?,
            camada,
        },
        Acao::TirarServico => {
            let nome = zona(&zona_texto)?;
            let servico = ler_servico(estado, &item.to_lowercase())?;
            let tem = estado.zona(&nome).is_some_and(|z| {
                z.runtime.servicos.contains(&servico) || z.permanente.servicos.contains(&servico)
            });
            if !tem {
                return Err(format!("A zona {nome} não libera o serviço {servico}; não há o que tirar."));
            }
            Mudanca::FecharServico {
                zona: nome,
                servico,
                camada,
            }
        }
        Acao::MoverInterface => {
            let interface = ler_interface(&item)?;
            if !interfaces_conhecidas(estado).contains(&interface) {
                return Err(format!("Não existe a interface {interface} neste PC. Escolha uma da lista."));
            }
            let para = zona(&zona_texto)?;
            // Interface sem zona própria segue a zona padrão: "de" vazio (o desfazer volta a seguir a padrão)
            let de = estado.zona_da_interface(&interface).unwrap_or("").to_string();
            if de == para {
                return Err(format!("A interface {interface} já está na zona {para}."));
            }
            Mudanca::MoverInterface {
                interface,
                de,
                para,
                camada,
            }
        }
        Acao::MoverOrigem => {
            let source = ler_source(&item)?;
            let para = if zona_texto == SEM_ZONA { String::new() } else { zona(&zona_texto)? };
            let de = estado.zona_da_source(&source).unwrap_or("").to_string();
            if de == para {
                return Err(if para.is_empty() {
                    format!("A origem {source} não está em nenhuma zona.")
                } else {
                    format!("A origem {source} já está na zona {para}.")
                });
            }
            Mudanca::MoverSource {
                source,
                de,
                para,
                camada,
            }
        }
    })
}
// #endregion

// #region Dicas
// A explicação da ação, em linguagem leiga
fn dica(acao: Acao) -> &'static str {
    match acao {
        Acao::AbrirPorta => "**Abrir porta** deixa programas de outros aparelhos se conectarem a um programa deste PC naquela porta.\n\n- Numa zona da **internet** (a zona padrão, em geral), qualquer pessoa de fora pode tentar. Evite.\n- Na zona da **rede de casa**, só os aparelhos do seu wifi.\n- **Agora** vale até reiniciar; **permanente** vale depois de recarregar; o normal é **os dois**.",
        Acao::FecharPorta => "**Fechar porta** tira a liberação. O programa continua rodando, mas ninguém de fora alcança mais.",
        Acao::LiberarServico => "Um **serviço** é um pacote de portas com nome (ex.: `ssh` = 22/tcp). Liberar na zona da rede de casa é bem mais seguro que na da internet.",
        Acao::TirarServico => "**Tirar serviço** fecha as portas daquele serviço nesta zona.",
        Acao::MoverInterface => "Cada **interface** (wifi, cabo, ponte de rede do Docker, a \"bridge\") segue as regras de uma zona. Mover o wifi para uma zona mais aberta abre o PC para a rede onde ele estiver — inclusive wifi público.\n\nInterfaces do NetworkManager guardam a zona na conexão: o permanente pode precisar ser ajustado lá.",
        Acao::MoverOrigem => "Uma **origem** é um endereço ou rede (ex.: `192.168.50.0/24`, a rede de casa). Os aparelhos com esse endereço seguem a zona escolhida, mesmo chegando pelo wifi. É assim que a rede de casa ganha regras próprias.",
    }
}
// #endregion
