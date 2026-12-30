//! Leitura do firewall em segundo plano e redesenho de todas as telas com o estado novo.

use aylis::prelude::handles::Handle;
use aylis::prelude::*;

use crate::compartilhado::{avisos, conexao};
use crate::generated::FrmPrincipal;
use crate::modulos::firewall::modelo::Estado;

// #region Atualização
// Lê o firewall noutra thread e, ao voltar, redesenha tudo
pub fn recarregar(ui: &mut Ui) {
    crate::generated::vigia_vigia::atualizar(ui);
    let Some(principal) = FrmPrincipal::components(ui) else {
        return;
    };
    principal.btnAtualizar.set_enabled(ui, false);
    principal.chpOrigem.set_text(ui, "Lendo o firewall…");
    ui.background(
        principal.form.id(),
        || conexao::ler().map(|e| (e, conexao::origem())),
        move |ui, resultado| {
            principal.btnAtualizar.set_enabled(ui, true);
            match resultado {
                Ok((estado, origem)) => mostrar_todas(ui, &estado, &origem),
                Err(erro) => {
                    principal
                        .chpOrigem
                        .set_text(ui, "Sem conexão com o firewalld");
                    principal
                        .chpOrigem
                        .set_style(ui, crate::generated::ChipStyle::Danger);
                    avisos::erro(ui, "Não consegui ler o firewall", &erro);
                }
            }
        },
    );
}

// Redesenha cada tela com o estado (a origem vai no selo do cabeçalho)
pub fn mostrar_todas(ui: &mut Ui, estado: &Estado, origem: &str) {
    if let Some(principal) = FrmPrincipal::components(ui) {
        let simulacao = origem == "simulação";
        // O modo pânico aparece no cabeçalho de todas as seções
        if estado.panico {
            principal.chpOrigem.set_text(ui, if simulacao { "PÂNICO: rede cortada (simulação)" } else { "PÂNICO: rede cortada" });
            principal.chpOrigem.set_style(ui, crate::generated::ChipStyle::Danger);
            principal.chpOrigem.set_hint(ui, "O modo pânico corta toda a rede. Desligue em Ações ou na Proteção.");
        } else {
        principal.chpOrigem.set_hint(ui, "");
        principal.chpOrigem.set_text(
            ui,
            if simulacao {
                "Simulação (nada é aplicado)".to_string()
            } else {
                format!("firewalld {}", estado.versao)
            },
        );
        principal.chpOrigem.set_style(
            ui,
            if simulacao {
                crate::generated::ChipStyle::Warning
            } else {
                crate::generated::ChipStyle::Success
            },
        );
        }
    }
    crate::generated::saude_saude::mostrar(ui, estado);
    crate::generated::zonas_zonas::mostrar(ui, estado);
    crate::generated::acoes_acoes::mostrar(ui, estado);
    crate::generated::presets_presets::mostrar(ui, estado);
    crate::generated::historico_historico::mostrar(ui);
    crate::generated::usb_usb::mostrar(ui, estado);
    crate::generated::ssh_ssh::mostrar(ui, estado);
    crate::generated::protecao_protecao::mostrar(ui, estado);
    crate::generated::bloqueios_bloqueios::mostrar(ui, estado);
}
// #endregion
