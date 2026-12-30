//! Tela de USB: os dispositivos ligados (pelo USBGuard), permitir uma vez, sempre ou
//! bloquear, tudo pela confirmação comum. Também o aviso de dispositivo novo e a volta
//! automática quando um teclado/mouse é bloqueado (anti-autobloqueio).

#[allow(unused_imports)]
use aylis::prelude::handles::Handle;
use aylis::prelude::*;

use crate::compartilhado::texto::md;
use crate::compartilhado::{avisos, conexao, confirmacao, telas};
use crate::generated::{FrmPrincipal, FrmUsb};
use crate::modulos::firewall::modelo::Estado;
use crate::modulos::mudancas::mudanca::Mudanca;
use crate::modulos::usb::modelo::{Dispositivo, EstadoUsb, Politica};

/// Segundos até desfazer sozinho o bloqueio de um teclado/mouse.
pub const PRAZO_VOLTA: u32 = 60;

// #region Estado
/// A tela não guarda estado próprio: lê o último estado.
#[derive(Default)]
pub struct Data {}

thread_local! {
    // Os dispositivos já vistos (para avisar só do novo)
    static VISTOS: std::cell::RefCell<Option<Vec<u32>>> = const { std::cell::RefCell::new(None) };
    // O dispositivo do aviso de "novo" aberto agora
    static AVISO: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
    // O aviso de "novo" guardado enquanto a contagem do teclado usa a faixa
    static AVISO_GUARDADO: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
    // A volta automática: o inverso e os segundos que faltam
    static VOLTA: std::cell::RefCell<Option<(Mudanca, u32, u64)>> = const { std::cell::RefCell::new(None) };
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmUsb {
    // A seção apareceu: desenha com o último estado lido
    pub fn frmUsb_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(estado) = conexao::ultimo() {
            mostrar(ui, &estado);
        }
    }

    // Mostra o dispositivo escolhido
    pub fn lstUsb_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox, _value: String) {
        if let Some(estado) = conexao::ultimo() {
            mostrar_detalhe(ui, &estado.usb);
        }
    }

    // Bloquear o escolhido
    pub fn btnUsbBloquear_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        pedir_escolhido(ui, Politica::Bloquear, true);
    }

    // Permitir sempre (lista de permitidos)
    pub fn btnUsbSempre_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        pedir_escolhido(ui, Politica::Permitir, true);
    }

    // Permitir só até desconectar
    pub fn btnUsbUmaVez_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        pedir_escolhido(ui, Politica::Permitir, false);
    }
}
// #endregion

// #region Montagem
// O dispositivo escolhido na lista
fn escolhido<'a>(ui: &Ui, usb: &'a EstadoUsb) -> Option<&'a Dispositivo> {
    let t = FrmUsb::components(ui)?;
    usize::try_from(t.lstUsb.item_index(ui)).ok().and_then(|i| usb.dispositivos.get(i))
}

// A linha da lista: marca, nome e o que diz ser
fn linha(d: &Dispositivo) -> String {
    let marca = match d.politica {
        Politica::Permitir => "✓",
        _ => "✖",
    };
    let nome = if d.nome.is_empty() { d.codigo.as_str() } else { d.nome.as_str() };
    format!("{marca} {nome} · {} · {}", d.tipo(), d.politica.nome())
}

// Redesenha a lista e o detalhe
pub fn mostrar(ui: &mut Ui, estado: &Estado) {
    let Some(t) = FrmUsb::components(ui) else {
        return;
    };
    let usb = &estado.usb;
    conciliar(ui, usb);
    if !usb.disponivel {
        t.lblUsbEstado.set_text(ui, format!("✖ {}", usb.motivo));
        t.lstUsb.set_items(ui, &Vec::<String>::new());
        t.estUsb.set_visible(ui, false);
        t.mdUsb.set_visible(ui, true);
        t.lblUsbTitulo.set_text(ui, "Como ligar o controle de USB");
        t.mdUsb.set_text(ui, instalar());
        for b in [t.btnUsbBloquear, t.btnUsbSempre, t.btnUsbUmaVez] {
            b.set_enabled(ui, false);
        }
        return;
    }
    let bloqueados = usb.dispositivos.iter().filter(|d| d.politica != Politica::Permitir).count();
    t.lblUsbEstado.set_text(
        ui,
        format!(
            "USBGuard ligado: {} dispositivo(s) agora, {bloqueados} bloqueado(s). Dispositivo novo entra bloqueado até você permitir.",
            usb.dispositivos.len()
        )
        .replace("1 dispositivo(s)", "1 dispositivo")
        .replace(" 1 bloqueado(s)", " 1 bloqueado")
        .replace("(s)", "s"),
    );
    let antes = t.lstUsb.item_index(ui);
    let itens: Vec<String> = usb.dispositivos.iter().map(linha).collect();
    t.lstUsb.set_items(ui, &itens.iter().map(|s| crate::compartilhado::texto::item(s.as_ref())).collect::<Vec<String>>());
    let i = if antes >= 0 && (antes as usize) < itens.len() { antes } else if itens.is_empty() { -1 } else { 0 };
    t.lstUsb.set_item_index(ui, i);
    mostrar_detalhe(ui, usb);
}

