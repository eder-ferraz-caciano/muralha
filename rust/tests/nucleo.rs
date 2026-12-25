//! Testes do núcleo: tudo contra o firewall falso. O único teste que toca o D-Bus real só lê
//! (e fica marcado `#[ignore]`: `cargo test -- --ignored leitura_real`).

use muralha::modulos::firewall::falso::FirewallFalso;
use muralha::modulos::firewall::modelo::{Camada, Porta};
use muralha::modulos::firewall::porta::{Firewall, aplicar_lote};
use muralha::modulos::mudancas::mudanca::{Mudanca, inverso_do_lote};
use muralha::modulos::mudancas::risco::risco;
use muralha::modulos::mudancas::validacao::{ler_interface, ler_porta, ler_source, source_privada};
use muralha::modulos::presets::presets::montar;
use muralha::modulos::saude::exposicao::{Alcance, Nivel, alcance, analisar, resumir};

// #region Saúde
// O PC de exemplo: wifi na internet, 192.168.50.0/24 em casa, docker em contêineres
#[test]
fn alcance_das_zonas_do_exemplo() {
    let e = FirewallFalso::exemplo().estado;
    assert_eq!(
        alcance(&e, e.zona("FedoraWorkstation").unwrap()),
        Alcance::Internet
    );
    assert_eq!(alcance(&e, e.zona("home").unwrap()), Alcance::RedeDeCasa);
    assert_eq!(alcance(&e, e.zona("docker").unwrap()), Alcance::Conteineres);
    assert_eq!(alcance(&e, e.zona("public").unwrap()), Alcance::Inativa);
}

// Hoje nada de ALTO/CRÍTICO vindo da internet; o SSH de casa aparece como MÉDIO
#[test]
fn saude_do_estado_atual() {
    let e = FirewallFalso::exemplo().estado;
    let achados = analisar(&e);
    assert!(
        achados.iter().all(|a| a.nivel > Nivel::Alto),
        "{achados:#?}"
    );
    assert!(
        achados
            .iter()
            .any(|a| a.titulo.contains("SSH aberto para a rede de casa"))
    );
    let r = resumir(&e);
    assert_eq!(r.internet, vec!["dhcpv6-client", "mdns"]);
    assert!(r.casa.contains(&"1025-65535/tcp".to_string()));
}

// Abrir uma porta na zona da internet vira alerta ALTO
#[test]
fn porta_na_internet_gera_alerta() {
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::AbrirPorta {
        zona: "FedoraWorkstation".into(),
        porta: Porta::nova("8080", "tcp"),
        camada: Camada::Runtime,
    })
    .unwrap();
    let achados = analisar(&fw.estado);
    assert_eq!(achados[0].nivel, Nivel::Alto);
    assert!(achados[0].titulo.contains("8080/tcp"));
    // Só no runtime: também aparece a diferença com o permanente
    assert!(
        achados
            .iter()
            .any(|a| a.titulo.contains("diferente do permanente"))
    );
}

// Wifi na zona trusted (ACCEPT) é CRÍTICO, e o risco da mudança também
#[test]
fn trusted_na_internet_e_critico() {
    let mut fw = FirewallFalso::exemplo();
    let m = Mudanca::MoverInterface {
        interface: "wlp2s0".into(),
        de: "FedoraWorkstation".into(),
        para: "trusted".into(),
        camada: Camada::Runtime,
    };
    assert_eq!(risco(&fw.estado, &m).nivel, Nivel::Critico);
    fw.aplicar(&m).unwrap();
    assert_eq!(analisar(&fw.estado)[0].nivel, Nivel::Critico);
}
// #endregion

// #region Mudanças e desfazer
// Abrir e desfazer volta ao estado inicial, nas duas camadas
#[test]
fn desfazer_volta_ao_inicio() {
    let mut fw = FirewallFalso::exemplo();
    let inicio = fw.estado.clone();
    let lote = vec![
        Mudanca::AbrirPorta {
            zona: "home".into(),
            porta: Porta::nova("80", "tcp"),
            camada: Camada::Ambas,
        },
        Mudanca::MoverSource {
            source: "10.0.0.0/8".into(),
            de: "".into(),
            para: "home".into(),
            camada: Camada::Ambas,
        },
        Mudanca::Panico { ligar: true },
    ];
    aplicar_lote(&mut fw, &lote).unwrap();
    assert!(fw.estado.panico);
    aplicar_lote(&mut fw, &inverso_do_lote(&lote).unwrap()).unwrap();
    assert_eq!(fw.estado, inicio);
}

