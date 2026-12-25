
/// O form frmPresets: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPresets {
    pub form: Form,
    pub pnlListaPresets: Panel,
    pub lblListaPresetsRotulo: Label,
    pub lstPresets: ListBox,
    pub pnlPreset: Panel,
    pub lblPresetTitulo: Label,
    pub lblPresetDescricao: Label,
    pub pnlPresetPorta: Panel,
    pub edtPortaPreset: Edit,
    pub pnlPresetBotoes: Panel,
    pub btnAplicarPreset: Button,
    pub lblPreviaRotulo: Label,
    pub mdPrevia: Markdown,
    pub data: super::presets_presets::Data,
}

/// Os componentes do frmPresets sem o estado, para o código fora dos handlers
/// (`FrmPresets::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPresetsComponents {
    pub form: Form,
    pub pnlListaPresets: Panel,
    pub lblListaPresetsRotulo: Label,
    pub lstPresets: ListBox,
    pub pnlPreset: Panel,
    pub lblPresetTitulo: Label,
    pub lblPresetDescricao: Label,
    pub pnlPresetPorta: Panel,
    pub edtPortaPreset: Edit,
    pub pnlPresetBotoes: Panel,
    pub btnAplicarPreset: Button,
    pub lblPreviaRotulo: Label,
    pub mdPrevia: Markdown,
}

impl std::ops::Deref for FrmPresets {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPresets {
    /// Monta a instância de um frmPresets recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlListaPresets: Panel { id: handles::resolve(ui, root, "pnlListaPresets", "Panel", &mut problems) },
            lblListaPresetsRotulo: Label { id: handles::resolve(ui, root, "lblListaPresetsRotulo", "Label", &mut problems) },
            lstPresets: ListBox { id: handles::resolve(ui, root, "lstPresets", "ListBox", &mut problems) },
            pnlPreset: Panel { id: handles::resolve(ui, root, "pnlPreset", "Panel", &mut problems) },
            lblPresetTitulo: Label { id: handles::resolve(ui, root, "lblPresetTitulo", "Label", &mut problems) },
            lblPresetDescricao: Label { id: handles::resolve(ui, root, "lblPresetDescricao", "Label", &mut problems) },
            pnlPresetPorta: Panel { id: handles::resolve(ui, root, "pnlPresetPorta", "Panel", &mut problems) },
            edtPortaPreset: Edit { id: handles::resolve(ui, root, "edtPortaPreset", "Edit", &mut problems) },
            pnlPresetBotoes: Panel { id: handles::resolve(ui, root, "pnlPresetBotoes", "Panel", &mut problems) },
            btnAplicarPreset: Button { id: handles::resolve(ui, root, "btnAplicarPreset", "Button", &mut problems) },
            lblPreviaRotulo: Label { id: handles::resolve(ui, root, "lblPreviaRotulo", "Label", &mut problems) },
            mdPrevia: Markdown { id: handles::resolve(ui, root, "mdPrevia", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPresets não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPresetsComponents {
            form: instance.form,
            pnlListaPresets: instance.pnlListaPresets,
            lblListaPresetsRotulo: instance.lblListaPresetsRotulo,
            lstPresets: instance.lstPresets,
            pnlPreset: instance.pnlPreset,
            lblPresetTitulo: instance.lblPresetTitulo,
            lblPresetDescricao: instance.lblPresetDescricao,
            pnlPresetPorta: instance.pnlPresetPorta,
            edtPortaPreset: instance.edtPortaPreset,
            pnlPresetBotoes: instance.pnlPresetBotoes,
            btnAplicarPreset: instance.btnAplicarPreset,
            lblPreviaRotulo: instance.lblPreviaRotulo,
            mdPrevia: instance.mdPrevia,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPresets aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPresets chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPresetsComponents> {
        ui.form_components(ui.find_path("frmPresets")?)
    }

    /// Cria o frmPresets (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPresets")
    }

    /// Cria mais um frmPresets dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPresets`, `frmPresets2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPresetsComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPresets")?;
        let name = ui.free_name_in(parent, "frmPresets");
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

    /// Os componentes de uma instância do frmPresets (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPresetsComponents> {
        ui.form_components(root)
    }

    /// O frmPresets aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPresets, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPresets> {
        ui.form_instance(ui.find_path("frmPresets")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPresets> {
        let form = ui.find_path("frmPresets")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnAplicarPreset" => Some(self.btnAplicarPreset),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtPortaPreset" => Some(self.edtPortaPreset),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblListaPresetsRotulo" => Some(self.lblListaPresetsRotulo),
            "lblPresetTitulo" => Some(self.lblPresetTitulo),
            "lblPresetDescricao" => Some(self.lblPresetDescricao),
            "lblPreviaRotulo" => Some(self.lblPreviaRotulo),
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
            "lstPresets" => Some(self.lstPresets),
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
            "mdPrevia" => Some(self.mdPrevia),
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
            "pnlListaPresets" => Some(self.pnlListaPresets),
            "pnlPreset" => Some(self.pnlPreset),
            "pnlPresetPorta" => Some(self.pnlPresetPorta),
            "pnlPresetBotoes" => Some(self.pnlPresetBotoes),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
