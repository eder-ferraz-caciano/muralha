//! Tela de SSH: o servidor de acesso remoto ao terminal. Mostra o estado real (systemd,
//! porta 22, chave), quem o firewall deixa chegar nele, liga/desliga pela confirmação comum
//! e sugere o endurecimento em linguagem leiga.

#[allow(unused_imports)]
use aylis::prelude::*;
use crate::modulos::saude::exposicao::Nivel;

use crate::compartilhado::{avisos, conexao, confirmacao};
use crate::generated::FrmSsh;
use crate::modulos::firewall::modelo::{Estado, Porta, Zona};
use crate::modulos::mudancas::mudanca::Mudanca;
use crate::modulos::saude::exposicao::{zona_de_casa, zonas_da_internet};

// #region Estado
/// A tela não guarda estado próprio: lê o último estado.
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmSsh {
    // A seção apareceu: desenha com o último estado lido
    pub fn frmSsh_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(estado) = conexao::ultimo() {
            mostrar(ui, &estado);
        }
    }

    // O preset "SSH só pela rede de casa"
    pub fn btnSshCasa_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(estado) = conexao::ultimo() else {
            return;
        };
        match crate::modulos::presets::presets::montar("ssh-so-casa", &estado, "") {
            Ok(lote) if lote.is_empty() => avisos::sucesso(ui, "Já está assim", "O SSH já está liberado só para a rede de casa."),
            Ok(lote) => confirmacao::pedir(ui, "SSH só pela rede de casa", lote, None),
            Err(erro) => avisos::erro(ui, "Não deu para montar", &erro),
        }
    }

    // Tira o SSH do início do PC sem ligá-lo agora (pela confirmação)
    pub fn btnSshBoot_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(estado) = conexao::ultimo() else {
            return;
        };
        let de = estado.ssh.alvo();
        let m = Mudanca::SshDefinir { de, para: crate::modulos::ssh::modelo::AlvoSsh { ativo: de.ativo, no_boot: false } };
        confirmacao::pedir(ui, &m.descricao(), vec![m], None);
    }

    // Liga ou desliga o servidor (pela confirmação)
    pub fn btnSshLigar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(estado) = conexao::ultimo() else {
            return;
        };
        // Parte do estado real: a caixa só decide se o boot acompanha a mudança
        let de = estado.ssh.alvo();
        let ativo = !de.ativo;
        let no_boot = if self.chkSshBoot.checked(ui) { ativo } else { de.no_boot };
        let m = Mudanca::SshDefinir {
            de,
            para: crate::modulos::ssh::modelo::AlvoSsh { ativo, no_boot },
        };
        confirmacao::pedir(ui, &m.descricao(), vec![m], None);
    }
}
// #endregion

// #region Montagem
// A zona libera a porta 22? (serviço ssh, porta/faixa ou alvo ACCEPT)
fn libera_ssh(z: &Zona) -> bool {
    z.runtime.servicos.iter().any(|s| s == "ssh")
        || z.runtime
            .portas
            .iter()
            .any(|p| crate::modulos::presets::presets::cobre(p, &Porta::nova("22", "tcp")))
        || z.runtime.target.eq_ignore_ascii_case("ACCEPT")
}

