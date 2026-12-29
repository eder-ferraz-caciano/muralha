
/// O form frmMcp: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmMcp {
    pub form: Form,
    pub tmrMcp: Timer,
    pub bnrMcp: Banner,
    pub pnlMcpTopo: Panel,
    pub swtMcp: Switch,
    pub lblMcpEstado: Label,
    pub pnlMcpDireita: Panel,
    pub pnlMcpComo: Panel,
    pub lblMcpComoRotulo: Label,
    pub mdMcpComo: Markdown,
    pub pnlMcpAuditoria: Panel,
    pub lblMcpAuditoriaRotulo: Label,
    pub mdAuditoria: Markdown,
    pub pnlPropostas: Panel,
    pub lblPropostasRotulo: Label,
    pub pnlPropBotoes: Panel,
    pub btnRevisar: Button,
    pub btnRecusar: Button,
    pub lblPropostas: Label,
    pub lstPropostas: ListBox,
    pub mdProposta: Markdown,
    pub data: super::mcp_mcp::Data,
}

/// Os componentes do frmMcp sem o estado, para o código fora dos handlers
/// (`FrmMcp::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmMcpComponents {
    pub form: Form,
    pub tmrMcp: Timer,
    pub bnrMcp: Banner,
    pub pnlMcpTopo: Panel,
    pub swtMcp: Switch,
    pub lblMcpEstado: Label,
    pub pnlMcpDireita: Panel,
    pub pnlMcpComo: Panel,
    pub lblMcpComoRotulo: Label,
    pub mdMcpComo: Markdown,
    pub pnlMcpAuditoria: Panel,
    pub lblMcpAuditoriaRotulo: Label,
    pub mdAuditoria: Markdown,
    pub pnlPropostas: Panel,
    pub lblPropostasRotulo: Label,
    pub pnlPropBotoes: Panel,
    pub btnRevisar: Button,
    pub btnRecusar: Button,
    pub lblPropostas: Label,
    pub lstPropostas: ListBox,
    pub mdProposta: Markdown,
}