// Falha no meio do lote desfaz o que já tinha ido
#[test]
fn lote_com_falha_e_revertido() {
    let mut fw = FirewallFalso::exemplo();
    let inicio = fw.estado.clone();
    fw.falhar_na = Some(1);
    let lote = vec![
        Mudanca::AbrirServico {
            zona: "home".into(),
            servico: "http".into(),
            camada: Camada::Runtime,
        },
        Mudanca::AbrirServico {
            zona: "home".into(),
            servico: "https".into(),
            camada: Camada::Runtime,
        },
    ];
    let erro = aplicar_lote(&mut fw, &lote).unwrap_err();
    assert!(erro.contains("passo 2 de 2"), "{erro}");
    assert_eq!(fw.estado, inicio);
}

// Recarregar não tem desfazer
#[test]
fn recarregar_sem_inverso() {
    assert!(Mudanca::Recarregar.inverso().is_none());
    assert!(inverso_do_lote(&[Mudanca::Panico { ligar: true }, Mudanca::Recarregar]).is_none());
}

// Abrir a mesma porta duas vezes dá o erro do firewalld
#[test]
fn porta_repetida_recusa() {
    let mut fw = FirewallFalso::exemplo();
    let m = Mudanca::AbrirPorta {
        zona: "home".into(),
        porta: Porta::nova("1025-65535", "tcp"),
        camada: Camada::Runtime,
    };
    assert!(fw.aplicar(&m).unwrap_err().contains("ALREADY_ENABLED"));
}
// #endregion

// #region Validação
// Portas, faixas e lixo
#[test]
fn validacao_de_porta() {
    assert_eq!(ler_porta(" 8080 ", "tcp").unwrap().texto(), "8080/tcp");
    assert_eq!(
        ler_porta("3000-3010", "udp").unwrap().texto(),
        "3000-3010/udp"
    );
    for ruim in [
        "",
        "0",
        "65536",
        "22; rm -rf",
        "-1",
        "10-5",
        "abc",
        "080x",
    ] {
        assert!(ler_porta(ruim, "tcp").is_err(), "{ruim}");
    }
    assert!(ler_porta("22", "icmp").is_err());
    // Faixa de um número só vira a porta única (o firewalld aceita)
    assert_eq!(ler_porta("3000-3000", "tcp").unwrap().porta, "3000");
}

// Origens e interfaces
#[test]
fn validacao_de_source_e_interface() {
    assert_eq!(ler_source("192.168.50.0/24").unwrap(), "192.168.50.0/24");
    assert_eq!(ler_source("fd00::/8").unwrap(), "fd00::/8");
    for ruim in ["192.168.50.0/33", "999.1.1.1", "x", "1.1.1.1/", "--help"] {
        assert!(ler_source(ruim).is_err(), "{ruim}");
    }
    assert!(source_privada("192.168.50.0/24"));
    assert!(source_privada("10.1.2.3"));
    assert!(!source_privada("8.8.8.8"));
    assert!(!source_privada("192.0.0.0/2"));
    assert!(ler_interface("wlp2s0").is_ok());
    assert!(ler_interface("-x").is_err());
    assert!(ler_interface("a b").is_err());
}
// #endregion

// #region Presets
// A porta de dev vai para a zona de casa; a já coberta pela faixa é recusada
#[test]
fn preset_porta_de_dev() {
    let e = FirewallFalso::exemplo().estado;
    let erro = montar("porta-dev-casa", &e, "5173").unwrap_err();
    assert!(erro.contains("já está liberada"), "{erro}");
    let lote = montar("porta-dev-casa", &e, "80").unwrap();
    assert_eq!(
        lote,
        vec![Mudanca::AbrirPorta {
            zona: "home".into(),
            porta: Porta::nova("80", "tcp"),
            camada: Camada::Ambas,
        }]
    );
    assert!(montar("porta-dev-casa", &e, "abc").is_err());
}

// Fechar a internet: nada a fazer hoje; com ssh e porta abertos, tira os dois
#[test]
fn preset_fechar_internet() {
    let mut fw = FirewallFalso::exemplo();
    assert!(montar("fechar-internet", &fw.estado, "").is_err());
    fw.aplicar(&Mudanca::AbrirServico {
        zona: "FedoraWorkstation".into(),
        servico: "ssh".into(),
        camada: Camada::Ambas,
    })
    .unwrap();
    fw.aplicar(&Mudanca::AbrirPorta {
        zona: "FedoraWorkstation".into(),
        porta: Porta::nova("8080", "tcp"),
        camada: Camada::Ambas,
    })
    .unwrap();
    let lote = montar("fechar-internet", &fw.estado, "").unwrap();
    assert_eq!(lote.len(), 2);
    aplicar_lote(&mut fw, &lote).unwrap();
    assert!(analisar(&fw.estado).iter().all(|a| a.nivel > Nivel::Alto));
}
// #endregion

