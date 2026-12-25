
/// O form frmBloqueios: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmBloqueios {
    pub form: Form,
    pub pnlBloqueiosTopo: Panel,
    pub btnLerJournal: Button,
    pub lblBloqueiosEstado: Label,
    pub pnlOrigens: Panel,
    pub lblOrigensRotulo: Label,
    pub mdOrigens: Markdown,
    pub pnlTentativas: Panel,
    pub lblTentativasRotulo: Label,
    pub estBloqueios: EmptyState,
    pub mdTentativas: Markdown,
    pub data: super::bloqueios_bloqueios::Data,
}

/// Os componentes do frmBloqueios sem o estado, para o código fora dos handlers
/// (`FrmBloqueios::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmBloqueiosComponents {
    pub form: Form,
    pub pnlBloqueiosTopo: Panel,
    pub btnLerJournal: Button,
    pub lblBloqueiosEstado: Label,
    pub pnlOrigens: Panel,
    pub lblOrigensRotulo: Label,
    pub mdOrigens: Markdown,
    pub pnlTentativas: Panel,
    pub lblTentativasRotulo: Label,
    pub estBloqueios: EmptyState,
    pub mdTentativas: Markdown,
}

impl std::ops::Deref for FrmBloqueios {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmBloqueios {
    /// Monta a instância de um frmBloqueios recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlBloqueiosTopo: Panel { id: handles::resolve(ui, root, "pnlBloqueiosTopo", "Panel", &mut problems) },
            btnLerJournal: Button { id: handles::resolve(ui, root, "btnLerJournal", "Button", &mut problems) },
            lblBloqueiosEstado: Label { id: handles::resolve(ui, root, "lblBloqueiosEstado", "Label", &mut problems) },
            pnlOrigens: Panel { id: handles::resolve(ui, root, "pnlOrigens", "Panel", &mut problems) },
            lblOrigensRotulo: Label { id: handles::resolve(ui, root, "lblOrigensRotulo", "Label", &mut problems) },
            mdOrigens: Markdown { id: handles::resolve(ui, root, "mdOrigens", "Markdown", &mut problems) },
            pnlTentativas: Panel { id: handles::resolve(ui, root, "pnlTentativas", "Panel", &mut problems) },
            lblTentativasRotulo: Label { id: handles::resolve(ui, root, "lblTentativasRotulo", "Label", &mut problems) },
            estBloqueios: EmptyState { id: handles::resolve(ui, root, "estBloqueios", "EmptyState", &mut problems) },
            mdTentativas: Markdown { id: handles::resolve(ui, root, "mdTentativas", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmBloqueios não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmBloqueiosComponents {
            form: instance.form,
            pnlBloqueiosTopo: instance.pnlBloqueiosTopo,
            btnLerJournal: instance.btnLerJournal,
            lblBloqueiosEstado: instance.lblBloqueiosEstado,
            pnlOrigens: instance.pnlOrigens,
            lblOrigensRotulo: instance.lblOrigensRotulo,
            mdOrigens: instance.mdOrigens,
            pnlTentativas: instance.pnlTentativas,
            lblTentativasRotulo: instance.lblTentativasRotulo,
            estBloqueios: instance.estBloqueios,
            mdTentativas: instance.mdTentativas,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmBloqueios aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmBloqueios chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmBloqueiosComponents> {
        ui.form_components(ui.find_path("frmBloqueios")?)
    }

    /// Cria o frmBloqueios (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmBloqueios")
    }

    /// Cria mais um frmBloqueios dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmBloqueios`, `frmBloqueios2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmBloqueiosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmBloqueios")?;
        let name = ui.free_name_in(parent, "frmBloqueios");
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

    /// Os componentes de uma instância do frmBloqueios (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmBloqueiosComponents> {
        ui.form_components(root)
    }

    /// O frmBloqueios aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmBloqueios, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmBloqueios> {
        ui.form_instance(ui.find_path("frmBloqueios")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmBloqueios> {
        let form = ui.find_path("frmBloqueios")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnLerJournal" => Some(self.btnLerJournal),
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
            "estBloqueios" => Some(self.estBloqueios),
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
            "lblBloqueiosEstado" => Some(self.lblBloqueiosEstado),
            "lblOrigensRotulo" => Some(self.lblOrigensRotulo),
            "lblTentativasRotulo" => Some(self.lblTentativasRotulo),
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
            "mdOrigens" => Some(self.mdOrigens),
            "mdTentativas" => Some(self.mdTentativas),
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
            "pnlBloqueiosTopo" => Some(self.pnlBloqueiosTopo),
            "pnlOrigens" => Some(self.pnlOrigens),
            "pnlTentativas" => Some(self.pnlTentativas),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
