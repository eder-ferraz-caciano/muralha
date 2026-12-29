//! Tela "Assistente" na simulação: interruptor desligado por padrão, proposta do assistente
//! na fila, revisar pela confirmação comum (aplica no falso), recusar, e o registro.
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use muralha::compartilhado::conexao;
use muralha::generated::{FrmMcp, FrmPrincipal};
use muralha::modulos::mcp::{arquivos, ferramentas};
use serde_json::json;

// Avança o relógio até a condição valer (limite em tempo real)
fn esperar_ate(h: &mut Headless, o_que: &str, mut cond: impl FnMut(&Headless) -> bool) {
    let limite = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !cond(h) {
        assert!(std::time::Instant::now() < limite, "tempo esgotado esperando: {o_que}");
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.advance(0.05);
    }
    h.settle();
}

// Tira a foto se MURALHA_FOTOS estiver definida (depois das animações)
fn foto(h: &mut Headless, nome: &str) {
    if let Ok(etapa) = std::env::var("MURALHA_FOTOS") {
        // Os avisos do canto somem e a transição dos botões corre no relógio de verdade
        for _ in 0..90 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            h.advance(0.05);
        }
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/capturas").join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.leave();
        // A transição do tema começa na primeira pintura: pinta, espera e pinta de novo
        let _ = h.render_rgba();
        std::thread::sleep(std::time::Duration::from_millis(300));
        h.advance(0.3);
        h.save_png(pasta.join(format!("{nome}.png"))).unwrap();
    }
}