// #region Leitura real (só consulta)
// Lê o firewalld de verdade, sem escrever nada
#[test]
#[ignore]
fn leitura_real() {
    let fw = muralha::modulos::firewall::dbus::FirewallDbus::conectar().unwrap();
    let e = fw.ler().unwrap();
    println!("{} zonas, padrão {}", e.zonas.len(), e.zona_padrao);
    let home = e.zona("home").unwrap();
    println!("home runtime: {:?}", home.runtime);
    println!("home permanente: {:?}", home.permanente);
    for a in analisar(&e) {
        println!("[{}] {} — {}", a.nivel.nome(), a.titulo, a.texto);
    }
    assert!(!e.servicos_conhecidos.is_empty());
}

// O adaptador real recusa escrita no build de depuração
#[test]
#[ignore]
fn escrita_real_bloqueada_no_debug() {
    let mut fw = muralha::modulos::firewall::dbus::FirewallDbus::conectar().unwrap();
    // SEM a variável de liberação: precisa recusar antes de ir ao D-Bus
    assert!(std::env::var("MURALHA_PERMITIR_ESCRITA").is_err());
    let erro = fw.aplicar(&Mudanca::Panico { ligar: true }).unwrap_err();
    assert!(erro.contains("bloqueada"), "{erro}");
}
// #endregion

// #region Correções da rodada 1 do QA
use muralha::modulos::mudancas::precondicao::lote_aplicavel;

// Wifi para uma zona que libera ssh/portas é ALTO; origem da internet na trusted é CRÍTICO
#[test]
fn riscos_de_exposicao_corrigidos() {
    let e = FirewallFalso::exemplo().estado;
    let wifi_casa = Mudanca::MoverInterface {
        interface: "wlp2s0".into(),
        de: "FedoraWorkstation".into(),
        para: "home".into(),
        camada: Camada::Runtime,
    };
    assert_eq!(risco(&e, &wifi_casa).nivel, Nivel::Critico);
    let mundo = |s: &str, z: &str| Mudanca::MoverSource {
        source: s.into(),
        de: "".into(),
        para: z.into(),
        camada: Camada::Runtime,
    };
    assert_eq!(
        risco(&e, &mundo("0.0.0.0/0", "trusted")).nivel,
        Nivel::Critico
    );
    assert_eq!(risco(&e, &mundo("::/0", "trusted")).nivel, Nivel::Critico);
    assert_eq!(
        risco(&e, &mundo("10.0.0.0/8", "trusted")).nivel,
        Nivel::Alto
    );
}

// Fechar a internet tira o wifi da trusted; desligar o pânico herda o pior risco
#[test]
fn preset_e_panico_com_trusted() {
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::MoverInterface {
        interface: "wlp2s0".into(),
        de: "FedoraWorkstation".into(),
        para: "trusted".into(),
        camada: Camada::Ambas,
    })
    .unwrap();
    fw.aplicar(&Mudanca::Panico { ligar: true }).unwrap();
    assert!(analisar(&fw.estado).iter().filter(|a| !a.titulo.starts_with("Modo pânico")).all(|a| a.nivel > Nivel::Alto));
    assert_eq!(
        risco(&fw.estado, &Mudanca::Panico { ligar: false }).nivel,
        Nivel::Critico
    );
    fw.aplicar(&Mudanca::Panico { ligar: false }).unwrap();
    for id in ["fechar-internet", "ssh-so-casa"] {
        assert!(montar(id, &fw.estado, "").is_ok(), "{id}");
    }
    let lote = montar("fechar-internet", &fw.estado, "").unwrap();
    aplicar_lote(&mut fw, &lote).unwrap();
    assert!(analisar(&fw.estado).iter().all(|a| a.nivel > Nivel::Alto));
}

// Desfazer o que já sumiu é recusado antes de ir ao firewall
#[test]
fn precondicoes() {
    let e = FirewallFalso::exemplo().estado;
    let fechar = Mudanca::FecharPorta {
        zona: "home".into(),
        porta: Porta::nova("8080", "tcp"),
        camada: Camada::Ambas,
    };
    assert!(lote_aplicavel(&e, &[fechar]).is_err());
    assert!(lote_aplicavel(&e, &[Mudanca::Panico { ligar: false }]).is_err());
    let abrir = Mudanca::AbrirPorta {
        zona: "home".into(),
        porta: Porta::nova("80", "tcp"),
        camada: Camada::Ambas,
    };
    assert!(lote_aplicavel(&e, &[abrir.clone(), abrir.inverso().unwrap()]).is_ok());
    assert!(lote_aplicavel(&e, &[abrir.clone(), abrir]).is_err());
}
// #endregion

// #region Correções da rodada 2 do QA
use muralha::modulos::mudancas::risco::risco_do_lote;