// O detalhe do escolhido e os botões que fazem sentido
fn mostrar_detalhe(ui: &mut Ui, usb: &EstadoUsb) {
    let Some(t) = FrmUsb::components(ui) else {
        return;
    };
    let Some(d) = escolhido(ui, usb).cloned() else {
        t.lblUsbTitulo.set_text(ui, "");
        t.estUsb.set_title(ui, "Nenhum dispositivo");
        t.estUsb.set_text(ui, "Ligue um dispositivo USB para ele aparecer aqui.");
        t.estUsb.set_visible(ui, true);
        t.mdUsb.set_visible(ui, false);
        for b in [t.btnUsbBloquear, t.btnUsbSempre, t.btnUsbUmaVez] {
            b.set_enabled(ui, false);
        }
        return;
    };
    t.estUsb.set_visible(ui, false);
    t.mdUsb.set_visible(ui, true);
    t.lblUsbTitulo.set_text(ui, if d.nome.is_empty() { d.codigo.clone() } else { d.nome.clone() });
    let mut texto = format!(
        "- **Diz ser:** {}\n- **Estado:** {}{}\n- **Identificação do modelo:** `{}`\n- **Entrada USB do PC:** `{}`\n- **Número de controle:** {}\n",
        md(&d.tipo()),
        d.politica.nome(),
        match (d.na_lista, d.politica) {
            (true, Politica::Permitir) => " (na lista de permitidos)",
            (true, _) => " por agora (está na lista: volta a ser permitido quando religar)",
            _ => "",
        },
        md(&d.codigo),
        md(&d.porta),
        d.id
    );
    if d.hid() && d.armazenamento() {
        texto += "\n▲▲ **Atenção:** um pendrive que também diz ser teclado é o golpe \"BadUSB\": ele pode digitar comandos sozinho.\n";
    }
    if d.entrada_confiavel() && d.politica == Politica::Permitir {
        texto += "\n• Este é um teclado/mouse. Bloquear pede confirmação forte e se desfaz sozinho em 60 s, a não ser que você clique em \"Manter bloqueado\" (com outro teclado ou mouse).\n";
    }
    t.mdUsb.set_text(ui, texto);
    t.btnUsbUmaVez.set_enabled(ui, d.politica != Politica::Permitir);
    t.btnUsbSempre.set_enabled(ui, !(d.politica == Politica::Permitir && d.na_lista));
    t.btnUsbBloquear.set_enabled(ui, d.politica == Politica::Permitir);
    // Dicas que explicam por que um botão está desligado
    let permitido = d.politica == Politica::Permitir;
    t.btnUsbUmaVez.set_hint(ui, if permitido { "Já está permitido" } else { "Permite até ele ser desligado ou o PC reiniciar" });
    t.btnUsbSempre.set_hint(ui, if permitido && d.na_lista { "Já está permitido sempre" } else { "Permite e lembra deste dispositivo nas próximas vezes" });
    t.btnUsbBloquear.set_hint(ui, if permitido { "Bloqueia o dispositivo (com confirmação)" } else { "Já está bloqueado" });
}