// Redesenha a tela com o estado
pub fn mostrar(ui: &mut Ui, estado: &Estado) {
    let Some(t) = FrmSsh::components(ui) else {
        return;
    };
    let s = &estado.ssh;
    // A caixa é uma opção da próxima ação: marcada quando o SSH está ligado e liga ao iniciar,
    // para que "Desligar" também o tire do início do PC (o caminho seguro é o padrão)
    t.chkSshBoot.set_checked(ui, s.ativo && s.no_boot);
    t.btnSshBoot.set_visible(ui, s.instalado && s.erro.is_empty() && !s.ativo && s.no_boot);
    if !s.erro.is_empty() {
        t.lblSshEstado.set_text(ui, format!("✖ {}", s.erro));
    } else if !s.instalado {
        t.lblSshEstado.set_text(ui, "– Servidor SSH não instalado: ninguém entra por SSH");
    } else if let Some(nivel) = nivel_ssh(estado).filter(|n| s.ativo && *n <= Nivel::Alto) {
        // O nível sai da avaliação única (a mesma da Saúde, da Proteção e da confirmação)
        t.lblSshEstado.set_text(
            ui,
            format!("{} {} · SSH LIGADO e a INTERNET alcança: qualquer um pode tentar entrar", crate::compartilhado::texto::marca(nivel), nivel.nome()),
        );
    } else if s.ativo {
        t.lblSshEstado.set_text(ui, "SSH LIGADO: o PC aceita acesso remoto ao terminal");
    } else {
        t.lblSshEstado.set_text(
            ui,
            if s.no_boot {
                "▲ SSH desligado agora, mas LIGA SOZINHO quando o PC iniciar"
            } else {
                "SSH desligado: ninguém entra por SSH"
            },
        );
    }
    t.btnSshLigar.set_enabled(ui, s.instalado && s.erro.is_empty());
    let falta_casa = crate::modulos::presets::presets::montar("ssh-so-casa", estado, "").is_ok_and(|l| !l.is_empty());
    t.btnSshCasa.set_enabled(ui, falta_casa);
    t.btnSshCasa.set_hint(ui, if falta_casa { "Tira o SSH da internet e deixa só na rede de casa" } else { "Já está assim: só a rede de casa alcança o SSH" });
    t.btnSshLigar.set_text(ui, if s.ativo { "Desligar" } else { "Ligar" });
    t.btnSshLigar.set_hint(ui, if !s.instalado { "O servidor SSH não está instalado" } else if !s.erro.is_empty() { "Não deu para ler o estado do SSH" } else if s.ativo { "Para o SSH agora (pede confirmação)" } else { "Liga o SSH agora (pede confirmação)" });

    // Quem alcança: zonas da internet e a de casa
    let internet: Vec<&Zona> = zonas_da_internet(estado).into_iter().filter(|z| libera_ssh(z)).collect();
    let casa = zona_de_casa(estado);
    let mut quem = String::new();
    if estado.panico {
        quem += "- ✓ **Ninguém alcança:** o modo pânico corta toda a rede
";
    } else if internet.is_empty() {
        quem += "- ✓ **Internet:** não alcança (nenhuma zona da internet libera o SSH)\n";
    } else {
        let nomes: Vec<&str> = internet.iter().map(|z| z.nome.as_str()).collect();
        quem += &format!("- ▲▲ **Internet:** ALCANÇA, pela zona {}\n", nomes.join(", "));
    }
    match casa.filter(|_| !estado.panico) {
        _ if estado.panico => {}
        Some(z) if libera_ssh(z) => {
            quem += &format!("- **Rede de casa** ({}): alcança\n", z.runtime.sources.join(", "));
        }
        Some(z) => quem += &format!("- ✓ **Rede de casa** ({}): não alcança\n", z.runtime.sources.join(", ")),
        None => quem += "- – **Rede de casa:** não há zona só da casa (se a zona da casa recebeu uma origem pública, a seção Proteção mostra como tirá-la)\n",
    }
    quem += if s.ativo {
        "\nCom o SSH ligado, quem alcança pode TENTAR entrar."
    } else {
        "\nCom o SSH desligado, ninguém entra, mesmo que o firewall libere."
    };
    t.mdSshQuem.set_text(ui, quem);

    // Estado lido e sugestões
    let sim_nao = |b: bool| if b { "sim" } else { "não" };
    let mut texto = format!(
        "- **Rodando agora:** {}\n- **Liga ao iniciar o PC:** {}\n- **Escutando na porta 22:** {}\n- **Chave SSH cadastrada para você:** {}\n",
        sim_nao(s.ativo),
        sim_nao(s.no_boot),
        sim_nao(s.escuta_22),
        sim_nao(s.tem_chave),
    );
    if !s.config_legivel {
        texto += "- **Aceita senha? Aceita entrar como root?** o Muralha não sabe: a configuração do SSH só é legível pelo administrador\n";
    }
    texto += "\n### Sugestões\n\n";
    if !internet.is_empty() {
        texto += "- ▲▲ **Tire o SSH da internet:** clique em \"Só para a rede de casa\".\n";
    }
    if !s.tem_chave {
        texto += "- **Use chave em vez de senha.** No computador de onde você vai entrar, rode `ssh-keygen` e depois `ssh-copy-id seu-usuario@ip-deste-pc`. Com a chave funcionando, dá para desligar a senha.\n";
    }
    texto += "- **Não deixe entrar como root** (`PermitRootLogin no`): quem tenta invadir sempre tenta o root primeiro.\n";
    texto += "- **Poucas tentativas por conexão** (`MaxAuthTries 3`): atrapalha quem tenta adivinhar a senha.\n";
    texto += "- **Deixe desligado quando não usa.** Ligar só na hora custa um clique.\n";
    texto += "\nAs três linhas de configuração ficam em `/etc/ssh/sshd_config.d/` (precisa de administrador).";
    t.mdSsh.set_text(ui, texto);
}
// #endregion

// O pior nível que a avaliação única dá a pontos sobre o SSH (porta 22 ou serviço ssh)
fn nivel_ssh(estado: &crate::modulos::firewall::modelo::Estado) -> Option<Nivel> {
    crate::modulos::protecao::nota::avaliar(estado)
        .1
        .iter()
        .filter(|i| i.titulo.contains("SSH") || i.titulo.contains("ssh") || i.titulo.contains("22/tcp"))
        .map(|i| i.nivel)
        .min()
}