// O preset de dev fecha a mesma porta na internet; fechar tudo não pede ciência à toa
#[test]
fn rodada2_presets_e_risco_do_lote() {
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::AbrirPorta {
        zona: "FedoraWorkstation".into(),
        porta: Porta::nova("80", "tcp"),
        camada: Camada::Ambas,
    })
    .unwrap();
    let lote = montar("porta-dev-casa", &fw.estado, "80").unwrap();
    aplicar_lote(&mut fw, &lote).unwrap();
    assert!(analisar(&fw.estado).iter().all(|a| a.nivel > Nivel::Alto));

    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::AbrirPorta {
        zona: "FedoraWorkstation".into(),
        porta: Porta::nova("80", "tcp"),
        camada: Camada::Ambas,
    })
    .unwrap();
    fw.aplicar(&Mudanca::MoverInterface {
        interface: "wlp2s0".into(),
        de: "FedoraWorkstation".into(),
        para: "trusted".into(),
        camada: Camada::Ambas,
    })
    .unwrap();
    let lote = montar("fechar-internet", &fw.estado, "").unwrap();
    let (pior, _) = risco_do_lote(&fw.estado, &lote);
    assert!(pior > Nivel::Alto, "{pior:?}");
    assert_eq!(
        muralha::modulos::mudancas::validacao::ler_source("192.168.50.5/24").unwrap(),
        "192.168.50.0/24"
    );
}
// #endregion

// QA 3: preset de dev fecha na internet mesmo se a faixa da casa já cobre a porta
#[test]
fn preset_dev_fecha_internet_com_faixa_da_casa() {
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::AbrirPorta {
        zona: "FedoraWorkstation".into(),
        porta: Porta::nova("5173", "tcp"),
        camada: Camada::Ambas,
    })
    .unwrap();
    let lote = montar("porta-dev-casa", &fw.estado, "5173").unwrap();
    assert_eq!(lote.len(), 1);
    assert!(matches!(lote[0], Mudanca::FecharPorta { .. }));
}

// QA 3: faixa enorme na internet é CRÍTICO; porta coberta por faixa avisa redundância
#[test]
fn faixa_enorme_e_porta_redundante() {
    let e = FirewallFalso::exemplo().estado;
    let enorme = Mudanca::AbrirPorta {
        zona: "FedoraWorkstation".into(),
        porta: Porta::nova("1-65535", "tcp"),
        camada: Camada::Runtime,
    };
    assert_eq!(risco(&e, &enorme).nivel, Nivel::Critico);
    let redundante = Mudanca::AbrirPorta {
        zona: "home".into(),
        porta: Porta::nova("2000", "tcp"),
        camada: Camada::Runtime,
    };
    assert!(risco(&e, &redundante).texto.contains("redundante"));
}