// Como ligar o USBGuard: só os comandos do que ainda falta neste PC
fn instalar() -> String {
    let existe = |nomes: &[&str]| nomes.iter().any(|n| ["/usr/sbin", "/usr/bin"].iter().any(|d| std::path::Path::new(d).join(n).exists()));
    let daemon = existe(&["usbguard-daemon"]);
    let dbus = existe(&["usbguard-dbus"]);
    let politica = std::path::Path::new("/etc/usbguard/rules.conf").metadata().is_ok_and(|m| m.len() > 0);
    let faltam: Vec<&str> = [(!daemon, "usbguard"), (!dbus, "usbguard-dbus")].into_iter().filter(|(f, _)| *f).map(|(_, n)| n).collect();
    let mut cmds = Vec::new();
    if !faltam.is_empty() {
        cmds.push(format!("sudo dnf install {}", faltam.join(" ")));
    }
    if !politica {
        cmds.push("sudo sh -c 'usbguard generate-policy > /etc/usbguard/rules.conf'".to_string());
    }
    cmds.push("sudo systemctl enable --now usbguard usbguard-dbus".to_string());
    let situacao = match (daemon, dbus) {
        (true, true) => "O USBGuard está instalado, mas não está ligado.",
        (true, false) => "O USBGuard está instalado, mas falta o **usbguard-dbus**, que o Muralha usa para conversar com ele.",
        _ => "O USBGuard não está instalado neste PC.",
    };
    let aviso = if politica {
        ""
    } else {
        "\n\nO comando `generate-policy` libera **tudo o que está ligado agora** (o seu teclado e mouse). Dispositivo novo entra bloqueado até você permitir aqui."
    };
    format!(
        "O Muralha controla o USB pelo **USBGuard**, o serviço do próprio Fedora. {situacao}\n\nRode num terminal (pede a sua senha):\n\n```\n{}\n```{aviso}\n\nDepois, clique em **Atualizar**.",
        cmds.join("\n")
    )
}
// #endregion

// #region Pedidos
// O lote de uma mudança no dispositivo
fn mudanca(d: &Dispositivo, para: Politica, permanente: bool) -> Mudanca {
    Mudanca::Usb {
        id: d.id,
        nome: if d.nome.is_empty() { d.codigo.clone() } else { d.nome.clone() },
        de: d.politica,
        para,
        permanente,
    }
}

// Pede a confirmação para o escolhido
fn pedir_escolhido(ui: &mut Ui, para: Politica, permanente: bool) {
    let Some(estado) = conexao::ultimo() else {
        return;
    };
    let Some(d) = escolhido(ui, &estado.usb).cloned() else {
        return;
    };
    // Uma contagem de volta por vez: a segunda apagaria a primeira
    if para == Politica::Bloquear && d.entrada_confiavel() && VOLTA.with(|v| v.borrow().is_some()) {
        avisos::erro(ui, "Espere a contagem", "Já há um teclado/mouse bloqueado esperando \"Manter bloqueado\". Confirme ou desfaça esse antes de bloquear outro.");
        return;
    }
    // Bloquear teclado/mouse nunca é permanente: a volta automática precisa funcionar
    let permanente = permanente && !(para == Politica::Bloquear && d.entrada_confiavel());
    // Bloquear só tira da lista o que está nela: senão o desfazer viraria "permitir sempre"
    let permanente = if para == Politica::Bloquear { permanente && d.na_lista } else { permanente };
    let m = mudanca(&d, para, permanente);
    confirmacao::pedir(ui, &m.descricao(), vec![m], None);
}
// #endregion

// #region Aviso de dispositivo novo
// Confere o USB (pelo timer); um bloqueado que não estava aqui antes vira aviso
pub fn conferir(ui: &mut Ui) {
    let Some(p) = FrmPrincipal::components(ui) else {
        return;
    };
    ui.background(p.form.id(), conexao::ler_usb, move |ui, usb| {
        let Some(usb) = usb else {
            return;
        };
        let ids: Vec<u32> = usb.dispositivos.iter().map(|d| d.id).collect();
        let antes = VISTOS.with(|v| v.replace(Some(ids.clone())));
        let mudou = antes.as_ref() != Some(&ids);
        if let Some(antes) = antes
            && AVISO.with(|a| a.get()).is_none()
            && VOLTA.with(|v| v.borrow().is_none())
            && let Some(novo) = usb
                .dispositivos
                .iter()
                .find(|d| !antes.contains(&d.id) && d.politica != Politica::Permitir)
        {
            avisar_novo(ui, novo);
        }
        if mudou && let Some(estado) = conexao::ultimo() {
            mostrar(ui, &estado);
        }
    });
}

