#!/usr/bin/env python3
"""Gera os forms JSON do Muralha (a fonte da tela fica aqui, legível; os .json saem dela)."""
import json, os

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

def c(classe, nome, **p):
    filhos = p.pop("filhos", None)
    d = {"class": classe, "name": nome, **p}
    if filhos:
        d["children"] = filhos
    return d

def form(nome, titulo, filhos, **p):
    return {"aylis": 1, "root": c("Form", nome, caption=titulo, width=1000, height=700, padding=0, on_show=nome + "_show", filhos=filhos, **p)}

def kpi(nome, titulo, sub, melhor):
    return c("KpiCard", nome, title=titulo, value=0, previous=0, prefix="", suffix="", trend="", decimals=0, higher_is_better=melhor, subtitle=sub)

def cartao(nome, rotulo, filhos, **p):
    return c("Panel", nome, style="card", filhos=[c("Label", "lbl" + nome[3:] + "Rotulo", align="top", height=20, style="caption", text=rotulo)] + filhos, **p)

def gravar(caminho, dados):
    caminho = os.path.join(RAIZ, caminho)
    os.makedirs(os.path.dirname(caminho), exist_ok=True)
    with open(caminho, "w") as f:
        json.dump(dados, f, indent=2, ensure_ascii=False)
        f.write("\n")

# #region Principal
SECOES = ["Saúde", "Zonas", "Ações", "Presets", "Histórico", "Bloqueios", "USB", "SSH", "Vigia", "Assistente", "Proteção"]
ICONES = ["material:health_and_safety", "material:layers", "material:tune", "material:checklist", "material:history", "material:block", "material:usb", "material:terminal", "material:policy", "material:smart_toy", "material:verified_user"]
FORMS = ["frmSaude", "frmZonas", "frmAcoes", "frmPresets", "frmHistorico", "frmBloqueios", "frmUsb", "frmSsh", "frmVigia", "frmMcp", "frmProtecao"]
principal = {"aylis": 1, "root": c("Form", "frmPrincipal", caption="Muralha — painel de proteção", width=1280, height=840,
    min_width=1100, min_height=800, padding=8, on_show="frmPrincipal_show", filhos=[
    c("Timer", "tmrJanela", interval=200, enabled=True, on_timer="tmrJanela_timer"),
    c("Timer", "tmrUsb", interval=3000, enabled=True, on_timer="tmrUsb_timer"),
    c("Timer", "tmrVoltaUsb", interval=1000, enabled=False, on_timer="tmrVoltaUsb_timer"),
    c("McpServer", "mcpQa", active=False, server_name="muralha-qa", port=7371, expose_ui=True, token_env="MURALHA_QA_TOKEN",
      instructions="Servidor só para QA do Muralha: liga apenas na simulação (MURALHA_SIMULACAO=1) e com MURALHA_QA_TOKEN. Use as ferramentas de tela para navegar e testar.",
      on_error="mcpQa_error"),
    # O menu rola quando a janela é baixa demais para as 11 seções
    c("ScrollBox", "scrSecoes", align="left", width=96, filhos=[
        c("NavigationRail", "navSecoes", align="top", height=11 * 68, items=";".join(SECOES), icons=";".join(ICONES), style="sidebar", fab_icon="", on_change="navSecoes_change"),
    ]),
    c("Panel", "pnlCabecalho", align="top", height=64, padding=[24, 12, 24, 8], filhos=[
        c("Button", "btnAtualizar", align="right", width=130, height=36, style="secondary", icon="material:refresh", text="Atualizar",
          hint="Ler o firewall de novo (F5)", margins=[8, 4, 0, 4], on_click="btnAtualizar_click"),
        c("Chip", "chpOrigem", align="right", width=230, height=32, icon="material:dns", text="Conectando…", margins=[8, 6, 0, 6]),
        c("Panel", "pnlTitulos", align="client", filhos=[
            c("Label", "lblTitulo", align="top", height=26, style="title", text="Saúde"),
            c("Label", "lblDescricao", align="top", height=18, style="status", text=""),
        ]),
    ]),
    c("Panel", "pnlUsbNovo", style="card", align="top", height=64, visible=False, padding=[16, 10, 16, 10], margins=[16, 0, 16, 8], filhos=[
        c("Button", "btnUsbNovoBloquear", align="right", width=160, style="secondary", text="Bloquear", margins=[8, 0, 0, 0], on_click="btnUsbNovoBloquear_click"),
        c("Button", "btnUsbNovoSempre", align="right", width=130, style="secondary", text="Permitir sempre", margins=[8, 0, 0, 0], on_click="btnUsbNovoSempre_click"),
        c("Button", "btnUsbNovoUmaVez", align="right", width=150, text="Permitir uma vez", margins=[8, 0, 0, 0], on_click="btnUsbNovoUmaVez_click"),
        c("Label", "lblUsbNovo", align="client", wrap=True, v_align="center", text=""),
    ]),
    c("FormStack", "pilhaSecoes", align="client", tab_forms=";".join(FORMS), tab_index=0, margins=[16, 0, 16, 8]),
    c("ToastStack", "tstAvisos", card_width=360, left=880, top=560, width=380, height=260, anchors="right,bottom"),
    c("Panel", "pnlConfirmacao", style="card", visible=False, width=660, height=500, padding=20, filhos=[
        c("Label", "lblConfTitulo", align="top", height=30, style="title", text="Confirmar mudança"),
        c("Banner", "bnrConfRisco", align="top", auto_size=True, margins=[0, 8, 0, 8]),
        c("Panel", "pnlConfBotoes", align="bottom", height=44, margins=[0, 12, 0, 0], filhos=[
            c("Button", "btnConfirmar", align="right", width=190, text="Aplicar mudança", icon="material:check", hint="Aplica a mudança descrita acima (risco alto pede \"Entendi o risco\" marcado)", on_click="btnConfirmar_click"),
            c("Button", "btnCancelar", align="right", width=120, style="secondary", text="Cancelar", cancel_button=True, margins=[0, 0, 8, 0], on_click="btnCancelar_click"),
            c("CheckBox", "chkEntendi", align="client", text="Entendi o risco", visible=False, on_change="chkEntendi_change"),
        ]),
        c("Markdown", "mdConfDetalhe", text="", align="client"),
    ]),
])}
gravar("forms/principal.json", principal)
# #endregion