// #region USB
// A regra do USBGuard vira dispositivo (nome com espaço, interfaces em chaves)
#[test]
fn usb_le_regra_do_usbguard() {
    use muralha::modulos::usb::modelo::Politica;
    use muralha::modulos::usb::usbguard::ler_regra;
    let d = ler_regra(
        5,
        r#"allow id 046d:c52b serial "" name "USB Receiver" hash "abc" parent-hash "def" via-port "1-3" with-interface { 03:01:01 03:01:02 } with-connect-type "hotplug""#,
    )
    .unwrap();
    assert_eq!(d.id, 5);
    assert_eq!(d.nome, "USB Receiver");
    assert_eq!(d.codigo, "046d:c52b");
    assert_eq!(d.porta, "1-3");
    assert_eq!(d.politica, Politica::Permitir);
    assert!(d.hid());
    assert!(d.tipo().contains("teclado") && d.tipo().contains("mouse"));
    let um = ler_regra(9, r#"block id 0781:5567 name "Cruzer" with-interface 08:06:50"#).unwrap();
    assert!(um.armazenamento() && !um.hid());
    assert!(ler_regra(1, "lixo").is_none());
}

// Riscos: BadUSB é CRÍTICO, HID novo ALTO, pendrive uma vez BAIXO, bloquear HID em uso CRÍTICO
#[test]
fn usb_riscos() {
    use muralha::modulos::usb::modelo::Politica::*;
    let e = FirewallFalso::exemplo().estado;
    let m = |id, de, para, permanente| Mudanca::Usb { id, nome: "x".into(), de, para, permanente };
    assert_eq!(risco(&e, &m(8, Bloquear, Permitir, false)).nivel, Nivel::Critico);
    assert_eq!(risco(&e, &m(7, Bloquear, Permitir, false)).nivel, Nivel::Baixo);
    assert_eq!(risco(&e, &m(7, Bloquear, Permitir, true)).nivel, Nivel::Medio);
    assert_eq!(risco(&e, &m(1, Permitir, Bloquear, false)).nivel, Nivel::Critico);
    assert_eq!(risco(&e, &m(2, Permitir, Bloquear, false)).nivel, Nivel::Baixo);
}

// Trava: nunca bloquear o último teclado/mouse; aplicar e desfazer na simulação
#[test]
fn usb_trava_e_desfazer() {
    use muralha::modulos::mudancas::precondicao::aplicavel;
    use muralha::modulos::usb::modelo::Politica::*;
    let mut fw = FirewallFalso::exemplo();
    let bloquear = |id| Mudanca::Usb { id, nome: "x".into(), de: Permitir, para: Bloquear, permanente: false };
    // Há 2 HIDs permitidos (1 e 3): o primeiro pode, o segundo não
    assert!(aplicavel(&fw.estado, &bloquear(1)).is_ok());
    fw.aplicar(&bloquear(1)).unwrap();
    let erro = aplicavel(&fw.estado, &bloquear(3)).unwrap_err();
    assert!(erro.contains("último"), "{erro}");
    // Desfazer volta o 1
    fw.aplicar(&bloquear(1).inverso().unwrap()).unwrap();
    assert_eq!(fw.estado.usb.dispositivo(1).unwrap().politica, Permitir);
    // Permitir sempre põe na lista
    fw.aplicar(&Mudanca::Usb { id: 7, nome: "p".into(), de: Bloquear, para: Permitir, permanente: true }).unwrap();
    assert!(fw.estado.usb.dispositivo(7).unwrap().na_lista);
}
// #endregion

// QA USB 1: o BadUSB permitido não conta como teclado; bloqueá-lo não é "teclado em uso"
#[test]
fn usb_badusb_nao_e_teclado_confiavel() {
    use muralha::modulos::mudancas::precondicao::aplicavel;
    use muralha::modulos::usb::modelo::Politica::*;
    let mut fw = FirewallFalso::exemplo();
    let m = |id, de, para| Mudanca::Usb { id, nome: "x".into(), de, para, permanente: false };
    fw.aplicar(&m(8, Bloquear, Permitir)).unwrap();
    fw.aplicar(&m(3, Permitir, Bloquear)).unwrap();
    // Sobram o receptor (1) e o BadUSB (8): o receptor é o último confiável
    assert!(aplicavel(&fw.estado, &m(1, Permitir, Bloquear)).is_err());
    assert_eq!(risco(&fw.estado, &m(8, Permitir, Bloquear)).nivel, Nivel::Baixo);
}

// QA USB 2: bloquear o que foi permitido "uma vez" não é permanente, e o desfazer não vira "sempre"
#[test]
fn usb_desfazer_nao_aumenta_permissao() {
    use muralha::modulos::usb::modelo::Politica::*;
    let m = Mudanca::Usb { id: 7, nome: "p".into(), de: Permitir, para: Bloquear, permanente: false };
    match m.inverso().unwrap() {
        Mudanca::Usb { para, permanente, .. } => assert!(para == Permitir && !permanente),
        _ => unreachable!(),
    }
}

// #region SSH
// Ligar o SSH: MÉDIO com o ssh só na casa, ALTO se a zona da internet libera; desfazer volta
#[test]
fn ssh_risco_e_desfazer() {
    use muralha::modulos::mudancas::precondicao::aplicavel;
    let mut fw = FirewallFalso::exemplo();
    let ligar = Mudanca::Ssh { ligar: true, no_boot: false };
    assert_eq!(risco(&fw.estado, &ligar).nivel, Nivel::Medio);
    assert!(risco(&fw.estado, &ligar).texto.contains("SENHA"));
    fw.aplicar(&Mudanca::AbrirServico { zona: "FedoraWorkstation".into(), servico: "ssh".into(), camada: Camada::Runtime }).unwrap();
    assert_eq!(risco(&fw.estado, &ligar).nivel, Nivel::Critico);
    fw.aplicar(&ligar).unwrap();
    assert!(fw.estado.ssh.ativo);
    assert!(aplicavel(&fw.estado, &ligar).is_err());
    fw.aplicar(&ligar.inverso().unwrap()).unwrap();
    assert!(!fw.estado.ssh.ativo);
}

// As portas em LISTEN de um /proc/net/tcp
#[test]
fn ssh_le_proc_net_tcp() {
    use muralha::modulos::ssh::systemd::portas_escutando;
    let t = "  sl  local_address rem_address   st\n   0: 00000000:0016 00000000:0000 0A 0\n   1: 0100007F:1F90 0100007F:9C40 01 0\n";
    assert_eq!(portas_escutando(t), vec![22]);
}
// #endregion

// QA SSH 3: o desfazer volta exatamente ao estado anterior (agora e boot)
#[test]
fn ssh_desfazer_volta_ao_estado_anterior() {
    use muralha::modulos::ssh::modelo::AlvoSsh;
    let a = |ativo, no_boot| AlvoSsh { ativo, no_boot };
    let mut fw = FirewallFalso::exemplo();
    fw.estado.ssh.no_boot = true;
    let ligar = Mudanca::SshDefinir { de: a(false, true), para: a(true, true) };
    fw.aplicar(&ligar).unwrap();
    fw.aplicar(&ligar.inverso().unwrap()).unwrap();
    assert_eq!(fw.estado.ssh.alvo(), a(false, true));
    // Ligado só agora, desligado de vez, desfeito: não passa a ligar no boot
    fw.estado.ssh.no_boot = false;
    fw.aplicar(&Mudanca::SshDefinir { de: a(false, false), para: a(true, false) }).unwrap();
    let desligar = Mudanca::SshDefinir { de: a(true, false), para: a(false, false) };
    fw.aplicar(&desligar).unwrap();
    let volta = desligar.inverso().unwrap();
    assert!(!volta.descricao().contains("passar a ligar sozinho"));
    fw.aplicar(&volta).unwrap();
    assert_eq!(fw.estado.ssh.alvo(), a(true, false));
}

// QA SSH 5: a porta 22/tcp na internet conta como SSH (Saúde e preset "só casa")
#[test]
fn porta_22_na_internet_e_ssh() {
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::AbrirPorta { zona: "FedoraWorkstation".into(), porta: Porta::nova("22", "tcp"), camada: Camada::Runtime }).unwrap();
    let achados = analisar(&fw.estado);
    assert!(achados.iter().any(|a| a.titulo.contains("SSH")), "{:?}", achados.iter().map(|a| &a.titulo).collect::<Vec<_>>());
    let lote = montar("ssh-so-casa", &fw.estado, "").unwrap();
    assert!(lote.iter().any(|m| matches!(m, Mudanca::FecharPorta { zona, .. } if zona == "FedoraWorkstation")));
}