// Mostra a faixa "dispositivo novo" no topo
fn avisar_novo(ui: &mut Ui, d: &Dispositivo) {
    let Some(p) = FrmPrincipal::components(ui) else {
        return;
    };
    AVISO.with(|a| a.set(Some(d.id)));
    let alerta = if d.hid() && d.armazenamento() {
        " ▲▲ Ele diz ser pendrive E teclado: cuidado (BadUSB)."
    } else if d.hid() {
        " ▲ Diz ser teclado/mouse: só permita se foi você que ligou."
    } else {
        ""
    };
    p.lblUsbNovo.set_text(
        ui,
        format!("USB novo conectado e bloqueado: \"{}\", que diz ser {}.{alerta}", if d.nome.is_empty() { &d.codigo } else { &d.nome }, d.tipo()),
    );
    // Dispositivo desconhecido: o destaque é deixar bloqueado, não permitir
    p.btnUsbNovoUmaVez.set_text(ui, "Permitir uma vez");
    p.btnUsbNovoUmaVez.set_style(ui, crate::generated::ButtonStyle::Secondary);
    p.btnUsbNovoSempre.set_visible(ui, true);
    p.btnUsbNovoBloquear.set_text(ui, "Deixar bloqueado");
    p.btnUsbNovoBloquear.set_style(ui, crate::generated::ButtonStyle::Default);
    p.btnUsbNovoUmaVez.set_hint(ui, "Libera até ele ser desligado (pede confirmação)");
    p.btnUsbNovoSempre.set_hint(ui, "Libera e lembra deste dispositivo (pede confirmação)");
    p.btnUsbNovoBloquear.set_hint(ui, "Fecha o aviso; o dispositivo continua bloqueado");
    p.pnlUsbNovo.set_visible(ui, true);
}

// Um botão do aviso: permitir uma vez/sempre (pela confirmação) ou só fechar
pub fn responder_aviso(ui: &mut Ui, para: Option<(Politica, bool)>) {
    // Na volta automática, o primeiro botão é "Manter bloqueado"
    if VOLTA.with(|v| v.borrow().is_some()) {
        if para.is_some() {
            VOLTA.with(|v| v.replace(None));
            fechar_faixa(ui);
            avisos::sucesso(ui, "Bloqueio mantido", "O dispositivo continua bloqueado.");
            if let Some(estado) = conexao::ultimo() {
                retomar_aviso(ui, &estado.usb);
            }
        }
        return;
    }
    // Com outra confirmação aberta, o aviso espera (não some sem fazer nada)
    if confirmacao::aberta() {
        avisos::erro(ui, "Termine a confirmação aberta", "Aplique ou cancele a mudança que está na tela; depois responda ao aviso do USB novo.");
        return;
    }
    let id = AVISO.with(|a| a.replace(None));
    fechar_faixa(ui);
    if para.is_none() {
        avisos::sucesso(ui, "Continua bloqueado", "O dispositivo segue bloqueado. Dá para permitir depois na seção USB.");
    }
    let (Some(id), Some((politica, permanente)), Some(estado)) = (id, para, conexao::ultimo()) else {
        return;
    };
    let usb = conexao::ler_usb().unwrap_or(estado.usb);
    if let Some(d) = usb.dispositivo(id) {
        let m = mudanca(d, politica, permanente);
        confirmacao::pedir(ui, &m.descricao(), vec![m], None);
    }
}

// Tira a faixa que perdeu o sentido: o aparelho do aviso já foi decidido, ou o teclado da
// contagem já foi permitido por outro caminho
fn conciliar(ui: &mut Ui, usb: &EstadoUsb) {
    let id_volta = VOLTA.with(|v| {
        v.borrow().as_ref().and_then(|(m, _, _)| match m {
            Mudanca::Usb { id, .. } => Some(*id),
            _ => None,
        })
    });
    if let Some(id) = id_volta
        && usb.dispositivo(id).is_none_or(|d| d.politica == Politica::Permitir)
    {
        VOLTA.with(|v| v.replace(None));
        fechar_faixa(ui);
        retomar_aviso(ui, usb);
    }
    if let Some(id) = AVISO.with(|a| a.get())
        && usb.dispositivo(id).is_none_or(|d| d.politica == Politica::Permitir)
    {
        AVISO.with(|a| a.set(None));
        fechar_faixa(ui);
    }
}

// Depois da contagem, mostra de novo o aviso de USB novo que ficou guardado
fn retomar_aviso(ui: &mut Ui, usb: &EstadoUsb) {
    if VOLTA.with(|v| v.borrow().is_some()) {
        return;
    }
    if let Some(id) = AVISO_GUARDADO.with(|g| g.replace(None))
        && let Some(d) = usb.dispositivo(id)
        && d.politica != Politica::Permitir
    {
        avisar_novo(ui, &d.clone());
    }
}