# #region Saúde
saude = form("frmSaude", "Saúde", [
    c("Banner", "bnrSituacao", align="top", auto_size=True, margins=[0, 0, 0, 12]),
    c("GridLayout", "grdKpis", align="top", height=104, row_height=104, columns=4, gap=12, filhos=[
        kpi("kpiInternet", "Abertos para a internet", "além de DHCPv6 e mDNS (locais, sempre listados ao lado)", False),
        kpi("kpiCasa", "Liberados para a rede de casa", "serviços e portas", True),
        kpi("kpiAlertas", "Pontos de atenção no firewall", "médio ou pior", False),
        kpi("kpiDiferencas", "Zonas com agora ≠ permanente", "somem ou voltam ao reiniciar", False),
    ]),
    c("GridLayout", "grdLados", align="top", height=200, row_height=200, columns=2, gap=12, margins=[0, 12, 0, 0], filhos=[
        cartao("pnlInternet", "Quem está na internet alcança", [c("Markdown", "mdInternet", text="", align="client", selectable=True)]),
        cartao("pnlCasa", "Quem está na rede de casa alcança", [c("Markdown", "mdCasa", text="", align="client", selectable=True)]),
    ]),
    cartao("pnlAchados", "O que o Muralha encontrou", [c("Markdown", "mdAchados", text="", align="client")], align="client", margins=[0, 12, 0, 0]),
])
gravar("forms/saude/saude.json", saude)
# #endregion

# #region Zonas
zonas = form("frmZonas", "Zonas", [
    cartao("pnlListaZonas", "Zonas", [
        c("Switch", "swtSemUso", align="bottom", height=32, text="Mostrar zonas sem uso", on_change="swtSemUso_change"),
        c("ListBox", "lstZonas", align="client", item_height=40, on_change="lstZonas_change"),
    ], align="left", width=280),
    c("Panel", "pnlDetalheZona", style="card", align="client", margins=[12, 0, 0, 0], filhos=[
        c("Label", "lblZonaTitulo", align="top", height=28, style="title", text=""),
        c("Label", "lblZonaAlcance", align="top", height=20, style="status", text=""),
        c("Markdown", "mdZona", text="", align="client", margins=[0, 8, 0, 0]),
    ]),
])
gravar("forms/zonas/zonas.json", zonas)
# #endregion

