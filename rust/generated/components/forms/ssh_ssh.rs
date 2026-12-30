
/// O form frmSsh: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmSsh {
    pub form: Form,
    pub pnlSshTopo: Panel,
    pub pnlSshBotoes: Panel,
    pub btnSshCasa: Button,
    pub btnSshBoot: Button,
    pub btnSshLigar: Button,
    pub chkSshBoot: CheckBox,
    pub lblSshEstado: Label,
    pub pnlSshQuem: Panel,
    pub lblSshQuemRotulo: Label,
    pub mdSshQuem: Markdown,
    pub pnlSshDetalhe: Panel,
    pub lblSshDetalheRotulo: Label,
    pub mdSsh: Markdown,
    pub data: super::ssh_ssh::Data,
}

/// Os componentes do frmSsh sem o estado, para o código fora dos handlers
/// (`FrmSsh::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmSshComponents {
    pub form: Form,
    pub pnlSshTopo: Panel,
    pub pnlSshBotoes: Panel,
    pub btnSshCasa: Button,
    pub btnSshBoot: Button,
    pub btnSshLigar: Button,
    pub chkSshBoot: CheckBox,
    pub lblSshEstado: Label,
    pub pnlSshQuem: Panel,
    pub lblSshQuemRotulo: Label,
    pub mdSshQuem: Markdown,
    pub pnlSshDetalhe: Panel,
    pub lblSshDetalheRotulo: Label,
    pub mdSsh: Markdown,
}

impl std::ops::Deref for FrmSsh {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmSsh {
    /// Monta a instância de um frmSsh recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlSshTopo: Panel { id: handles::resolve(ui, root, "pnlSshTopo", "Panel", &mut problems) },
            pnlSshBotoes: Panel { id: handles::resolve(ui, root, "pnlSshBotoes", "Panel", &mut problems) },
            btnSshCasa: Button { id: handles::resolve(ui, root, "btnSshCasa", "Button", &mut problems) },
            btnSshBoot: Button { id: handles::resolve(ui, root, "btnSshBoot", "Button", &mut problems) },
            btnSshLigar: Button { id: handles::resolve(ui, root, "btnSshLigar", "Button", &mut problems) },
            chkSshBoot: CheckBox { id: handles::resolve(ui, root, "chkSshBoot", "CheckBox", &mut problems) },
            lblSshEstado: Label { id: handles::resolve(ui, root, "lblSshEstado", "Label", &mut problems) },
            pnlSshQuem: Panel { id: handles::resolve(ui, root, "pnlSshQuem", "Panel", &mut problems) },
            lblSshQuemRotulo: Label { id: handles::resolve(ui, root, "lblSshQuemRotulo", "Label", &mut problems) },
            mdSshQuem: Markdown { id: handles::resolve(ui, root, "mdSshQuem", "Markdown", &mut problems) },
            pnlSshDetalhe: Panel { id: handles::resolve(ui, root, "pnlSshDetalhe", "Panel", &mut problems) },
            lblSshDetalheRotulo: Label { id: handles::resolve(ui, root, "lblSshDetalheRotulo", "Label", &mut problems) },
            mdSsh: Markdown { id: handles::resolve(ui, root, "mdSsh", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmSsh não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmSshComponents {
            form: instance.form,
            pnlSshTopo: instance.pnlSshTopo,
            pnlSshBotoes: instance.pnlSshBotoes,
            btnSshCasa: instance.btnSshCasa,
            btnSshBoot: instance.btnSshBoot,
            btnSshLigar: instance.btnSshLigar,
            chkSshBoot: instance.chkSshBoot,
            lblSshEstado: instance.lblSshEstado,
            pnlSshQuem: instance.pnlSshQuem,
            lblSshQuemRotulo: instance.lblSshQuemRotulo,
            mdSshQuem: instance.mdSshQuem,
            pnlSshDetalhe: instance.pnlSshDetalhe,
            lblSshDetalheRotulo: instance.lblSshDetalheRotulo,
            mdSsh: instance.mdSsh,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmSsh aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmSsh chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmSshComponents> {
        ui.form_components(ui.find_path("frmSsh")?)
    }

    /// Cria o frmSsh (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmSsh")
    }

    /// Cria mais um frmSsh dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmSsh`, `frmSsh2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmSshComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmSsh")?;
        let name = ui.free_name_in(parent, "frmSsh");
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

    /// Os componentes de uma instância do frmSsh (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmSshComponents> {
        ui.form_components(root)
    }

    /// O frmSsh aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmSsh, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmSsh> {
        ui.form_instance(ui.find_path("frmSsh")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmSsh> {
        let form = ui.find_path("frmSsh")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnSshCasa" => Some(self.btnSshCasa),
            "btnSshBoot" => Some(self.btnSshBoot),
            "btnSshLigar" => Some(self.btnSshLigar),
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
            "chkSshBoot" => Some(self.chkSshBoot),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblSshEstado" => Some(self.lblSshEstado),
            "lblSshQuemRotulo" => Some(self.lblSshQuemRotulo),
            "lblSshDetalheRotulo" => Some(self.lblSshDetalheRotulo),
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
            "mdSshQuem" => Some(self.mdSshQuem),
            "mdSsh" => Some(self.mdSsh),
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
            "pnlSshTopo" => Some(self.pnlSshTopo),
            "pnlSshBotoes" => Some(self.pnlSshBotoes),
            "pnlSshQuem" => Some(self.pnlSshQuem),
            "pnlSshDetalhe" => Some(self.pnlSshDetalhe),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
