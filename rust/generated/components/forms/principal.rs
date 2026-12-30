
/// O form frmPrincipal: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPrincipal {
    pub form: Form,
    pub tmrJanela: Timer,
    pub tmrUsb: Timer,
    pub tmrVoltaUsb: Timer,
    pub mcpQa: McpServer,
    pub scrSecoes: ScrollBox,
    pub navSecoes: NavigationRail,
    pub pnlCabecalho: Panel,
    pub btnAtualizar: Button,
    pub chpOrigem: Chip,
    pub pnlTitulos: Panel,
    pub lblTitulo: Label,
    pub lblDescricao: Label,
    pub pnlUsbNovo: Panel,
    pub btnUsbNovoBloquear: Button,
    pub btnUsbNovoSempre: Button,
    pub btnUsbNovoUmaVez: Button,
    pub lblUsbNovo: Label,
    pub pilhaSecoes: FormStack,
    pub tstAvisos: ToastStack,
    pub pnlConfirmacao: Panel,
    pub lblConfTitulo: Label,
    pub bnrConfRisco: Banner,
    pub pnlConfBotoes: Panel,
    pub btnConfirmar: Button,
    pub btnCancelar: Button,
    pub chkEntendi: CheckBox,
    pub mdConfDetalhe: Markdown,
    pub data: super::principal::Data,
}

/// Os componentes do frmPrincipal sem o estado, para o código fora dos handlers
/// (`FrmPrincipal::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPrincipalComponents {
    pub form: Form,
    pub tmrJanela: Timer,
    pub tmrUsb: Timer,
    pub tmrVoltaUsb: Timer,
    pub mcpQa: McpServer,
    pub scrSecoes: ScrollBox,
    pub navSecoes: NavigationRail,
    pub pnlCabecalho: Panel,
    pub btnAtualizar: Button,
    pub chpOrigem: Chip,
    pub pnlTitulos: Panel,
    pub lblTitulo: Label,
    pub lblDescricao: Label,
    pub pnlUsbNovo: Panel,
    pub btnUsbNovoBloquear: Button,
    pub btnUsbNovoSempre: Button,
    pub btnUsbNovoUmaVez: Button,
    pub lblUsbNovo: Label,
    pub pilhaSecoes: FormStack,
    pub tstAvisos: ToastStack,
    pub pnlConfirmacao: Panel,
    pub lblConfTitulo: Label,
    pub bnrConfRisco: Banner,
    pub pnlConfBotoes: Panel,
    pub btnConfirmar: Button,
    pub btnCancelar: Button,
    pub chkEntendi: CheckBox,
    pub mdConfDetalhe: Markdown,
}