impl std::ops::Deref for FrmMcp {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmMcp {
    /// Monta a instância de um frmMcp recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tmrMcp: Timer { id: handles::resolve(ui, root, "tmrMcp", "Timer", &mut problems) },
            bnrMcp: Banner { id: handles::resolve(ui, root, "bnrMcp", "Banner", &mut problems) },
            pnlMcpTopo: Panel { id: handles::resolve(ui, root, "pnlMcpTopo", "Panel", &mut problems) },
            swtMcp: Switch { id: handles::resolve(ui, root, "swtMcp", "Switch", &mut problems) },
            lblMcpEstado: Label { id: handles::resolve(ui, root, "lblMcpEstado", "Label", &mut problems) },
            pnlMcpDireita: Panel { id: handles::resolve(ui, root, "pnlMcpDireita", "Panel", &mut problems) },
            pnlMcpComo: Panel { id: handles::resolve(ui, root, "pnlMcpComo", "Panel", &mut problems) },
            lblMcpComoRotulo: Label { id: handles::resolve(ui, root, "lblMcpComoRotulo", "Label", &mut problems) },
            mdMcpComo: Markdown { id: handles::resolve(ui, root, "mdMcpComo", "Markdown", &mut problems) },
            pnlMcpAuditoria: Panel { id: handles::resolve(ui, root, "pnlMcpAuditoria", "Panel", &mut problems) },
            lblMcpAuditoriaRotulo: Label { id: handles::resolve(ui, root, "lblMcpAuditoriaRotulo", "Label", &mut problems) },
            mdAuditoria: Markdown { id: handles::resolve(ui, root, "mdAuditoria", "Markdown", &mut problems) },
            pnlPropostas: Panel { id: handles::resolve(ui, root, "pnlPropostas", "Panel", &mut problems) },
            lblPropostasRotulo: Label { id: handles::resolve(ui, root, "lblPropostasRotulo", "Label", &mut problems) },
            pnlPropBotoes: Panel { id: handles::resolve(ui, root, "pnlPropBotoes", "Panel", &mut problems) },
            btnRevisar: Button { id: handles::resolve(ui, root, "btnRevisar", "Button", &mut problems) },
            btnRecusar: Button { id: handles::resolve(ui, root, "btnRecusar", "Button", &mut problems) },
            lblPropostas: Label { id: handles::resolve(ui, root, "lblPropostas", "Label", &mut problems) },
            lstPropostas: ListBox { id: handles::resolve(ui, root, "lstPropostas", "ListBox", &mut problems) },
            mdProposta: Markdown { id: handles::resolve(ui, root, "mdProposta", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmMcp não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmMcpComponents {
            form: instance.form,
            tmrMcp: instance.tmrMcp,
            bnrMcp: instance.bnrMcp,
            pnlMcpTopo: instance.pnlMcpTopo,
            swtMcp: instance.swtMcp,
            lblMcpEstado: instance.lblMcpEstado,
            pnlMcpDireita: instance.pnlMcpDireita,
            pnlMcpComo: instance.pnlMcpComo,
            lblMcpComoRotulo: instance.lblMcpComoRotulo,
            mdMcpComo: instance.mdMcpComo,
            pnlMcpAuditoria: instance.pnlMcpAuditoria,
            lblMcpAuditoriaRotulo: instance.lblMcpAuditoriaRotulo,
            mdAuditoria: instance.mdAuditoria,
            pnlPropostas: instance.pnlPropostas,
            lblPropostasRotulo: instance.lblPropostasRotulo,
            pnlPropBotoes: instance.pnlPropBotoes,
            btnRevisar: instance.btnRevisar,
            btnRecusar: instance.btnRecusar,
            lblPropostas: instance.lblPropostas,
            lstPropostas: instance.lstPropostas,
            mdProposta: instance.mdProposta,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmMcp aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmMcp chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmMcpComponents> {
        ui.form_components(ui.find_path("frmMcp")?)
    }

    /// Cria o frmMcp (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmMcp")
    }

    /// Cria mais um frmMcp dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmMcp`, `frmMcp2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmMcpComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmMcp")?;
        let name = ui.free_name_in(parent, "frmMcp");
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

    /// Os componentes de uma instância do frmMcp (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmMcpComponents> {
        ui.form_components(root)
    }

    /// O frmMcp aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmMcp, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmMcp> {
        ui.form_instance(ui.find_path("frmMcp")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmMcp> {
        let form = ui.find_path("frmMcp")?;
        ui.form_instance_mut(form)
    }

    /// O Banner deste form com o nome (`None` se não há um Banner com ele).
    pub fn find_banner(&self, name: &str) -> Option<Banner> {
        match name {
            "bnrMcp" => Some(self.bnrMcp),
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
            "btnRevisar" => Some(self.btnRevisar),
            "btnRecusar" => Some(self.btnRecusar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblMcpEstado" => Some(self.lblMcpEstado),
            "lblMcpComoRotulo" => Some(self.lblMcpComoRotulo),
            "lblMcpAuditoriaRotulo" => Some(self.lblMcpAuditoriaRotulo),
            "lblPropostasRotulo" => Some(self.lblPropostasRotulo),
            "lblPropostas" => Some(self.lblPropostas),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O ListBox deste form com o nome (`None` se não há um ListBox com ele).
    pub fn find_list_box(&self, name: &str) -> Option<ListBox> {
        match name {
            "lstPropostas" => Some(self.lstPropostas),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O Markdown deste form com o nome (`None` se não há um Markdown com ele).
    pub fn find_markdown(&self, name: &str) -> Option<Markdown> {
        match name {
            "mdMcpComo" => Some(self.mdMcpComo),
            "mdAuditoria" => Some(self.mdAuditoria),
            "mdProposta" => Some(self.mdProposta),
            _ => None,
        }
    }

    /// O Markdown que disparou o evento (`None` se o `sender` não é um Markdown deste form).
    pub fn sender_as_markdown(&self, ui: &Ui, sender: ComponentId) -> Option<Markdown> {
        self.find_markdown(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlMcpTopo" => Some(self.pnlMcpTopo),
            "pnlMcpDireita" => Some(self.pnlMcpDireita),
            "pnlMcpComo" => Some(self.pnlMcpComo),
            "pnlMcpAuditoria" => Some(self.pnlMcpAuditoria),
            "pnlPropostas" => Some(self.pnlPropostas),
            "pnlPropBotoes" => Some(self.pnlPropBotoes),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Switch deste form com o nome (`None` se não há um Switch com ele).
    pub fn find_switch(&self, name: &str) -> Option<Switch> {
        match name {
            "swtMcp" => Some(self.swtMcp),
            _ => None,
        }
    }

    /// O Switch que disparou o evento (`None` se o `sender` não é um Switch deste form).
    pub fn sender_as_switch(&self, ui: &Ui, sender: ComponentId) -> Option<Switch> {
        self.find_switch(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrMcp" => Some(self.tmrMcp),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