// QA SSH 6: fechar uma faixa avisa que todas as portas dela caem
#[test]
fn fechar_faixa_avisa() {
    let e = FirewallFalso::exemplo().estado;
    let m = Mudanca::FecharPorta { zona: "home".into(), porta: Porta::nova("20-30", "tcp"), camada: Camada::Runtime };
    let r = risco(&e, &m);
    assert_eq!(r.nivel, Nivel::Medio);
    assert!(r.texto.contains("FAIXA INTEIRA"));
}

// QA SSH 7: o preset de dev tira o serviço da internet que expõe a mesma porta
#[test]
fn preset_dev_tira_servico_da_internet() {
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::AbrirServico { zona: "FedoraWorkstation".into(), servico: "https".into(), camada: Camada::Runtime }).unwrap();
    let lote = montar("porta-dev-casa", &fw.estado, "443").unwrap();
    assert!(lote.iter().any(|m| matches!(m, Mudanca::FecharServico { servico, .. } if servico == "https")));
}

// #region Proteção
// A nota: o Samba ligado tem ação de desligar (com desfazer); o disco sem LUKS é MÉDIO
#[test]
fn protecao_nota_e_acao() {
    use muralha::modulos::protecao::nota::avaliar;
    let mut fw = FirewallFalso::exemplo();
    let (nota, itens) = avaliar(&fw.estado);
    assert!(nota < 100);
    assert!(itens.iter().any(|i| i.titulo.contains("disco") && i.nivel == Nivel::Medio));
    let samba = itens.iter().find(|i| i.titulo == "Samba ligado").expect("Samba");
    let lote = samba.acao.clone().unwrap().1;
    aplicar_lote(&mut fw, &lote).unwrap();
    let (nota2, itens2) = avaliar(&fw.estado);
    assert!(nota2 > nota);
    assert!(!itens2.iter().any(|i| i.titulo == "Samba ligado"));
    aplicar_lote(&mut fw, &inverso_do_lote(&lote).unwrap()).unwrap();
    assert!(fw.estado.protecao.compartilhamento("smb.service").unwrap().ativo);
}

// Programa escutando na porta que a internet alcança vira ALTO com ação de fechar
#[test]
fn protecao_escuta_exposta() {
    use muralha::modulos::protecao::nota::avaliar;
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::AbrirPorta { zona: "FedoraWorkstation".into(), porta: Porta::nova("5173", "tcp"), camada: Camada::Ambas }).unwrap();
    let (_, itens) = avaliar(&fw.estado);
    let i = itens.iter().find(|i| i.titulo.contains("Porta 5173")).expect("item 5173");
    assert_eq!(i.nivel, Nivel::Alto);
    assert!(matches!(i.acao.as_ref().unwrap().1[0], Mudanca::FecharPorta { .. }));
}

// /proc/net/tcp e udp: LISTEN, só local e o dono pelo inode
#[test]
fn protecao_le_tabela() {
    use muralha::modulos::protecao::leitura::ler_tabela;
    let mut donos = std::collections::HashMap::new();
    donos.insert(555u64, "node".to_string());
    let t = "sl local rem st tx rx tr retr uid timeout inode\n0: 00000000:1435 00000000:0000 0A 0 0 0 1000 0 555\n1: 0100007F:0277 00000000:0000 0A 0 0 0 0 0 777\n2: 00000000:0050 0100007F:1234 01 0 0 0 0 0 888\n";
    let v = ler_tabela(t, "tcp", &donos);
    assert_eq!(v.len(), 2);
    assert_eq!((v[0].porta, v[0].so_local, v[0].processo.as_str()), (5173, false, "node"));
    assert_eq!((v[1].porta, v[1].so_local, v[1].processo.as_str()), (631, true, "do sistema"));
}
// #endregion

