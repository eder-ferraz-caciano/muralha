//! Campo Porta: o digitado vale ao clicar em Revisar, sem Enter; Esc cancela a confirmação.
use aylis::headless::Headless;
use aylis::prelude::Key;
use aylis::prelude::handles::Handle;
use muralha::generated::{FrmAcoes, FrmPrincipal};

// Espera o segundo plano
fn esperar(h: &mut Headless) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(15));
        h.advance(0.05);
    }
}

// Digita a porta e clica direto em Revisar; depois Esc fecha a confirmação
#[test]
fn digitar_porta_e_revisar_sem_enter() {
    let mut h = muralha::app_de_teste().expect("app").headless();
    h.resize(1280.0, 840.0);
    esperar(&mut h);
    muralha::generated::principal::ir_para(&mut h.ui, 2);
    h.advance(0.6);
    let a = FrmAcoes::components(&h.ui).unwrap();
    let p = FrmPrincipal::components(&h.ui).unwrap();
    a.cmbZona.set_value(&mut h.ui, "home");
    h.settle();
    h.focus("cmbItem").unwrap();
    h.type_text("999");
    h.ui.click(a.btnRevisar.id());
    h.settle();
    assert!(p.pnlConfirmacao.visible(&h.ui), "erro: {}", a.lblErroAcao.text(&h.ui));
    h.press(Key::Escape);
    h.settle();
    assert!(!p.pnlConfirmacao.visible(&h.ui), "Esc não fechou");

    // Porta inválida sem Enter: o erro aparece já no primeiro clique
    a.cmbItem.set_value(&mut h.ui, "");
    h.settle();
    h.focus("cmbItem").unwrap();
    h.type_text("65536");
    h.ui.click(a.btnRevisar.id());
    h.settle();
    h.advance(0.3);
    assert!(!p.pnlConfirmacao.visible(&h.ui));
    assert!(a.lblErroAcao.text(&h.ui).contains("65535"), "erro: {}", a.lblErroAcao.text(&h.ui));

    // Serviço digitado + Enter: fica o serviço exato ("samba", não "samba-client")
    a.segAcao.set_item_index(&mut h.ui, 2);
    a.cmbZona.set_value(&mut h.ui, "FedoraWorkstation");
    h.settle();
    h.focus("cmbItem").unwrap();
    h.type_text("samba");
    h.press(Key::Enter);
    h.settle();
    assert_eq!(a.cmbItem.value(&h.ui), "samba");

    // Tirar serviço e fechar porta aceitam o texto digitado igual a um item
    for (acao, item) in [(3, "ssh"), (1, "1025-65535")] {
        a.segAcao.set_item_index(&mut h.ui, acao);
        a.cmbZona.set_value(&mut h.ui, "home");
        h.settle();
        h.focus("cmbItem").unwrap();
        h.type_text(item);
        h.ui.click(a.btnRevisar.id());
        h.settle();
        assert!(p.pnlConfirmacao.visible(&h.ui), "{item}: {}", a.lblErroAcao.text(&h.ui));
        h.press(Key::Escape);
        h.settle();
    }

    // O que não existe ou a zona não tem: erro claro, sem confirmação
    for (acao, zona, item, trecho) in [
        (4, "public", "eth99", "Não existe"),
        (3, "home", "http", "não libera"),
        (1, "home", "9999", "ESTÁ aberta"),
        (1, "public", "9999", "não tem a porta"),
    ] {
        a.segAcao.set_item_index(&mut h.ui, acao);
        a.cmbZona.set_value(&mut h.ui, zona);
        h.settle();
        h.focus("cmbItem").unwrap();
        h.type_text(item);
        h.ui.click(a.btnRevisar.id());
        h.settle();
        assert!(!p.pnlConfirmacao.visible(&h.ui), "{item}");
        assert!(a.lblErroAcao.text(&h.ui).contains(trecho), "{item}: {}", a.lblErroAcao.text(&h.ui));
    }
}

// QA 19: "Agora e permanente" fecha a porta que existe só numa camada (sem erro)
#[test]
fn fechar_porta_numa_camada_so() {
    use muralha::modulos::firewall::modelo::{Camada, Porta};
    use muralha::modulos::mudancas::mudanca::Mudanca;
    use muralha::modulos::mudancas::precondicao::{ajustar_camadas, lote_aplicavel};
    let mut fw = muralha::modulos::firewall::falso::FirewallFalso::exemplo();
    use muralha::modulos::firewall::porta::Firewall;
    fw.aplicar(&Mudanca::AbrirPorta { zona: "work".into(), porta: Porta::nova("8443", "tcp"), camada: Camada::Permanente }).unwrap();
    let lote = ajustar_camadas(&fw.estado, vec![Mudanca::FecharPorta { zona: "work".into(), porta: Porta::nova("8443", "tcp"), camada: Camada::Ambas }]);
    lote_aplicavel(&fw.estado, &lote).expect("aplicável");
}
