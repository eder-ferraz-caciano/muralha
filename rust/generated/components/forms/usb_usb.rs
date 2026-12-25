
/// O form frmUsb: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmUsb {
    pub form: Form,
    pub pnlUsbTopo: Panel,
    pub lblUsbEstado: Label,
    pub pnlListaUsb: Panel,
    pub lblListaUsbRotulo: Label,
    pub lstUsb: ListBox,
    pub pnlUsbDetalhe: Panel,
    pub lblUsbTitulo: Label,
    pub pnlUsbBotoes: Panel,
    pub btnUsbBloquear: Button,
    pub btnUsbSempre: Button,
    pub btnUsbUmaVez: Button,
    pub estUsb: EmptyState,
    pub mdUsb: Markdown,
    pub data: super::usb_usb::Data,
}

/// Os componentes do frmUsb sem o estado, para o código fora dos handlers
/// (`FrmUsb::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmUsbComponents {
    pub form: Form,
    pub pnlUsbTopo: Panel,
    pub lblUsbEstado: Label,
    pub pnlListaUsb: Panel,
    pub lblListaUsbRotulo: Label,
    pub lstUsb: ListBox,
    pub pnlUsbDetalhe: Panel,
    pub lblUsbTitulo: Label,
    pub pnlUsbBotoes: Panel,
    pub btnUsbBloquear: Button,
    pub btnUsbSempre: Button,
    pub btnUsbUmaVez: Button,
    pub estUsb: EmptyState,
    pub mdUsb: Markdown,
}

impl std::ops::Deref for FrmUsb {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmUsb {
    /// Monta a instância de um frmUsb recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlUsbTopo: Panel { id: handles::resolve(ui, root, "pnlUsbTopo", "Panel", &mut problems) },
            lblUsbEstado: Label { id: handles::resolve(ui, root, "lblUsbEstado", "Label", &mut problems) },
            pnlListaUsb: Panel { id: handles::resolve(ui, root, "pnlListaUsb", "Panel", &mut problems) },
            lblListaUsbRotulo: Label { id: handles::resolve(ui, root, "lblListaUsbRotulo", "Label", &mut problems) },
            lstUsb: ListBox { id: handles::resolve(ui, root, "lstUsb", "ListBox", &mut problems) },
            pnlUsbDetalhe: Panel { id: handles::resolve(ui, root, "pnlUsbDetalhe", "Panel", &mut problems) },
            lblUsbTitulo: Label { id: handles::resolve(ui, root, "lblUsbTitulo", "Label", &mut problems) },
            pnlUsbBotoes: Panel { id: handles::resolve(ui, root, "pnlUsbBotoes", "Panel", &mut problems) },
            btnUsbBloquear: Button { id: handles::resolve(ui, root, "btnUsbBloquear", "Button", &mut problems) },
            btnUsbSempre: Button { id: handles::resolve(ui, root, "btnUsbSempre", "Button", &mut problems) },
            btnUsbUmaVez: Button { id: handles::resolve(ui, root, "btnUsbUmaVez", "Button", &mut problems) },
            estUsb: EmptyState { id: handles::resolve(ui, root, "estUsb", "EmptyState", &mut problems) },
            mdUsb: Markdown { id: handles::resolve(ui, root, "mdUsb", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmUsb não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmUsbComponents {
            form: instance.form,
            pnlUsbTopo: instance.pnlUsbTopo,
            lblUsbEstado: instance.lblUsbEstado,
            pnlListaUsb: instance.pnlListaUsb,
            lblListaUsbRotulo: instance.lblListaUsbRotulo,
            lstUsb: instance.lstUsb,
            pnlUsbDetalhe: instance.pnlUsbDetalhe,
            lblUsbTitulo: instance.lblUsbTitulo,
            pnlUsbBotoes: instance.pnlUsbBotoes,
            btnUsbBloquear: instance.btnUsbBloquear,
            btnUsbSempre: instance.btnUsbSempre,
            btnUsbUmaVez: instance.btnUsbUmaVez,
            estUsb: instance.estUsb,
            mdUsb: instance.mdUsb,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmUsb aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmUsb chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmUsbComponents> {
        ui.form_components(ui.find_path("frmUsb")?)
    }

    /// Cria o frmUsb (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmUsb")
    }

    /// Cria mais um frmUsb dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmUsb`, `frmUsb2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmUsbComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmUsb")?;
        let name = ui.free_name_in(parent, "frmUsb");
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

    /// Os componentes de uma instância do frmUsb (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmUsbComponents> {
        ui.form_components(root)
    }

    /// O frmUsb aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmUsb, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmUsb> {
        ui.form_instance(ui.find_path("frmUsb")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmUsb> {
        let form = ui.find_path("frmUsb")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnUsbBloquear" => Some(self.btnUsbBloquear),
            "btnUsbSempre" => Some(self.btnUsbSempre),
            "btnUsbUmaVez" => Some(self.btnUsbUmaVez),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O EmptyState deste form com o nome (`None` se não há um EmptyState com ele).
    pub fn find_empty_state(&self, name: &str) -> Option<EmptyState> {
        match name {
            "estUsb" => Some(self.estUsb),
            _ => None,
        }
    }

    /// O EmptyState que disparou o evento (`None` se o `sender` não é um EmptyState deste form).
    pub fn sender_as_empty_state(&self, ui: &Ui, sender: ComponentId) -> Option<EmptyState> {
        self.find_empty_state(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblUsbEstado" => Some(self.lblUsbEstado),
            "lblListaUsbRotulo" => Some(self.lblListaUsbRotulo),
            "lblUsbTitulo" => Some(self.lblUsbTitulo),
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
            "lstUsb" => Some(self.lstUsb),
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
            "mdUsb" => Some(self.mdUsb),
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
            "pnlUsbTopo" => Some(self.pnlUsbTopo),
            "pnlListaUsb" => Some(self.pnlListaUsb),
            "pnlUsbDetalhe" => Some(self.pnlUsbDetalhe),
            "pnlUsbBotoes" => Some(self.pnlUsbBotoes),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