# #region Ações
ACOES = ["Abrir porta", "Fechar porta", "Liberar serviço", "Tirar serviço", "Mover interface", "Mover origem"]
acoes = form("frmAcoes", "Ações", [
    c("Panel", "pnlFormAcao", style="card", align="top", height=318, filhos=[
        c("Label", "lblAcaoRotulo", align="top", height=20, style="caption", text="O que fazer"),
        c("SegmentedControl", "segAcao", align="top", height=36, items=";".join(ACOES), item_index=0, on_change="segAcao_change"),
        c("GridLayout", "grdCampos", align="top", height=64, row_height=64, columns=3, gap=12, margins=[0, 14, 0, 0], filhos=[
            c("ComboBox", "cmbZona", label="Zona", on_change="cmbZona_change"),
            c("ComboBox", "cmbItem", label="Porta", free_text=True, placeholder="8080 ou 3000-3010", max_length=64, on_change="cmbItem_change"),
            c("ComboBox", "cmbProtocolo", label="Protocolo", items="tcp;udp;sctp;dccp", item_index=0),
        ]),
        c("Label", "lblCamadaRotulo", align="top", height=20, style="caption", text="Onde vale", margins=[0, 12, 0, 0]),
        c("SegmentedControl", "segCamada", align="top", height=36, items="Agora (até reiniciar);Permanente;Agora e permanente",
          item_index=2, icons="material:bolt;material:save;material:done_all"),
        c("Panel", "pnlAcaoBotoes", align="top", height=44, margins=[0, 14, 0, 0], filhos=[
            c("Button", "btnRevisar", align="right", width=190, text="Revisar mudança", icon="material:fact_check", on_click="btnRevisar_click"),
            c("Label", "lblErroAcao", align="client", style="status", text=""),
        ]),
    ]),
    c("GridLayout", "grdRapidas", align="top", height=168, row_height=168, columns=3, gap=12, margins=[0, 12, 0, 0], filhos=[
        cartao("pnlPanico", "Modo pânico", [
            c("Button", "btnPanico", align="bottom", height=36, style="danger", icon="material:emergency", text="Ligar modo pânico", on_click="btnPanico_click"),
            c("Label", "lblPanico", align="client", style="status", wrap=True, v_align="leading", text="Corta toda a rede na hora. Use se achar que o PC está sendo atacado."),
        ]),
        cartao("pnlRecarregar", "Recarregar", [
            c("Button", "btnRecarregar", align="bottom", height=36, style="secondary", icon="material:restart_alt", text="Recarregar firewall", on_click="btnRecarregar_click"),
            c("Label", "lblRecarregar", align="client", style="status", wrap=True, v_align="leading", text="Volta a valer o permanente. O que foi feito só \"agora\" se perde."),
        ]),
        cartao("pnlLog", "Registro de bloqueios", [
            c("Panel", "pnlLogLinha", align="bottom", height=36, filhos=[
                c("Button", "btnLog", align="right", width=100, style="secondary", text="Aplicar", on_click="btnLog_click"),
                c("ComboBox", "cmbLog", align="client", margins=[0, 0, 8, 0], items="Desligado;Só o endereçado a este PC;Tudo;Só broadcast;Só multicast", values="off;unicast;all;broadcast;multicast", item_index=0),
            ]),
            c("Label", "lblLog", align="client", style="status", wrap=True, v_align="leading", text="Anota no registro do sistema (journal) o que o firewall bloqueia."),
        ]),
    ]),
    cartao("pnlDica", "Como isso funciona", [c("Markdown", "mdDica", text="", align="client")], align="client", margins=[0, 12, 0, 0]),
])
gravar("forms/acoes/acoes.json", acoes)
# #endregion