impl std::ops::Deref for FrmPrincipal {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPrincipal {
    /// Monta a instância de um frmPrincipal recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tmrJanela: Timer { id: handles::resolve(ui, root, "tmrJanela", "Timer", &mut problems) },
            tmrUsb: Timer { id: handles::resolve(ui, root, "tmrUsb", "Timer", &mut problems) },
            tmrVoltaUsb: Timer { id: handles::resolve(ui, root, "tmrVoltaUsb", "Timer", &mut problems) },
            mcpQa: McpServer { id: handles::resolve(ui, root, "mcpQa", "McpServer", &mut problems) },
            scrSecoes: ScrollBox { id: handles::resolve(ui, root, "scrSecoes", "ScrollBox", &mut problems) },
            navSecoes: NavigationRail { id: handles::resolve(ui, root, "navSecoes", "NavigationRail", &mut problems) },
            pnlCabecalho: Panel { id: handles::resolve(ui, root, "pnlCabecalho", "Panel", &mut problems) },
            btnAtualizar: Button { id: handles::resolve(ui, root, "btnAtualizar", "Button", &mut problems) },
            chpOrigem: Chip { id: handles::resolve(ui, root, "chpOrigem", "Chip", &mut problems) },
            pnlTitulos: Panel { id: handles::resolve(ui, root, "pnlTitulos", "Panel", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblDescricao: Label { id: handles::resolve(ui, root, "lblDescricao", "Label", &mut problems) },
            pnlUsbNovo: Panel { id: handles::resolve(ui, root, "pnlUsbNovo", "Panel", &mut problems) },
            btnUsbNovoBloquear: Button { id: handles::resolve(ui, root, "btnUsbNovoBloquear", "Button", &mut problems) },
            btnUsbNovoSempre: Button { id: handles::resolve(ui, root, "btnUsbNovoSempre", "Button", &mut problems) },
            btnUsbNovoUmaVez: Button { id: handles::resolve(ui, root, "btnUsbNovoUmaVez", "Button", &mut problems) },
            lblUsbNovo: Label { id: handles::resolve(ui, root, "lblUsbNovo", "Label", &mut problems) },
            pilhaSecoes: FormStack { id: handles::resolve(ui, root, "pilhaSecoes", "FormStack", &mut problems) },
            tstAvisos: ToastStack { id: handles::resolve(ui, root, "tstAvisos", "ToastStack", &mut problems) },
            pnlConfirmacao: Panel { id: handles::resolve(ui, root, "pnlConfirmacao", "Panel", &mut problems) },
            lblConfTitulo: Label { id: handles::resolve(ui, root, "lblConfTitulo", "Label", &mut problems) },
            bnrConfRisco: Banner { id: handles::resolve(ui, root, "bnrConfRisco", "Banner", &mut problems) },
            pnlConfBotoes: Panel { id: handles::resolve(ui, root, "pnlConfBotoes", "Panel", &mut problems) },
            btnConfirmar: Button { id: handles::resolve(ui, root, "btnConfirmar", "Button", &mut problems) },
            btnCancelar: Button { id: handles::resolve(ui, root, "btnCancelar", "Button", &mut problems) },
            chkEntendi: CheckBox { id: handles::resolve(ui, root, "chkEntendi", "CheckBox", &mut problems) },
            mdConfDetalhe: Markdown { id: handles::resolve(ui, root, "mdConfDetalhe", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPrincipal não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPrincipalComponents {
            form: instance.form,
            tmrJanela: instance.tmrJanela,
            tmrUsb: instance.tmrUsb,
            tmrVoltaUsb: instance.tmrVoltaUsb,
            mcpQa: instance.mcpQa,
            scrSecoes: instance.scrSecoes,
            navSecoes: instance.navSecoes,
            pnlCabecalho: instance.pnlCabecalho,
            btnAtualizar: instance.btnAtualizar,
            chpOrigem: instance.chpOrigem,
            pnlTitulos: instance.pnlTitulos,
            lblTitulo: instance.lblTitulo,
            lblDescricao: instance.lblDescricao,
            pnlUsbNovo: instance.pnlUsbNovo,
            btnUsbNovoBloquear: instance.btnUsbNovoBloquear,
            btnUsbNovoSempre: instance.btnUsbNovoSempre,
            btnUsbNovoUmaVez: instance.btnUsbNovoUmaVez,
            lblUsbNovo: instance.lblUsbNovo,
            pilhaSecoes: instance.pilhaSecoes,
            tstAvisos: instance.tstAvisos,
            pnlConfirmacao: instance.pnlConfirmacao,
            lblConfTitulo: instance.lblConfTitulo,
            bnrConfRisco: instance.bnrConfRisco,
            pnlConfBotoes: instance.pnlConfBotoes,
            btnConfirmar: instance.btnConfirmar,
            btnCancelar: instance.btnCancelar,
            chkEntendi: instance.chkEntendi,
            mdConfDetalhe: instance.mdConfDetalhe,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPrincipal aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPrincipal chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPrincipalComponents> {
        ui.form_components(ui.find_path("frmPrincipal")?)
    }

    /// Cria o frmPrincipal (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPrincipal")
    }

    /// Cria mais um frmPrincipal dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPrincipal`, `frmPrincipal2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPrincipalComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPrincipal")?;
        let name = ui.free_name_in(parent, "frmPrincipal");
        if let Err(e) = ui.set_name(root, &name).and_then(|_| ui.set_parent(root, Some(parent))) {
            ui.free(root);
            return Err(e);
        }
        // Como o componente Frame: sem `fill` próprio, transparente (G05).
        if matches!(ui.get_prop(root, "fill"), Ok(aylis::prelude::PropValue::Null)) {
            let _ = ui.set_prop(root, "fill", aylis::prelude::Color::TRANSPARENT);
        }
        ui.form_components(root).ok_or(aylis::prelude::Error::InvalidId)
    }

    /// Os componentes de uma instância do frmPrincipal (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPrincipalComponents> {
        ui.form_components(root)
    }

    /// O frmPrincipal aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPrincipal, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPrincipal> {
        ui.form_instance(ui.find_path("frmPrincipal")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPrincipal> {
        let form = ui.find_path("frmPrincipal")?;
        ui.form_instance_mut(form)
    }

    /// O Banner deste form com o nome (`None` se não há um Banner com ele).
    pub fn find_banner(&self, name: &str) -> Option<Banner> {
        match name {
            "bnrConfRisco" => Some(self.bnrConfRisco),
            _ => None,
        }
    }

    /// O Banner que disparou o evento (`None` se o `sender` não é um Banner deste form).
    pub fn sender_as_banner(&self, ui: &Ui, sender: ComponentId) -> Option<Banner> {
        self.find_banner(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnAtualizar" => Some(self.btnAtualizar),
            "btnUsbNovoBloquear" => Some(self.btnUsbNovoBloquear),
            "btnUsbNovoSempre" => Some(self.btnUsbNovoSempre),
            "btnUsbNovoUmaVez" => Some(self.btnUsbNovoUmaVez),
            "btnConfirmar" => Some(self.btnConfirmar),
            "btnCancelar" => Some(self.btnCancelar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkEntendi" => Some(self.chkEntendi),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Chip deste form com o nome (`None` se não há um Chip com ele).
    pub fn find_chip(&self, name: &str) -> Option<Chip> {
        match name {
            "chpOrigem" => Some(self.chpOrigem),
            _ => None,
        }
    }

    /// O Chip que disparou o evento (`None` se o `sender` não é um Chip deste form).
    pub fn sender_as_chip(&self, ui: &Ui, sender: ComponentId) -> Option<Chip> {
        self.find_chip(ui.name(sender)?)
    }

    /// O FormStack deste form com o nome (`None` se não há um FormStack com ele).
    pub fn find_form_stack(&self, name: &str) -> Option<FormStack> {
        match name {
            "pilhaSecoes" => Some(self.pilhaSecoes),
            _ => None,
        }
    }

    /// O FormStack que disparou o evento (`None` se o `sender` não é um FormStack deste form).
    pub fn sender_as_form_stack(&self, ui: &Ui, sender: ComponentId) -> Option<FormStack> {
        self.find_form_stack(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            "lblDescricao" => Some(self.lblDescricao),
            "lblUsbNovo" => Some(self.lblUsbNovo),
            "lblConfTitulo" => Some(self.lblConfTitulo),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Markdown deste form com o nome (`None` se não há um Markdown com ele).
    pub fn find_markdown(&self, name: &str) -> Option<Markdown> {
        match name {
            "mdConfDetalhe" => Some(self.mdConfDetalhe),
            _ => None,
        }
    }

    /// O Markdown que disparou o evento (`None` se o `sender` não é um Markdown deste form).
    pub fn sender_as_markdown(&self, ui: &Ui, sender: ComponentId) -> Option<Markdown> {
        self.find_markdown(ui.name(sender)?)
    }

    /// O McpServer deste form com o nome (`None` se não há um McpServer com ele).
    pub fn find_mcp_server(&self, name: &str) -> Option<McpServer> {
        match name {
            "mcpQa" => Some(self.mcpQa),
            _ => None,
        }
    }

    /// O McpServer que disparou o evento (`None` se o `sender` não é um McpServer deste form).
    pub fn sender_as_mcp_server(&self, ui: &Ui, sender: ComponentId) -> Option<McpServer> {
        self.find_mcp_server(ui.name(sender)?)
    }

    /// O NavigationRail deste form com o nome (`None` se não há um NavigationRail com ele).
    pub fn find_navigation_rail(&self, name: &str) -> Option<NavigationRail> {
        match name {
            "navSecoes" => Some(self.navSecoes),
            _ => None,
        }
    }

    /// O NavigationRail que disparou o evento (`None` se o `sender` não é um NavigationRail deste form).
    pub fn sender_as_navigation_rail(&self, ui: &Ui, sender: ComponentId) -> Option<NavigationRail> {
        self.find_navigation_rail(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlCabecalho" => Some(self.pnlCabecalho),
            "pnlTitulos" => Some(self.pnlTitulos),
            "pnlUsbNovo" => Some(self.pnlUsbNovo),
            "pnlConfirmacao" => Some(self.pnlConfirmacao),
            "pnlConfBotoes" => Some(self.pnlConfBotoes),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "scrSecoes" => Some(self.scrSecoes),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrJanela" => Some(self.tmrJanela),
            "tmrUsb" => Some(self.tmrUsb),
            "tmrVoltaUsb" => Some(self.tmrVoltaUsb),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }

    /// O ToastStack deste form com o nome (`None` se não há um ToastStack com ele).
    pub fn find_toast_stack(&self, name: &str) -> Option<ToastStack> {
        match name {
            "tstAvisos" => Some(self.tstAvisos),
            _ => None,
        }
    }

    /// O ToastStack que disparou o evento (`None` se o `sender` não é um ToastStack deste form).
    pub fn sender_as_toast_stack(&self, ui: &Ui, sender: ComponentId) -> Option<ToastStack> {
        self.find_toast_stack(ui.name(sender)?)
    }
}
