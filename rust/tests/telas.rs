//! Testes de tela no modo headless, sempre na simulação (o firewall real nunca é tocado).
//! Também gera as capturas de `docs/capturas/` quando `MURALHA_FOTOS=<etapa>` está definida.

use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use muralha::compartilhado::conexao;
use muralha::generated::{FrmAcoes, FrmHistorico, FrmPrincipal, FrmSaude};
use muralha::modulos::saude::exposicao::Nivel;

// #region Auxiliares
// O app de teste sem janela, já com o estado lido
fn abrir() -> Headless {
    let mut h = muralha::app_de_teste().expect("app").headless();
    h.resize(1280.0, 840.0);
    esperar(&mut h);
    h
}

// Espera o trabalho em segundo plano voltar à tela
fn esperar(h: &mut Headless) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(15));
        h.advance(0.05);
    }
}

// Grava a foto da tela quando pedida (MURALHA_FOTOS=etapa)
fn foto(h: &mut Headless, nome: &str) {
    if let Ok(etapa) = std::env::var("MURALHA_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/capturas")
            .join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.leave();
        h.save_png(pasta.join(format!("{nome}.png"))).unwrap();
    }
}

// Vai para a seção pelo índice do trilho
fn ir(h: &mut Headless, indice: i64) {
    muralha::generated::principal::ir_para(&mut h.ui, indice);
    h.advance(0.6);
}
// #endregion

// #region Fluxo completo
// Um teste só (o estado global do firewall é compartilhado): navega, aplica, desfaz
#[test]
fn fluxo_completo_na_simulacao() {
    let mut h = abrir();
    assert_eq!(conexao::origem(), "simulação");
    let p = FrmPrincipal::components(&h.ui).unwrap();
    assert!(p.chpOrigem.text(&h.ui).contains("Simulação"));

    // O app abre na Proteção; vai para a Saúde
    foto(&mut h, "protecao");
    ir(&mut h, 6);
    foto(&mut h, "usb");
    ir(&mut h, 7);
    foto(&mut h, "ssh");
    ir(&mut h, 0);

    // Saúde: protegido, com o SSH de casa como ponto de atenção
    let s = FrmSaude::components(&h.ui).unwrap();
    assert!(
        s.bnrSituacao.title(&h.ui).contains("Protegido"),
        "{}",
        s.bnrSituacao.title(&h.ui)
    );
    assert_eq!(s.kpiInternet.value(&h.ui), 0.0);
    assert!(s.mdAchados.text(&h.ui).contains("SSH aberto"));
    foto(&mut h, "01-saude");

    for (i, nome) in [
        (1, "02-zonas"),
        (3, "04-presets"),
        (4, "05-historico-vazio"),
        (5, "06-bloqueios"),
    ] {
        ir(&mut h, i);
        foto(&mut h, nome);
    }

    // Ações: abrir 8080/tcp na zona da internet → confirmação ALTO, botão travado
    ir(&mut h, 2);
    let a = FrmAcoes::components(&h.ui).unwrap();
    a.cmbZona.set_value(&mut h.ui, "FedoraWorkstation");
    a.cmbItem.set_value(&mut h.ui, "8080");
    h.settle();
    foto(&mut h, "03-acoes");
    h.ui.click(a.btnRevisar.id());
    h.settle();
    assert!(
        p.pnlConfirmacao.visible(&h.ui),
        "erro: {}",
        a.lblErroAcao.text(&h.ui)
    );
    assert!(p.bnrConfRisco.title(&h.ui).contains(Nivel::Alto.nome()));
    assert!(!p.btnConfirmar.enabled(&h.ui));
    foto(&mut h, "07-confirmacao-alto");
    p.chkEntendi.set_checked(&mut h.ui, true);
    h.settle();
    assert!(p.btnConfirmar.enabled(&h.ui));
    h.ui.click(p.btnConfirmar.id());
    esperar(&mut h);
    assert!(!p.pnlConfirmacao.visible(&h.ui));
    let estado = conexao::ultimo().unwrap();
    assert!(
        estado
            .zona("FedoraWorkstation")
            .unwrap()
            .runtime
            .portas
            .iter()
            .any(|x| x.porta == "8080")
    );

    // A Saúde passa a alertar
    ir(&mut h, 0);
    assert!(s.bnrSituacao.title(&h.ui).contains("Atenção"));
    assert_eq!(s.kpiInternet.value(&h.ui), 1.0);
    foto(&mut h, "08-saude-alerta");

    // Histórico: desfazer volta ao estado do início
    ir(&mut h, 4);
    let hist = FrmHistorico::components(&h.ui).unwrap();
    assert!(hist.btnDesfazer.enabled(&h.ui));
    foto(&mut h, "09-historico");
    h.ui.click(hist.btnDesfazer.id());
    h.settle();
    assert!(p.pnlConfirmacao.visible(&h.ui));
    h.ui.click(p.btnConfirmar.id());
    esperar(&mut h);
    let estado = conexao::ultimo().unwrap();
    assert!(
        estado
            .zona("FedoraWorkstation")
            .unwrap()
            .runtime
            .portas
            .is_empty()
    );
    let registros = muralha::modulos::historico::historico::listar().unwrap();
    assert_eq!(registros[0].desfaz, Some(registros[1].id));
    assert!(registros[1].desfeito);

    // Entrada inválida não abre a confirmação
    ir(&mut h, 2);
    a.segAcao.set_item_index(&mut h.ui, 0);
    a.cmbItem.set_value(&mut h.ui, "22; rm -rf /");
    h.ui.click(a.btnRevisar.id());
    h.settle();
    assert!(!p.pnlConfirmacao.visible(&h.ui));
    assert!(a.lblErroAcao.text(&h.ui).starts_with('✖'));

    // Pânico: confirmação ALTO; cancelar não aplica
    h.ui.click(a.btnPanico.id());
    h.settle();
    assert!(p.pnlConfirmacao.visible(&h.ui));
    foto(&mut h, "10-confirmacao-panico");
    // Na janela mínima, a caixa fica inteira e no meio
    h.resize(1120.0, 760.0);
    h.advance(0.5);
    let (l, t) = (p.pnlConfirmacao.left(&h.ui), p.pnlConfirmacao.top(&h.ui));
    let (w, a) = (
        p.pnlConfirmacao.width(&h.ui),
        p.pnlConfirmacao.height(&h.ui),
    );
    let (fw, fh) = (p.form.width(&h.ui), p.form.height(&h.ui));
    eprintln!("caixa {l},{t} {w}x{a} em {fw}x{fh}");
    assert!((l + w / 2.0 - fw / 2.0).abs() < 2.0 && (t + a / 2.0 - fh / 2.0).abs() < 2.0);
    h.ui.click(p.btnCancelar.id());
    h.settle();
    assert!(!conexao::ultimo().unwrap().panico);
}
// #endregion