# #region Presets
presets = form("frmPresets", "Presets", [
    cartao("pnlListaPresets", "Presets (receitas seguras)", [
        c("ListBox", "lstPresets", align="client", item_height=44, on_change="lstPresets_change"),
    ], align="left", width=360),
    c("Panel", "pnlPreset", style="card", align="client", margins=[12, 0, 0, 0], filhos=[
        c("Label", "lblPresetTitulo", align="top", height=28, style="title", text=""),
        c("Label", "lblPresetDescricao", align="top", height=40, style="status", wrap=True, v_align="leading", text=""),
        c("Panel", "pnlPresetPorta", align="top", height=64, margins=[0, 8, 0, 0], filhos=[
            c("Edit", "edtPortaPreset", align="left", width=220, label="Porta (TCP)", placeholder="ex.: 5173", on_change="edtPortaPreset_change"),
        ]),
        c("Panel", "pnlPresetBotoes", align="bottom", height=44, filhos=[
            c("Button", "btnAplicarPreset", align="right", width=190, text="Revisar e aplicar", icon="material:fact_check", hint="Escolha um preset que ainda tenha algo a fazer; abre a confirmação", on_click="btnAplicarPreset_click"),
        ]),
        c("Label", "lblPreviaRotulo", align="top", height=20, style="caption", text="O que vai mudar", margins=[0, 8, 0, 0]),
        c("Markdown", "mdPrevia", text="", align="client"),
    ]),
])
gravar("forms/presets/presets.json", presets)
# #endregion

# #region Histórico
historico = form("frmHistorico", "Histórico", [
    cartao("pnlListaHistorico", "Mudanças feitas pelo Muralha", [
        c("ListBox", "lstHistorico", align="client", item_height=44, on_change="lstHistorico_change"),
    ], align="left", width=420),
    c("Panel", "pnlRegistro", style="card", align="client", margins=[12, 0, 0, 0], filhos=[
        c("Label", "lblRegistroTitulo", align="top", height=28, style="title", text=""),
        c("Label", "lblRegistroQuando", align="top", height=20, style="status", text=""),
        c("Panel", "pnlRegistroBotoes", align="bottom", height=44, filhos=[
            c("Button", "btnDesfazer", align="right", width=170, icon="material:undo", text="Desfazer", on_click="btnDesfazer_click"),
        ]),
        c("EmptyState", "estHistorico", align="client", icon="material:history", title="Nenhuma mudança ainda",
          text="Tudo que o Muralha aplicar aparece aqui, com o botão de desfazer."),
        c("Markdown", "mdRegistro", text="", align="client", visible=False, margins=[0, 8, 0, 0]),
    ]),
])
gravar("forms/historico/historico.json", historico)
# #endregion

# #region Bloqueios
bloqueios = form("frmBloqueios", "Bloqueios", [
    c("Panel", "pnlBloqueiosTopo", style="card", align="top", height=76, filhos=[
        c("Button", "btnLerJournal", align="right", width=170, height=36, icon="material:manage_search", text="Ler o registro", hint="Lê as tentativas bloqueadas das últimas 24 horas", on_click="btnLerJournal_click"),
        c("Label", "lblBloqueiosEstado", align="client", style="status", wrap=True, v_align="leading", text=""),
    ]),
    cartao("pnlOrigens", "Quem mais tentou", [c("Markdown", "mdOrigens", align="client", text="—")], align="right", width=320, margins=[12, 12, 0, 0]),
    c("Panel", "pnlTentativas", style="card", align="client", margins=[0, 12, 0, 0], filhos=[
        c("Label", "lblTentativasRotulo", align="top", height=20, style="caption", text="Tentativas bloqueadas (só leitura)"),
        c("EmptyState", "estBloqueios", align="client", icon="material:shield", title="Nada lido ainda",
          text="Clique em \"Ler o registro\" para ver as tentativas bloqueadas."),
        c("Markdown", "mdTentativas", align="client", visible=False, text=""),
    ]),
])
gravar("forms/bloqueios/bloqueios.json", bloqueios)
# #endregion