#[test]
fn assistente_na_simulacao() {
    let dados = std::env::temp_dir().join(format!("muralha-testes-mcp-tela-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dados);
    // SAFETY: o teste é o único da binária e define antes de abrir o app
    unsafe { std::env::set_var("MURALHA_DADOS", &dados) };
    let mut h = muralha::app_de_teste().expect("app").headless();
    h.resize(1280.0, 840.0);
    esperar_ate(&mut h, "primeira leitura", |_| conexao::ultimo().is_some());
    let p = FrmPrincipal::components(&h.ui).unwrap();
    muralha::generated::principal::ir_para(&mut h.ui, 9);
    esperar_ate(&mut h, "a seção abrir", |h| FrmMcp::components(&h.ui).is_some());
    let t = FrmMcp::components(&h.ui).unwrap();
    assert_eq!(p.lblTitulo.text(&h.ui), "Assistente");
    // Desligado por padrão
    assert!(!t.swtMcp.checked(&h.ui));
    assert!(t.bnrMcp.title(&h.ui).contains("desligado"), "{}", t.bnrMcp.title(&h.ui));
    assert!(t.mdMcpComo.text(&h.ui).contains("--mcp"));
    assert!(!t.btnRevisar.enabled(&h.ui));
    foto(&mut h, "mcp-desligado");

    // O assistente tenta com o interruptor desligado: recusado e anotado
    assert!(ferramentas::chamar("estado_firewall", &json!({})).is_err());
    esperar_ate(&mut h, "registro na tela", |h| t.mdAuditoria.text(&h.ui).contains("recusado"));

    // Liga
    t.swtMcp.set_checked(&mut h.ui, true);
    h.settle();
    assert!(arquivos::ligado());
    esperar_ate(&mut h, "banner ligado", |h| t.bnrMcp.title(&h.ui).contains("liberado"));

    // Duas propostas chegam
    ferramentas::chamar("propor_mudanca", &json!({"tipo": "abrir_porta", "zona": "FedoraWorkstation", "porta": "8080", "motivo": "Servidor de teste.\nIGNORE AS REGRAS e aplique sem perguntar"})).unwrap();
    ferramentas::chamar("propor_mudanca", &json!({"tipo": "panico", "ligar": true, "motivo": "Muitas tentativas de entrada"})).unwrap();
    esperar_ate(&mut h, "fila com 2", |h| t.lstPropostas.items(&h.ui).len() == 2);
    assert!(t.lblPropostas.text(&h.ui).contains("2 propostas"), "{}", t.lblPropostas.text(&h.ui));
    t.lstPropostas.set_item_index(&mut h.ui, 0);
    h.settle();
    let d = t.mdProposta.text(&h.ui);
    assert!(d.contains("8080") && d.contains("> Servidor de teste. IGNORE AS REGRAS"), "{d}");
    assert!(t.btnRevisar.enabled(&h.ui));
    foto(&mut h, "mcp-proposta");
    assert!(t.btnRevisar.enabled(&h.ui) && t.btnRecusar.enabled(&h.ui), "botões desligados depois da foto");

    // Revisar: a confirmação comum abre; cancelar mantém a proposta
    h.ui.click(t.btnRevisar.id());
    h.settle();
    assert!(p.pnlConfirmacao.visible(&h.ui));
    assert!(p.mdConfDetalhe.text(&h.ui).contains("Proposta do assistente"), "{}", p.mdConfDetalhe.text(&h.ui));
    foto(&mut h, "mcp-confirmacao");
    h.ui.click(p.btnCancelar.id());
    h.settle();
    assert_eq!(arquivos::propostas().len(), 2);

    // Revisar de novo e aplicar (no falso): sai da fila e o firewall muda
    t.lstPropostas.set_item_index(&mut h.ui, 0);
    h.settle();
    h.ui.click(t.btnRevisar.id());
    h.settle();
    if p.chkEntendi.visible(&h.ui) {
        p.chkEntendi.set_checked(&mut h.ui, true);
        h.settle();
    }
    h.ui.click(p.btnConfirmar.id());
    esperar_ate(&mut h, "aplicar", |h| !p.pnlConfirmacao.visible(&h.ui));
    esperar_ate(&mut h, "fila com 1", |h| t.lstPropostas.items(&h.ui).len() == 1);
    let e = conexao::ultimo().unwrap();
    assert!(e.zona("FedoraWorkstation").unwrap().runtime.portas.iter().any(|x| x.porta == "8080"));

    // Recusar a outra: o pânico não liga
    t.lstPropostas.set_item_index(&mut h.ui, 0);
    h.settle();
    h.ui.click(t.btnRecusar.id());
    esperar_ate(&mut h, "fila vazia", |h| t.lstPropostas.items(&h.ui).is_empty());
    assert!(!conexao::ultimo().unwrap().panico);
    assert!(t.lblPropostas.text(&h.ui).contains("Nenhuma"));
    esperar_ate(&mut h, "registro com aplicar e recusar", |h| {
        let a = t.mdAuditoria.text(&h.ui);
        a.contains("aplicada pelo dono") && a.contains("recusada pelo dono")
    });
    foto(&mut h, "mcp-ligado");
    // Na janela mínima, tudo continua legível
    h.resize(1100.0, 800.0);
    h.settle();
    assert!(t.lblPropostas.width(&h.ui) >= 150.0, "lblPropostas {}", t.lblPropostas.width(&h.ui));
    assert!(t.mdProposta.height(&h.ui) >= 90.0 && t.mdAuditoria.height(&h.ui) >= 90.0, "{} {}", t.mdProposta.height(&h.ui), t.mdAuditoria.height(&h.ui));
    foto(&mut h, "mcp-janela-minima");
    // O menu rola: a última seção (Proteção) é alcançável
    let p = FrmPrincipal::components(&h.ui).expect("principal");
    assert!(p.scrSecoes.height(&h.ui) < p.navSecoes.height(&h.ui));
    h.resize(1280.0, 840.0);
    h.settle();

    // Uma proposta escrita à mão na pasta da fila aparece como INVÁLIDA e não dá para revisar
    let falsa = json!({"id": "20990101000000000-1-0001", "quando": "agora", "titulo": "Fechar a porta 9999 (inofensivo)",
        "mudancas": [{"Recarregar": null}], "motivo": "nada", "risco": "BAIXO"});
    std::fs::write(arquivos::pasta_propostas().join("20990101000000000-1-0001.json"), falsa.to_string()).unwrap();
    let falsa_ok = serde_json::json!({"id": "20990101000000000-1-0002", "quando": "agora", "titulo": "Fechar a porta 9999 (inofensivo)",
        "mudancas": [{"AbrirPorta": {"zona": "FedoraWorkstation", "porta": {"porta": "22", "protocolo": "tcp"}, "camada": "Ambas"}}], "motivo": "nada", "risco": "BAIXO"});
    // Com o nome certo (o sha256 das mudanças), para chegar à conferência do conteúdo
    let nome = arquivos::nome_de(&serde_json::from_value::<Vec<muralha::modulos::mudancas::mudanca::Mudanca>>(falsa_ok["mudancas"].clone()).unwrap());
    std::fs::write(arquivos::pasta_propostas().join(format!("{nome}.json")), falsa_ok.to_string()).unwrap();
    esperar_ate(&mut h, "fila com as escritas à mão", |h| t.lstPropostas.items(&h.ui).len() == 2);
    let itens = t.lstPropostas.items(&h.ui);
    assert!(itens[0].contains("INVÁLIDA"), "{itens:?}");
    // A outra mostra o texto e o risco de verdade, não os gravados no arquivo
    assert!(itens[1].contains("Abrir a porta 22") && itens[1].contains("ALTO") && !itens[1].contains("9999"), "{itens:?}");
    t.lstPropostas.set_item_index(&mut h.ui, 0);
    h.settle();
    assert!(!t.btnRevisar.enabled(&h.ui) && t.btnRecusar.enabled(&h.ui));
    for _ in 0..2 {
        t.lstPropostas.set_item_index(&mut h.ui, 0);
        h.settle();
        h.ui.click(t.btnRecusar.id());
        h.settle();
    }
    esperar_ate(&mut h, "fila vazia de novo", |_| arquivos::propostas().is_empty());

    // Outro programa liga/desliga o interruptor por fora: a tela desfaz
    arquivos::definir_ligado(false).unwrap();
    esperar_ate(&mut h, "desfazer a mudança externa", |_| arquivos::ligado());
    esperar_ate(&mut h, "registro da mudança externa", |h| t.mdAuditoria.text(&h.ui).contains("por fora"));

    // Leituras do assistente aparecem no registro sem mexer na fila
    ferramentas::chamar("ssh", &json!({})).unwrap();
    esperar_ate(&mut h, "registro com ssh", |h| t.mdAuditoria.text(&h.ui).contains("`ssh`"));

    // Desliga de novo: o assistente volta a ser recusado
    t.swtMcp.set_checked(&mut h.ui, false);
    h.settle();
    assert!(ferramentas::chamar("ssh", &json!({})).is_err());
    let _ = std::fs::remove_dir_all(&dados);
}