// QA Proteção 1: SSH ligado vira item com desligar; porta exposta vira um item só
#[test]
fn protecao_ssh_e_sem_duplicata() {
    use muralha::modulos::protecao::nota::avaliar;
    let mut fw = FirewallFalso::exemplo();
    let de = fw.estado.ssh.alvo();
    fw.aplicar(&Mudanca::SshDefinir { de, para: muralha::modulos::ssh::modelo::AlvoSsh { ativo: true, no_boot: false } }).unwrap();
    fw.aplicar(&Mudanca::AbrirPorta { zona: "FedoraWorkstation".into(), porta: Porta::nova("5173", "tcp"), camada: Camada::Ambas }).unwrap();
    let (_, itens) = avaliar(&fw.estado);
    assert!(itens.iter().any(|i| i.titulo == "Servidor SSH ligado" && i.acao.is_some()));
    assert_eq!(itens.iter().filter(|i| i.titulo.contains("5173")).count(), 1);
    assert!(fw.estado.protecao.escutando.iter().any(|e| e.porta == 22));
}

// QA Proteção 2: o Avahi desligado tira a 5353; SSH desligado não pesa na nota
#[test]
fn protecao_avahi_e_ssh_desligado() {
    use muralha::modulos::protecao::nota::avaliar;
    let mut fw = FirewallFalso::exemplo();
    let (_, itens) = avaliar(&fw.estado);
    assert!(!itens.iter().any(|i| i.titulo.contains("SSH")));
    let lote = itens.iter().find(|i| i.titulo.starts_with("Avahi")).unwrap().acao.clone().unwrap().1;
    aplicar_lote(&mut fw, &lote).unwrap();
    assert!(!fw.estado.protecao.escutando.iter().any(|e| e.porta == 5353));
}

// QA Proteção 4: SSH exposto vira um item ALTO só, com ação
#[test]
fn protecao_ssh_exposto_sem_dobro() {
    use muralha::modulos::protecao::nota::avaliar;
    let mut fw = FirewallFalso::exemplo();
    let de = fw.estado.ssh.alvo();
    fw.aplicar(&Mudanca::SshDefinir { de, para: muralha::modulos::ssh::modelo::AlvoSsh { ativo: true, no_boot: false } }).unwrap();
    fw.aplicar(&Mudanca::AbrirServico { zona: "FedoraWorkstation".into(), servico: "ssh".into(), camada: Camada::Ambas }).unwrap();
    let (_, itens) = avaliar(&fw.estado);
    let altos: Vec<_> = itens.iter().filter(|i| matches!(i.nivel, Nivel::Alto | Nivel::Critico)).collect();
    assert_eq!(altos.len(), 1, "{:?}", altos.iter().map(|i| &i.titulo).collect::<Vec<_>>());
    assert!(altos[0].acao.is_some());
}

// QA Proteção 5: trusted com 0.0.0.0/0 tem ação; CRÍTICO sempre abaixo de ALTO
#[test]
fn protecao_trusted_com_acao_e_nota() {
    use muralha::modulos::protecao::nota::avaliar;
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::MoverSource { source: "0.0.0.0/0".into(), de: String::new(), para: "trusted".into(), camada: Camada::Runtime }).unwrap();
    let (nota, itens) = avaliar(&fw.estado);
    assert!(nota <= 20);
    assert!(itens.iter().find(|i| i.nivel == Nivel::Critico).unwrap().acao.is_some());
}

// QA Proteção 6: origem pública numa zona sai pela ação; pânico é ALTO com desligar
#[test]
fn protecao_origem_publica_e_panico() {
    use muralha::modulos::protecao::nota::avaliar;
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::MoverSource { source: "0.0.0.0/1".into(), de: String::new(), para: "home".into(), camada: Camada::Runtime }).unwrap();
    let lote = montar("fechar-internet", &fw.estado, "").unwrap();
    assert!(lote.iter().any(|m| matches!(m, Mudanca::MoverSource { source, .. } if source == "0.0.0.0/1")));
    assert!(!lote.iter().any(|m| matches!(m, Mudanca::FecharServico { zona, .. } if zona == "home")));
    fw.aplicar(&Mudanca::Panico { ligar: true }).unwrap();
    let (_, itens) = avaliar(&fw.estado);
    assert!(itens.iter().any(|i| i.nivel == Nivel::Alto && i.titulo.starts_with("Modo pânico") && i.acao.is_some()));
}