# #region USB
usb = form("frmUsb", "USB", [
    c("Panel", "pnlUsbTopo", style="card", align="top", height=76, filhos=[
        c("Label", "lblUsbEstado", align="client", style="status", wrap=True, v_align="leading", text=""),
    ]),
    cartao("pnlListaUsb", "Dispositivos ligados agora", [
        c("ListBox", "lstUsb", align="client", item_height=48, on_change="lstUsb_change"),
    ], align="left", width=420, margins=[0, 12, 0, 0]),
    c("Panel", "pnlUsbDetalhe", style="card", align="client", margins=[12, 12, 0, 0], filhos=[
        c("Label", "lblUsbTitulo", align="top", height=28, style="title", text=""),
        c("Panel", "pnlUsbBotoes", align="bottom", height=44, filhos=[
            c("Button", "btnUsbBloquear", align="right", width=120, style="secondary", icon="material:block", text="Bloquear", margins=[8, 0, 0, 0], on_click="btnUsbBloquear_click"),
            c("Button", "btnUsbSempre", align="right", width=150, style="secondary", icon="material:verified", text="Permitir sempre", margins=[8, 0, 0, 0], on_click="btnUsbSempre_click"),
            c("Button", "btnUsbUmaVez", align="right", width=160, icon="material:check", text="Permitir uma vez", on_click="btnUsbUmaVez_click"),
        ]),
        c("EmptyState", "estUsb", align="client", icon="material:usb", title="USBGuard não encontrado",
          text="O controle de USB usa o USBGuard do sistema. Veja ao lado como instalar."),
        c("Markdown", "mdUsb", text="", align="client", visible=False, margins=[0, 8, 0, 0]),
    ]),
])
gravar("forms/usb/usb.json", usb)
# #endregion

# #region SSH
ssh = form("frmSsh", "SSH", [
    c("Panel", "pnlSshTopo", style="card", align="top", height=96, filhos=[
        c("Panel", "pnlSshBotoes", align="right", width=560, filhos=[
            c("Button", "btnSshCasa", align="right", width=200, style="secondary", icon="material:home", text="Só para a rede de casa", margins=[8, 0, 0, 0], on_click="btnSshCasa_click"),
            c("Button", "btnSshBoot", align="right", width=180, style="secondary", icon="material:block", text="Não ligar ao iniciar", visible=False,
              hint="Tira o SSH do início do PC (continua desligado agora)", margins=[8, 0, 0, 0], on_click="btnSshBoot_click"),
            c("Button", "btnSshLigar", align="right", width=150, icon="material:power_settings_new", text="Ligar", on_click="btnSshLigar_click"),
            c("CheckBox", "chkSshBoot", align="bottom", height=28, text="Também ao iniciar o PC", checked=False),
        ]),
        c("Label", "lblSshEstado", align="client", style="title", wrap=True, v_align="center", text=""),
    ]),
    cartao("pnlSshQuem", "Quem alcança o SSH", [c("Markdown", "mdSshQuem", align="client", text="")], align="right", width=420, margins=[12, 12, 0, 0]),
    cartao("pnlSshDetalhe", "Estado e sugestões", [c("Markdown", "mdSsh", align="client", text="")], align="client", margins=[0, 12, 0, 0]),
])
gravar("forms/ssh/ssh.json", ssh)
# #endregion