// Esconde a faixa do topo
fn fechar_faixa(ui: &mut Ui) {
    if let Some(p) = FrmPrincipal::components(ui) {
        p.pnlUsbNovo.set_visible(ui, false);
        p.lblUsbNovo.set_text(ui, "");
        p.tmrVoltaUsb.set_enabled(ui, false);
    }
}
// #endregion

// #region Volta automática (anti-autobloqueio)
// Depois de aplicar: se bloqueou um teclado/mouse, arma a volta em 60 s
pub fn depois_de_aplicar(ui: &mut Ui, antes: &Estado, lote: &[Mudanca], registro: u64) {
    let Some(p) = FrmPrincipal::components(ui) else {
        return;
    };
    let hid_bloqueado = lote.iter().find(|m| match m {
        Mudanca::Usb { id, para, .. } => {
            *para != Politica::Permitir && antes.usb.dispositivo(*id).is_some_and(|d| d.entrada_confiavel())
        }
        _ => false,
    });
    let Some(inverso) = hid_bloqueado.and_then(Mudanca::inverso) else {
        return;
    };
    VOLTA.with(|v| v.replace(Some((inverso, PRAZO_VOLTA, registro))));
    if let Some(id) = AVISO.with(|a| a.replace(None)) {
        AVISO_GUARDADO.with(|g| g.set(Some(id)));
    }
    p.btnUsbNovoUmaVez.set_text(ui, "Manter bloqueado");
    p.btnUsbNovoUmaVez.set_style(ui, crate::generated::ButtonStyle::Default);
    p.btnUsbNovoSempre.set_visible(ui, false);
    p.btnUsbNovoBloquear.set_text(ui, "Desfazer agora");
    p.btnUsbNovoBloquear.set_style(ui, crate::generated::ButtonStyle::Secondary);
    p.btnUsbNovoUmaVez.set_hint(ui, "Fica como está: o dispositivo segue bloqueado");
    p.btnUsbNovoBloquear.set_hint(ui, "Volta a liberar o dispositivo agora");
    mostrar_volta(ui, PRAZO_VOLTA);
    p.pnlUsbNovo.set_visible(ui, true);
    p.tmrVoltaUsb.set_enabled(ui, true);
}

// O texto da contagem
fn mostrar_volta(ui: &mut Ui, faltam: u32) {
    if let Some(p) = FrmPrincipal::components(ui) {
        p.lblUsbNovo.set_text(
            ui,
            format!("▲ Você bloqueou um teclado/mouse. Se ainda consegue clicar ou digitar, confirme em \"Manter bloqueado\". Desfaz sozinho em {faltam} s."),
        );
    }
}

// Cada segundo da contagem; no fim, desfaz sem perguntar (é a volta segura)
pub fn tique_volta(ui: &mut Ui) {
    let restante = VOLTA.with(|v| {
        let mut v = v.borrow_mut();
        if let Some((_, s, _)) = v.as_mut() {
            *s = s.saturating_sub(1);
            Some(*s)
        } else {
            None
        }
    });
    match restante {
        Some(0) => desfazer(ui, "Volta automática"),
        Some(s) => mostrar_volta(ui, s),
        None => fechar_faixa(ui),
    }
}

// O botão "Desfazer agora" (ou fechar o aviso de novo)
pub fn desfazer_volta(ui: &mut Ui) {
    desfazer(ui, "Desfeito na hora");
}

// Desfaz o bloqueio (botão ou fim do prazo), marcando o registro original como desfeito
fn desfazer(ui: &mut Ui, como: &str) {
    let Some((inverso, _, registro)) = VOLTA.with(|v| v.replace(None)) else {
        AVISO.with(|a| a.set(None));
        fechar_faixa(ui);
        return;
    };
    fechar_faixa(ui);
    let Some(p) = FrmPrincipal::components(ui) else {
        return;
    };
    let titulo = format!("{como}: {}", inverso.descricao());
    let lote = vec![inverso];
    ui.background(p.form.id(), move || conexao::aplicar(&titulo, &lote, Some(registro)), move |ui, r| match r {
        Ok((registro, estado)) => {
            telas::mostrar_todas(ui, &estado, &registro.origem);
            avisos::sucesso(ui, "Teclado/mouse liberado de novo", &registro.titulo);
            retomar_aviso(ui, &estado.usb);
        }
        Err(erro) => avisos::erro(ui, "Não consegui desfazer o bloqueio", &format!("{erro}\nNum terminal: sudo usbguard allow-device <nº>")),
    });
}
// #endregion
