//! Tela de USB na simulação: aviso de pendrive novo, permitir, bloquear teclado e a volta.
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use muralha::compartilhado::conexao;
use muralha::generated::{FrmPrincipal, FrmUsb};
use muralha::modulos::usb::modelo::Politica;

// Avança o relógio e deixa o segundo plano voltar
fn esperar(h: &mut Headless, segundos: f64) {
    let passos = (segundos / 0.05) as usize;
    for _ in 0..passos {
        std::thread::sleep(std::time::Duration::from_millis(2));
        h.advance(0.05);
    }
}

// Avança o relógio até a condição valer; o limite é tempo REAL (o runner do CI é lento e o
// segundo plano roda em thread de verdade), então nunca lê a tela antes da volta do trabalho
fn esperar_ate(h: &mut Headless, o_que: &str, mut cond: impl FnMut(&Headless) -> bool) {
    let limite = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !cond(h) {
        assert!(std::time::Instant::now() < limite, "tempo esgotado esperando: {o_que}");
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.advance(0.05);
    }
    h.settle();
}

// A política do dispositivo no último estado
fn politica(id: u32) -> Politica {
    conexao::ultimo().unwrap().usb.dispositivo(id).unwrap().politica
}

// Confirma a caixa aberta (marcando o risco, se pedir)
fn confirmar(h: &mut Headless) {
    let p = FrmPrincipal::components(&h.ui).unwrap();
    assert!(p.pnlConfirmacao.visible(&h.ui));
    if p.chkEntendi.visible(&h.ui) {
        p.chkEntendi.set_checked(&mut h.ui, true);
        h.settle();
    }
    h.ui.click(p.btnConfirmar.id());
    esperar_ate(h, "a caixa de confirmação fechar", |h| !p.pnlConfirmacao.visible(&h.ui));
    esperar(h, 1.0);
}

