
/// O form frmZonas: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmZonas {
    pub form: Form,
    pub pnlListaZonas: Panel,
    pub lblListaZonasRotulo: Label,
    pub swtSemUso: Switch,
    pub lstZonas: ListBox,
    pub pnlDetalheZona: Panel,
    pub lblZonaTitulo: Label,
    pub lblZonaAlcance: Label,
    pub mdZona: Markdown,
    pub data: super::zonas_zonas::Data,
}

/// Os componentes do frmZonas sem o estado, para o código fora dos handlers
/// (`FrmZonas::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmZonasComponents {
    pub form: Form,
    pub pnlListaZonas: Panel,
    pub lblListaZonasRotulo: Label,
    pub swtSemUso: Switch,
    pub lstZonas: ListBox,
    pub pnlDetalheZona: Panel,
    pub lblZonaTitulo: Label,
    pub lblZonaAlcance: Label,
    pub mdZona: Markdown,
}

impl std::ops::Deref for FrmZonas {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmZonas {
    /// Monta a instância de um frmZonas recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlListaZonas: Panel { id: handles::resolve(ui, root, "pnlListaZonas", "Panel", &mut problems) },
            lblListaZonasRotulo: Label { id: handles::resolve(ui, root, "lblListaZonasRotulo", "Label", &mut problems) },
            swtSemUso: Switch { id: handles::resolve(ui, root, "swtSemUso", "Switch", &mut problems) },
            lstZonas: ListBox { id: handles::resolve(ui, root, "lstZonas", "ListBox", &mut problems) },
            pnlDetalheZona: Panel { id: handles::resolve(ui, root, "pnlDetalheZona", "Panel", &mut problems) },
            lblZonaTitulo: Label { id: handles::resolve(ui, root, "lblZonaTitulo", "Label", &mut problems) },
            lblZonaAlcance: Label { id: handles::resolve(ui, root, "lblZonaAlcance", "Label", &mut problems) },
            mdZona: Markdown { id: handles::resolve(ui, root, "mdZona", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmZonas não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmZonasComponents {
            form: instance.form,
            pnlListaZonas: instance.pnlListaZonas,
            lblListaZonasRotulo: instance.lblListaZonasRotulo,
            swtSemUso: instance.swtSemUso,
            lstZonas: instance.lstZonas,
            pnlDetalheZona: instance.pnlDetalheZona,
            lblZonaTitulo: instance.lblZonaTitulo,
            lblZonaAlcance: instance.lblZonaAlcance,
            mdZona: instance.mdZona,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmZonas aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmZonas chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmZonasComponents> {
        ui.form_components(ui.find_path("frmZonas")?)
    }

    /// Cria o frmZonas (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmZonas")
    }

    /// Cria mais um frmZonas dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmZonas`, `frmZonas2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmZonasComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmZonas")?;
        let name = ui.free_name_in(parent, "frmZonas");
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

    /// Os componentes de uma instância do frmZonas (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmZonasComponents> {
        ui.form_components(root)
    }

    /// O frmZonas aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmZonas, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmZonas> {
        ui.form_instance(ui.find_path("frmZonas")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmZonas> {
        let form = ui.find_path("frmZonas")?;
        ui.form_instance_mut(form)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblListaZonasRotulo" => Some(self.lblListaZonasRotulo),
            "lblZonaTitulo" => Some(self.lblZonaTitulo),
            "lblZonaAlcance" => Some(self.lblZonaAlcance),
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
            "lstZonas" => Some(self.lstZonas),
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
            "mdZona" => Some(self.mdZona),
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
            "pnlListaZonas" => Some(self.pnlListaZonas),
            "pnlDetalheZona" => Some(self.pnlDetalheZona),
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
            "swtSemUso" => Some(self.swtSemUso),
            _ => None,
        }
    }

    /// O Switch que disparou o evento (`None` se o `sender` não é um Switch deste form).
    pub fn sender_as_switch(&self, ui: &Ui, sender: ComponentId) -> Option<Switch> {
        self.find_switch(ui.name(sender)?)
    }
}