// QA Proteção 7: programa escutando atrás de origem pública: a ação tira a origem
#[test]
fn protecao_escuta_com_origem_publica() {
    use muralha::modulos::protecao::nota::avaliar;
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::MoverSource { source: "0.0.0.0/1".into(), de: String::new(), para: "home".into(), camada: Camada::Runtime }).unwrap();
    let (_, itens) = avaliar(&fw.estado);
    let i = itens.iter().find(|i| i.titulo.starts_with("Porta 5173")).expect("5173");
    let (rotulo, lote) = i.acao.clone().unwrap();
    assert!(rotulo.starts_with("Tirar a origem da internet 0.0.0.0/1 da zona home"), "{rotulo}");
    assert!(lote.iter().all(|m| matches!(m, Mudanca::MoverSource { .. })));
}

// QA Proteção 8: com origem pública na home, "SSH só pela rede de casa" tira a origem primeiro
#[test]
fn preset_ssh_casa_tira_origem_publica() {
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::MoverSource { source: "0.0.0.0/1".into(), de: String::new(), para: "home".into(), camada: Camada::Runtime }).unwrap();
    let lote = montar("ssh-so-casa", &fw.estado, "").unwrap();
    assert!(matches!(&lote[0], Mudanca::MoverSource { source, .. } if source == "0.0.0.0/1"));
}

// QA Proteção 11: liberar ssh na internet com o SSH ligado e sem chave é CRÍTICO na confirmação e na Saúde
#[test]
fn ssh_sem_chave_na_internet_critico() {
    let mut fw = FirewallFalso::exemplo();
    let de = fw.estado.ssh.alvo();
    fw.aplicar(&Mudanca::SshDefinir { de, para: muralha::modulos::ssh::modelo::AlvoSsh { ativo: true, no_boot: false } }).unwrap();
    let m = Mudanca::AbrirServico { zona: "FedoraWorkstation".into(), servico: "ssh".into(), camada: Camada::Ambas };
    assert_eq!(risco(&fw.estado, &m).nivel, Nivel::Critico);
    fw.aplicar(&m).unwrap();
    assert_eq!(analisar(&fw.estado)[0].nivel, Nivel::Critico);
}

// QA Proteção 13: mover a interface da internet para uma zona que libera o ssh, com SSH sem chave, é CRÍTICO
#[test]
fn mover_interface_ssh_sem_chave_critico() {
    let mut fw = FirewallFalso::exemplo();
    let de = fw.estado.ssh.alvo();
    fw.aplicar(&Mudanca::SshDefinir { de, para: muralha::modulos::ssh::modelo::AlvoSsh { ativo: true, no_boot: false } }).unwrap();
    let iface = fw.estado.zona("FedoraWorkstation").unwrap().runtime.interfaces[0].clone();
    let m = Mudanca::MoverInterface { interface: iface, de: "FedoraWorkstation".into(), para: "home".into(), camada: Camada::Runtime };
    assert_eq!(risco(&fw.estado, &m).nivel, Nivel::Critico);
}

// QA Proteção 14: ligar o SSH sem chave com a internet chegando é CRÍTICO
#[test]
fn ligar_ssh_sem_chave_com_internet_critico() {
    let mut fw = FirewallFalso::exemplo();
    fw.aplicar(&Mudanca::AbrirServico { zona: "FedoraWorkstation".into(), servico: "ssh".into(), camada: Camada::Ambas }).unwrap();
    let de = fw.estado.ssh.alvo();
    let m = Mudanca::SshDefinir { de, para: muralha::modulos::ssh::modelo::AlvoSsh { ativo: true, no_boot: false } };
    assert_eq!(risco(&fw.estado, &m).nivel, Nivel::Critico);
}

// QA 18: desligar o SSH com outro ponto crítico no PC não é crítico; fechar faixa só "agora" ajusta a camada
#[test]
fn desligar_ssh_e_camadas() {
    use muralha::modulos::mudancas::precondicao::ajustar_camadas;
    let mut fw = FirewallFalso::exemplo();
    let de = fw.estado.ssh.alvo();
    let ligado = muralha::modulos::ssh::modelo::AlvoSsh { ativo: true, no_boot: false };
    fw.aplicar(&Mudanca::SshDefinir { de, para: ligado }).unwrap();
    fw.aplicar(&Mudanca::AbrirPorta { zona: "FedoraWorkstation".into(), porta: Porta::nova("1-1024", "tcp"), camada: Camada::Runtime }).unwrap();
    let desligar = Mudanca::SshDefinir { de: ligado, para: muralha::modulos::ssh::modelo::AlvoSsh { ativo: false, no_boot: false } };
    assert!(risco(&fw.estado, &desligar).nivel > Nivel::Alto, "{:?}", risco(&fw.estado, &desligar));
    let lote = ajustar_camadas(&fw.estado, vec![Mudanca::FecharPorta { zona: "FedoraWorkstation".into(), porta: Porta::nova("1-1024", "tcp"), camada: Camada::Ambas }]);
    aplicar_lote(&mut fw, &lote).unwrap();
}
