//! Tela do Vigia na simulação: exame dos repositórios de exemplo, evidência, o que roda sozinho
//! (aprovar, desativar e reativar no falso), integridade e ClamAV de exemplo.
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use muralha::generated::{FrmPrincipal, FrmVigia};

// Avança o relógio e deixa o segundo plano voltar
fn esperar(h: &mut Headless, segundos: f64) {
    for _ in 0..(segundos / 0.05) as usize {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.advance(0.05);
    }
}

// Tira a foto se MURALHA_FOTOS estiver definida
fn foto(h: &mut Headless, nome: &str) {
    if let Ok(etapa) = std::env::var("MURALHA_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/capturas").join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.leave();
        h.save_png(pasta.join(format!("{nome}.png"))).unwrap();
    }
}

#[test]
fn vigia_na_simulacao() {
    let dados = std::env::temp_dir().join(format!("muralha-teste-vigia-tela-{}", std::process::id()));
    // SAFETY: o teste é o único da binária e define antes de abrir o app
    unsafe { std::env::set_var("MURALHA_DADOS", &dados) };
    let mut h = muralha::app_de_teste().expect("app").headless();
    h.resize(1280.0, 840.0);
    esperar(&mut h, 0.5);
    muralha::generated::principal::ir_para(&mut h.ui, 8);
    esperar(&mut h, 3.0);
    let p = FrmPrincipal::components(&h.ui).unwrap();
    assert_eq!(p.lblTitulo.text(&h.ui), "Vigia");
    let t = FrmVigia::components(&h.ui).unwrap();
    assert_eq!(t.kpiRepos.value(&h.ui), 8.0, "{}", t.lblExame.text(&h.ui));
    assert!(t.bnrVigia.title(&h.ui).contains("Perigo"), "{}", t.bnrVigia.title(&h.ui));
    let repos = t.lstRepos.items(&h.ui);
    assert!(repos[0].contains("CRÍTICO"), "pior primeiro: {repos:?}");
    assert!(repos.iter().any(|r| r.contains("Nada encontrado · \"app-limpo\"")), "{repos:?}");
    let md = t.mdAviso.text(&h.ui);
    assert!(md.contains("**Trecho:**") && md.contains("**Por que importa:**"), "{md}");
    foto(&mut h, "vigia-projetos");

    // Inspecionar uma pasta inexistente: erro claro
    t.edtInspecionar.set_text(&mut h.ui, "/nao/existe/mesmo");
    h.ui.click(t.btnInspecionar.id());
    esperar(&mut h, 1.0);
    assert!(t.lblExame.text(&h.ui).contains("não existe"), "{}", t.lblExame.text(&h.ui));

    // O que roda sozinho: as mudanças do exemplo
    t.segVigia.set_item_index(&mut h.ui, 1);
    h.settle();
    esperar(&mut h, 0.5);
    assert!(t.pnlAuto.visible(&h.ui));
    let m = t.lstMudancas.items(&h.ui);
    assert!(m[0].contains("CRÍTICO"), "{m:?}");
    assert!(m.iter().any(|x| x.contains("Chave que entra por SSH")), "{m:?}");
    let total = m.len();
    foto(&mut h, "vigia-automatica");
    assert!(!t.btnDesativar.enabled(&h.ui), "item CRÍTICO pede Entendi");
    t.chkVigiaEntendi.set_checked(&mut h.ui, true);
    h.settle();
    assert!(t.btnDesativar.enabled(&h.ui));
    // Primeiro clique só pede confirmação; nada é desativado ainda
    h.ui.click(t.btnDesativar.id());
    h.settle();
    assert_eq!(t.btnDesativar.text(&h.ui), "Confirmar");
    assert!(t.lstDesativados.items(&h.ui).is_empty());
    std::thread::sleep(std::time::Duration::from_millis(600));
    // Confirmar com clique duplo: desativa uma vez só
    h.ui.click(t.btnDesativar.id());
    h.ui.click(t.btnDesativar.id());
    esperar(&mut h, 1.0);
    assert_eq!(t.lstMudancas.items(&h.ui).len(), total - 1, "desativado sai da lista");
    assert_eq!(t.lstDesativados.items(&h.ui).len(), 1, "clique duplo não desativa duas vezes nem pega outro item");
    assert_eq!(t.lstMudancas.item_index(&h.ui), -1, "depois da ação nada fica escolhido");
    t.lstDesativados.set_item_index(&mut h.ui, 0);
    h.settle();
    h.ui.click(t.btnReativar.id());
    esperar(&mut h, 1.0);
    assert_eq!(t.lstMudancas.items(&h.ui).len(), total, "reativado volta");
    assert!(t.lstDesativados.items(&h.ui).is_empty());
    t.lstMudancas.set_item_index(&mut h.ui, (total - 1) as i64);
    h.settle();
    h.ui.click(t.btnAprovar.id());
    esperar(&mut h, 1.0);
    assert_eq!(t.lstMudancas.items(&h.ui).len(), total - 1, "aprovado sai da lista");
    t.lstMudancas.set_item_index(&mut h.ui, 0);
    h.settle();
    h.ui.click(t.btnInvestigar.id());
    h.settle();
    assert!(t.mdMudanca.text(&h.ui).contains("#### Investigar"));

    // Integridade e ClamAV de exemplo
    t.segVigia.set_item_index(&mut h.ui, 2);
    h.settle();
    h.ui.click(t.btnIntegridade.id());
    esperar(&mut h, 2.0);
    let i = t.mdIntegridade.text(&h.ui);
    assert!(i.contains("/usr/bin/sudo") && !i.contains("sshd_config"), "{i}");
    assert_eq!(t.kpiIntegridade.value(&h.ui), 3.0);
    assert!(i.contains("rpm: `..5......`"), "{i}");
    foto(&mut h, "vigia-integridade");
    t.segVigia.set_item_index(&mut h.ui, 3);
    h.settle();
    t.edtClamPasta.set_text(&mut h.ui, std::env::temp_dir().to_string_lossy());
    h.ui.click(t.btnClam.id());
    esperar(&mut h, 2.0);
    assert!(t.mdClam.text(&h.ui).contains("Win.Trojan.Exemplo"), "{}", t.mdClam.text(&h.ui));
    let _ = std::fs::remove_dir_all(&dados);
}