# #region Proteção
protecao = form("frmProtecao", "Proteção", [
    c("Banner", "bnrProtecao", align="top", auto_size=True, margins=[0, 0, 0, 12]),
    c("GridLayout", "grdProtecao", align="top", height=104, row_height=104, columns=4, gap=12, filhos=[
        kpi("kpiNota", "Nota de proteção", "de 0 a 100", True),
        kpi("kpiGraves", "Pontos graves", "crítico ou alto", False),
        kpi("kpiMedios", "Pontos de atenção", "médio", False),
        kpi("kpiEscutando", "Programas esperando conexão de fora", "fora os só deste PC", False),
    ]),
    c("Panel", "pnlProtDireita", align="right", width=380, margins=[12, 0, 0, 0], filhos=[
        cartao("pnlSistema", "Sistema", [c("Markdown", "mdSistema", align="client", text="")], align="top", height=250),
        cartao("pnlAtualizacoes", "Atualizações", [
            c("Panel", "pnlAtuBotoes", align="bottom", height=40, filhos=[
                c("Button", "btnAbrirSoftware", align="right", width=150, style="secondary", text="Abrir o Software", on_click="btnAbrirSoftware_click"),
                c("Button", "btnVerAtualizacoes", align="left", width=170, text="Verificar agora", on_click="btnVerAtualizacoes_click"),
            ]),
            c("Label", "lblAtualizacoes", align="client", wrap=True, style="status", v_align="leading", text="Clique em \"Verificar agora\" (só lê; não instala nada)."),
        ], align="client", margins=[0, 12, 0, 0]),
    ]),
    c("Panel", "pnlItens", style="card", align="client", filhos=[
        c("Label", "lblItensRotulo", align="top", height=20, style="caption", text="O que melhorar (do mais grave ao mais leve)"),
        c("Panel", "pnlItemBotoes", align="bottom", height=44, filhos=[
            c("Button", "btnFazerItem", align="right", width=240, icon="material:bolt", text="Fazer agora", on_click="btnFazerItem_click"),
            c("Label", "lblItemDica", align="client", style="status", wrap=True, v_align="center", text=""),
        ]),
        c("Panel", "pnlEscutando", align="bottom", height=190, margins=[0, 8, 0, 0], filhos=[
            c("Label", "lblEscutandoRotulo", align="top", height=20, style="caption", text="Programas esperando conexão"),
            c("Markdown", "mdEscutando", align="client", text=""),
        ]),
        c("ListBox", "lstItens", align="top", height=176, item_height=44, on_change="lstItens_change"),
        c("Markdown", "mdItem", align="client", text="", margins=[0, 8, 0, 0]),
    ]),
])
gravar("forms/protecao/protecao.json", protecao)
# #endregion

