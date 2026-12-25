//! Tela de Proteção na simulação: abre nela, nota, ação de 1 clique e o desfazer.
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use muralha::compartilhado::conexao;
use muralha::generated::{FrmPrincipal, FrmProtecao};

// Avança o relógio e deixa o segundo plano voltar
fn esperar(h: &mut Headless, segundos: f64) {
    for _ in 0..(segundos / 0.05) as usize {
        std::thread::sleep(std::time::Duration::from_millis(2));
        h.advance(0.05);
    }
}

#[test]
fn protecao_na_simulacao() {
    let mut h = muralha::app_de_teste().expect("app").headless();
    h.resize(1280.0, 840.0);
    esperar(&mut h, 1.0);
    let p = FrmPrincipal::components(&h.ui).unwrap();
    assert_eq!(p.lblTitulo.text(&h.ui), "Proteção", "não abriu na Proteção");
    let t = FrmProtecao::components(&h.ui).unwrap();
    let nota = t.kpiNota.value(&h.ui);
    assert!(nota > 0.0 && nota < 100.0, "nota {nota}");
    assert!(t.mdSistema.text(&h.ui).contains("SELinux"));

    // O Samba ligado: Fazer agora → confirmação → aplicado, nota sobe
    let itens = t.lstItens.items(&h.ui);
    let i = itens.iter().position(|x| x.contains("Samba ligado")).expect("item do Samba");
    t.lstItens.set_item_index(&mut h.ui, i as i64);
    h.settle();
    assert!(t.btnFazerItem.enabled(&h.ui));
    h.ui.click(t.btnFazerItem.id());
    h.settle();
    assert!(p.pnlConfirmacao.visible(&h.ui));
    assert_eq!(p.lblConfTitulo.text(&h.ui), "Confirmar mudança num serviço do sistema");
    h.ui.click(p.btnConfirmar.id());
    esperar(&mut h, 1.0);
    assert!(!conexao::ultimo().unwrap().protecao.compartilhamento("smb.service").unwrap().ativo);
    assert!(t.kpiNota.value(&h.ui) > nota);
    assert!(!t.lstItens.items(&h.ui).iter().any(|x| x.contains("Samba ligado")));

    // Atualizações (simulação: 7)
    h.ui.click(t.btnVerAtualizacoes.id());
    for _ in 0..100 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.advance(0.05);
        if !t.lblAtualizacoes.text(&h.ui).starts_with("Perguntando") {
            break;
        }
    }
    assert!(t.lblAtualizacoes.text(&h.ui).contains("7 atualizações"), "{}", t.lblAtualizacoes.text(&h.ui));
}
