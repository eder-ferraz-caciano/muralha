//! Tela de SSH na simulação: estado, ligar pela confirmação e o desfazer.
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use muralha::compartilhado::conexao;
use muralha::generated::{FrmPrincipal, FrmSsh};

// Avança o relógio e deixa o segundo plano voltar
fn esperar(h: &mut Headless, segundos: f64) {
    for _ in 0..(segundos / 0.05) as usize {
        std::thread::sleep(std::time::Duration::from_millis(2));
        h.advance(0.05);
    }
}

#[test]
fn ssh_na_simulacao() {
    let mut h = muralha::app_de_teste().expect("app").headless();
    h.resize(1280.0, 840.0);
    esperar(&mut h, 1.0);
    let p = FrmPrincipal::components(&h.ui).unwrap();
    muralha::generated::principal::ir_para(&mut h.ui, 7);
    esperar(&mut h, 0.6);
    let s = FrmSsh::components(&h.ui).unwrap();
    assert!(s.lblSshEstado.text(&h.ui).contains("desligado"), "{}", s.lblSshEstado.text(&h.ui));
    assert!(s.mdSshQuem.text(&h.ui).contains("não alcança"));
    assert_eq!(s.btnSshLigar.text(&h.ui), "Ligar");

    // Ligar: MÉDIO (só a casa alcança), com aviso de senha
    h.ui.click(s.btnSshLigar.id());
    h.settle();
    assert!(p.pnlConfirmacao.visible(&h.ui));
    assert!(p.bnrConfRisco.title(&h.ui).contains("MÉDIO"), "{}", p.bnrConfRisco.title(&h.ui));
    assert!(p.mdConfDetalhe.text(&h.ui).contains("SENHA"));
    h.ui.click(p.btnConfirmar.id());
    esperar(&mut h, 1.0);
    assert!(conexao::ultimo().unwrap().ssh.ativo);
    assert!(s.lblSshEstado.text(&h.ui).contains("LIGADO"));
    assert_eq!(s.btnSshLigar.text(&h.ui), "Desligar");

    // Desligar pelo mesmo botão: BAIXO
    h.ui.click(s.btnSshLigar.id());
    h.settle();
    assert!(p.bnrConfRisco.title(&h.ui).contains("BAIXO"));
    h.ui.click(p.btnConfirmar.id());
    esperar(&mut h, 1.0);
    assert!(!conexao::ultimo().unwrap().ssh.ativo);

    // Ligado também no boot e desligado só agora: MÉDIO e o aviso de que religa sozinho
    s.chkSshBoot.set_checked(&mut h.ui, true);
    h.ui.click(s.btnSshLigar.id());
    h.settle();
    h.ui.click(p.btnConfirmar.id());
    esperar(&mut h, 1.0);
    // Ligado e no boot: a caixa já vem marcada, para Desligar também tirar do boot
    assert!(s.chkSshBoot.checked(&h.ui), "com SSH ligado no boot, a caixa deveria vir marcada");
    s.chkSshBoot.set_checked(&mut h.ui, false);
    h.ui.click(s.btnSshLigar.id());
    h.settle();
    assert!(p.bnrConfRisco.title(&h.ui).contains("MÉDIO"), "{}", p.bnrConfRisco.title(&h.ui));
    assert_eq!(p.lblConfTitulo.text(&h.ui), "Confirmar mudança no SSH");
    h.ui.click(p.btnConfirmar.id());
    esperar(&mut h, 1.0);
    assert!(s.lblSshEstado.text(&h.ui).contains("LIGA SOZINHO"), "{}", s.lblSshEstado.text(&h.ui));
    // Saída direta para "desligado mas liga no boot": o botão aparece
    assert!(s.btnSshBoot.visible(&h.ui));
    // Ligar de novo (já liga no boot) não diz "só até reiniciar"
    h.ui.click(s.btnSshLigar.id());
    h.settle();
    assert!(!p.mdConfDetalhe.text(&h.ui).contains("só até reiniciar"), "{}", p.mdConfDetalhe.text(&h.ui));
    h.ui.click(p.btnCancelar.id());
    h.settle();
    h.ui.click(s.btnSshBoot.id());
    h.settle();
    h.ui.click(p.btnConfirmar.id());
    esperar(&mut h, 1.0);
    let e = conexao::ultimo().unwrap().ssh;
    assert!(!e.ativo && !e.no_boot, "deveria ter saído do boot sem ligar");
    assert!(!s.btnSshBoot.visible(&h.ui));
    // Trocar de seção cancela uma confirmação aberta
    h.ui.click(s.btnSshLigar.id());
    h.settle();
    assert!(p.pnlConfirmacao.visible(&h.ui));
    muralha::generated::principal::ir_para(&mut h.ui, 6);
    h.settle();
    assert!(!p.pnlConfirmacao.visible(&h.ui));
}