# #region Vigia
vigia = form("frmVigia", "Vigia", [
    c("Timer", "tmrVigia", interval=60000, enabled=True, on_timer="tmrVigia_timer"),
    c("Banner", "bnrVigia", align="top", auto_size=True, margins=[0, 0, 0, 12]),
    c("GridLayout", "grdVigia", align="top", height=104, row_height=104, columns=4, gap=12, filhos=[
        kpi("kpiRepos", "Repositórios vigiados", "nas pastas escolhidas", True),
        kpi("kpiGravesVigia", "Avisos graves", "crítico ou alto, em tudo", False),
        kpi("kpiMudancas", "Mudanças no que roda sozinho", "desde a fotografia aprovada", False),
        kpi("kpiIntegridade", "Programas do sistema alterados", "na última verificação", False),
    ]),
    c("SegmentedControl", "segVigia", align="top", height=36, margins=[0, 12, 0, 0], item_index=0, on_change="segVigia_change",
      items="Projetos e dependências;O que roda sozinho;Integridade do sistema;Antivírus (ClamAV)"),
    c("Panel", "pnlProjetos", align="client", margins=[0, 12, 0, 0], filhos=[
        c("Panel", "pnlProjDireita", style="card", align="right", width=560, margins=[12, 0, 0, 0], filhos=[
            c("Label", "lblAvisosRotulo", align="top", height=20, style="caption", text="Avisos do repositório escolhido (do mais grave ao mais leve)"),
            c("ListBox", "lstAvisos", align="top", height=190, item_height=40, on_change="lstAvisos_change"),
            c("Markdown", "mdAviso", align="client", text="", selectable=True, margins=[0, 8, 0, 0]),
        ]),
        c("Panel", "pnlProjEsquerda", style="card", align="client", filhos=[
            c("Label", "lblReposRotulo", align="top", height=20, style="caption", text="Repositórios (os com aviso mais grave primeiro)"),
            c("Panel", "pnlProjBotoes", align="bottom", height=44, margins=[0, 8, 0, 0], filhos=[
                c("Button", "btnExaminar", align="right", width=160, icon="material:search", text="Examinar agora", on_click="btnExaminar_click"),
                c("Button", "btnExaminarTudo", align="right", width=150, style="secondary", text="Refazer do zero", margins=[0, 0, 8, 0], on_click="btnExaminarTudo_click"),
                c("Label", "lblExame", align="client", style="status", wrap=True, v_align="center", text="Ainda não examinado."),
            ]),
            c("Panel", "pnlInspecionar", align="bottom", height=60, margins=[0, 8, 0, 0], filhos=[
                c("Button", "btnInspecionar", align="right", width=230, style="secondary", icon="material:troubleshoot", text="Inspecionar antes de instalar", hint="Lê a pasta de um projeto baixado e aponta scripts e dependências suspeitas, sem rodar nada", margins=[8, 18, 0, 0], on_click="btnInspecionar_click"),
                c("Edit", "edtInspecionar", align="client", label="Projeto que você acabou de clonar (pasta)", placeholder="ex.: ~/Downloads/projeto"),
            ]),
            c("Panel", "pnlConfigVigia", align="bottom", height=96, margins=[0, 8, 0, 0], filhos=[
                c("Switch", "swtInternet", align="bottom", height=32, text="Consultar a internet (OSV e checksum do Gradle)", hint="Envia só o nome e a versão dos pacotes ao OSV e baixa o checksum oficial do Gradle", on_change="swtInternet_change"),
                c("Panel", "pnlPastas", align="client", filhos=[
                    c("Button", "btnPastas", align="right", width=110, style="secondary", text="Salvar", margins=[8, 18, 0, 0], on_click="btnPastas_click"),
                    c("Edit", "edtPastas", align="client", label="Pastas vigiadas (separe com ; ou ,)", placeholder="~/Documentos/GitHub"),
                ]),
            ]),
            c("ListBox", "lstRepos", align="client", item_height=44, on_change="lstRepos_change"),
        ]),
    ]),
    c("Panel", "pnlAuto", align="client", visible=False, margins=[0, 12, 0, 0], filhos=[
        c("Panel", "pnlAutoDireita", style="card", align="right", width=560, margins=[12, 0, 0, 0], filhos=[
            c("Panel", "pnlAutoBotoes", align="bottom", height=44, margins=[0, 8, 0, 0], filhos=[
                c("Button", "btnDesativar", align="right", width=140, style="secondary", icon="material:block", text="Desativar", on_click="btnDesativar_click"),
                c("Button", "btnInvestigar", align="right", width=140, style="secondary", icon="material:search", text="Investigar", margins=[0, 0, 8, 0], on_click="btnInvestigar_click"),
                c("Button", "btnAprovar", align="right", width=140, icon="material:check", text="Aprovar", margins=[0, 0, 8, 0], on_click="btnAprovar_click"),
                c("CheckBox", "chkVigiaEntendi", align="client", text="Entendi", visible=False, on_change="chkVigiaEntendi_change"),
            ]),
            c("Markdown", "mdMudanca", align="client", text="", selectable=True),
        ]),
        c("Panel", "pnlAutoEsquerda", style="card", align="client", filhos=[
            c("Label", "lblMudancasRotulo", align="top", height=20, style="caption", text="O que mudou desde a fotografia aprovada"),
            c("Panel", "pnlDesativados", align="bottom", height=150, margins=[0, 8, 0, 0], filhos=[
                c("Label", "lblDesativadosRotulo", align="top", height=20, style="caption", text="Desativados pelo Muralha (com desfazer)"),
                c("Panel", "pnlDesatBotoes", align="bottom", height=40, filhos=[
                    c("Button", "btnReativar", align="right", width=140, style="secondary", icon="material:undo", text="Reativar", hint="Escolha um item desativado para religá-lo", on_click="btnReativar_click"),
                    c("Button", "btnFotografar", align="left", width=170, style="secondary", icon="material:refresh", text="Olhar de novo", on_click="btnFotografar_click"),
                ]),
                c("ListBox", "lstDesativados", align="client", item_height=36),
            ]),
            c("ListBox", "lstMudancas", align="client", item_height=44, on_change="lstMudancas_change"),
        ]),
    ]),
    c("Panel", "pnlIntegridade", style="card", align="client", visible=False, margins=[0, 12, 0, 0], filhos=[
        c("Panel", "pnlIntBotoes", align="top", height=44, filhos=[
            c("Button", "btnIntegridade", align="left", width=230, icon="material:fact_check", text="Verificar os programas", on_click="btnIntegridade_click"),
            c("Label", "lblIntegridade", align="client", style="status", wrap=True, v_align="center", margins=[12, 0, 0, 0],
              text="Compara cada programa e biblioteca com o que o pacote instalou (rpm -Va). Só lê; leva alguns minutos."),
        ]),
        c("Markdown", "mdIntegridade", align="client", text="", selectable=True, margins=[0, 8, 0, 0]),
    ]),
    c("Panel", "pnlClam", style="card", align="client", visible=False, margins=[0, 12, 0, 0], filhos=[
        c("Panel", "pnlClamTopo", align="top", height=60, filhos=[
            c("Button", "btnClam", align="left", width=170, icon="material:coronavirus", text="Examinar pasta", margins=[8, 18, 0, 0], on_click="btnClam_click"),
            c("Edit", "edtClamPasta", align="left", width=420, label="Pasta", text="~/Downloads"),
            c("Label", "lblClam", align="client", style="status", wrap=True, v_align="center", margins=[12, 18, 0, 0], text=""),
        ]),
        c("Markdown", "mdClam", align="client", text="", selectable=True, margins=[0, 8, 0, 0]),
    ]),
])
gravar("forms/vigia/vigia.json", vigia)
# #endregion