#[test]
fn usb_na_simulacao() {
    let mut h = muralha::app_de_teste().expect("app").headless();
    h.resize(1280.0, 840.0);
    esperar(&mut h, 1.0);
    let p = FrmPrincipal::components(&h.ui).unwrap();
    muralha::generated::principal::ir_para(&mut h.ui, 6);
    esperar(&mut h, 0.6);
    let u = FrmUsb::components(&h.ui).unwrap();
    assert!(u.lblUsbEstado.text(&h.ui).contains("USBGuard ligado"), "{}", u.lblUsbEstado.text(&h.ui));

    // Um pendrive chega: a faixa de aviso aparece
    esperar(&mut h, 15.0);
    assert!(p.pnlUsbNovo.visible(&h.ui), "sem aviso de USB novo");
    assert!(p.lblUsbNovo.text(&h.ui).contains("Ultra USB"), "{}", p.lblUsbNovo.text(&h.ui));
    // Uma contagem de teclado no meio não perde o aviso do USB novo
    let itens_a = u.lstUsb.items(&h.ui);
    let kb = itens_a.iter().position(|t| t.contains("USB Keyboard")).unwrap();
    u.lstUsb.set_item_index(&mut h.ui, kb as i64);
    h.settle();
    h.ui.click(u.btnUsbBloquear.id());
    h.settle();
    confirmar(&mut h);
    assert!(p.lblUsbNovo.text(&h.ui).contains("Desfaz sozinho"));
    h.ui.click(p.btnUsbNovoBloquear.id());
    // "Desfazer agora" aplica em segundo plano e só depois devolve o aviso do pendrive
    esperar_ate(&mut h, "a volta do teclado e o aviso do pendrive", |h| {
        politica(3) == Politica::Permitir && p.pnlUsbNovo.visible(&h.ui) && p.lblUsbNovo.text(&h.ui).contains("Ultra USB")
    });
    assert_eq!(politica(3), Politica::Permitir);
    assert!(p.pnlUsbNovo.visible(&h.ui) && p.lblUsbNovo.text(&h.ui).contains("Ultra USB"), "aviso perdido: {}", p.lblUsbNovo.text(&h.ui));
    // Com outra confirmação aberta, o botão do aviso não some com ele
    let cruzer = u.lstUsb.items(&h.ui).iter().position(|t| t.contains("Cruzer")).unwrap();
    u.lstUsb.set_item_index(&mut h.ui, cruzer as i64);
    h.settle();
    h.ui.click(u.btnUsbSempre.id());
    h.settle();
    h.ui.click(p.btnUsbNovoUmaVez.id());
    h.settle();
    assert!(p.pnlUsbNovo.visible(&h.ui), "o aviso sumiu com outra confirmação aberta");
    h.ui.click(p.btnCancelar.id());
    h.settle();
    h.ui.click(p.btnUsbNovoUmaVez.id());
    h.settle();
    assert!(p.bnrConfRisco.title(&h.ui).contains("BAIXO"), "{}", p.bnrConfRisco.title(&h.ui));
    confirmar(&mut h);
    assert_eq!(politica(12), Politica::Permitir);
    // Bloquear o que foi permitido "uma vez" não fala em tirar da lista (não é permanente)
    let itens0 = u.lstUsb.items(&h.ui);
    let k = itens0.iter().position(|t| t.contains("Ultra USB")).unwrap();
    u.lstUsb.set_item_index(&mut h.ui, k as i64);
    h.settle();
    h.ui.click(u.btnUsbBloquear.id());
    h.settle();
    assert!(p.pnlConfirmacao.visible(&h.ui));
    assert!(!p.mdConfDetalhe.text(&h.ui).contains("tirar da lista"), "{}", p.mdConfDetalhe.text(&h.ui));
    h.ui.click(p.btnCancelar.id());
    h.settle();

    // Bloquear o receptor de teclado/mouse: CRÍTICO, e volta sozinho
    let itens = u.lstUsb.items(&h.ui);
    let i = itens.iter().position(|t| t.contains("USB Receiver")).unwrap();
    u.lstUsb.set_item_index(&mut h.ui, i as i64);
    h.settle();
    h.ui.click(u.btnUsbBloquear.id());
    h.settle();
    assert!(p.bnrConfRisco.title(&h.ui).contains("CRÍTICO"), "{}", p.bnrConfRisco.title(&h.ui));
    confirmar(&mut h);
    assert_eq!(politica(1), Politica::Bloquear);
    assert!(p.pnlUsbNovo.visible(&h.ui));
    assert!(p.lblUsbNovo.text(&h.ui).contains("Desfaz sozinho"));
    // Durante a contagem, bloquear outro teclado é recusado (uma contagem por vez)
    let j = itens.iter().position(|t| t.contains("USB Keyboard")).unwrap();
    u.lstUsb.set_item_index(&mut h.ui, j as i64);
    h.settle();
    h.ui.click(u.btnUsbBloquear.id());
    h.settle();
    assert!(!p.pnlConfirmacao.visible(&h.ui), "abriu uma segunda contagem");
    // Permitir à mão o teclado da contagem encerra a contagem (sem volta redundante)
    u.lstUsb.set_item_index(&mut h.ui, i as i64);
    h.settle();
    h.ui.click(u.btnUsbUmaVez.id());
    h.settle();
    assert!(p.bnrConfRisco.title(&h.ui).contains("BAIXO"), "{}", p.bnrConfRisco.title(&h.ui));
    confirmar(&mut h);
    assert_eq!(politica(1), Politica::Permitir);
    assert!(!p.pnlUsbNovo.visible(&h.ui), "a contagem continuou");
    // De novo, agora deixando a volta automática agir
    h.ui.click(u.btnUsbBloquear.id());
    h.settle();
    confirmar(&mut h);
    esperar(&mut h, 63.0);
    assert_eq!(politica(1), Politica::Permitir, "a volta automática não desfez");
    assert!(!p.pnlUsbNovo.visible(&h.ui));
    assert_eq!(politica(3), Politica::Permitir);
    // O bloqueio original ficou marcado como desfeito no histórico
    let lista = muralha::modulos::historico::historico::listar().unwrap();
    assert!(lista.iter().any(|r| r.titulo.starts_with("Bloquear o dispositivo USB \"USB Receiver\"") && r.desfeito));
}