# #region Assistente (MCP)
mcp = form("frmMcp", "Assistente", [
    c("Timer", "tmrMcp", interval=2000, enabled=True, on_timer="tmrMcp_timer"),
    c("Banner", "bnrMcp", align="top", auto_size=True, margins=[0, 0, 0, 12]),
    c("Panel", "pnlMcpTopo", style="card", align="top", height=84, filhos=[
        c("Switch", "swtMcp", align="top", height=32, text="Permitir que um assistente de IA leia o Muralha e proponha mudanças (MCP)", on_change="swtMcp_change"),
        c("Label", "lblMcpEstado", align="client", style="status", wrap=True, v_align="center", text=""),
    ]),
    c("Panel", "pnlMcpDireita", align="right", width=420, margins=[12, 12, 0, 0], filhos=[
        cartao("pnlMcpComo", "Como conectar o assistente", [c("Markdown", "mdMcpComo", align="client", text="", selectable=True)], align="top", height=210),
        cartao("pnlMcpAuditoria", "Registro de auditoria (cada chamada; só acrescenta)", [c("Markdown", "mdAuditoria", align="client", text="", selectable=True)], align="client", margins=[0, 12, 0, 0]),
    ]),
    c("Panel", "pnlPropostas", style="card", align="client", margins=[0, 12, 0, 0], filhos=[
        c("Label", "lblPropostasRotulo", align="top", height=20, style="caption", text="Propostas do assistente: nada é aplicado sem você"),
        c("Panel", "pnlPropBotoes", align="bottom", height=44, margins=[0, 8, 0, 0], filhos=[
            c("Button", "btnRevisar", align="right", width=190, icon="material:fact_check", text="Revisar e aplicar…", on_click="btnRevisar_click"),
            c("Button", "btnRecusar", align="right", width=130, style="secondary", icon="material:close", text="Recusar", margins=[0, 0, 8, 0], on_click="btnRecusar_click"),
            c("Label", "lblPropostas", align="client", style="status", wrap=True, v_align="center", text=""),
        ]),
        c("ListBox", "lstPropostas", align="top", height=140, item_height=44, on_change="lstPropostas_change"),
        c("Markdown", "mdProposta", align="client", text="", selectable=True, margins=[0, 8, 0, 0]),
    ]),
])
gravar("forms/mcp/mcp.json", mcp)
# #endregion

# #region Projeto
p = os.path.join(RAIZ, "Muralha.aylisproj")
proj = json.load(open(p))
arquivos = {"frmPrincipal": "forms/principal.json", "frmSaude": "forms/saude/saude.json", "frmZonas": "forms/zonas/zonas.json",
            "frmAcoes": "forms/acoes/acoes.json", "frmPresets": "forms/presets/presets.json",
            "frmHistorico": "forms/historico/historico.json", "frmBloqueios": "forms/bloqueios/bloqueios.json",
            "frmUsb": "forms/usb/usb.json", "frmSsh": "forms/ssh/ssh.json",
            "frmVigia": "forms/vigia/vigia.json", "frmMcp": "forms/mcp/mcp.json", "frmProtecao": "forms/protecao/protecao.json"}
proj["forms"] = [{"name": n, "file": f, "auto_create": n == "frmPrincipal"} for n, f in arquivos.items()]
json.dump(proj, open(p, "w"), indent=2, ensure_ascii=False)
# #endregion
