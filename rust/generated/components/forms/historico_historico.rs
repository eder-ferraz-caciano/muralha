
/// O form frmHistorico: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmHistorico {
    pub form: Form,
    pub pnlListaHistorico: Panel,
    pub lblListaHistoricoRotulo: Label,
    pub lstHistorico: ListBox,
    pub pnlRegistro: Panel,
    pub lblRegistroTitulo: Label,
    pub lblRegistroQuando: Label,
    pub pnlRegistroBotoes: Panel,
    pub btnDesfazer: Button,
    pub estHistorico: EmptyState,
    pub mdRegistro: Markdown,
    pub data: super::historico_historico::Data,
}

/// Os componentes do frmHistorico sem o estado, para o código fora dos handlers
/// (`FrmHistorico::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmHistoricoComponents {
    pub form: Form,
    pub pnlListaHistorico: Panel,
    pub lblListaHistoricoRotulo: Label,
    pub lstHistorico: ListBox,
    pub pnlRegistro: Panel,
    pub lblRegistroTitulo: Label,
    pub lblRegistroQuando: Label,
    pub pnlRegistroBotoes: Panel,
    pub btnDesfazer: Button,
    pub estHistorico: EmptyState,
    pub mdRegistro: Markdown,
}

impl std::ops::Deref for FrmHistorico {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmHistorico {
    /// Monta a instância de um frmHistorico recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlListaHistorico: Panel { id: handles::resolve(ui, root, "pnlListaHistorico", "Panel", &mut problems) },
            lblListaHistoricoRotulo: Label { id: handles::resolve(ui, root, "lblListaHistoricoRotulo", "Label", &mut problems) },
            lstHistorico: ListBox { id: handles::resolve(ui, root, "lstHistorico", "ListBox", &mut problems) },
            pnlRegistro: Panel { id: handles::resolve(ui, root, "pnlRegistro", "Panel", &mut problems) },
            lblRegistroTitulo: Label { id: handles::resolve(ui, root, "lblRegistroTitulo", "Label", &mut problems) },
            lblRegistroQuando: Label { id: handles::resolve(ui, root, "lblRegistroQuando", "Label", &mut problems) },
            pnlRegistroBotoes: Panel { id: handles::resolve(ui, root, "pnlRegistroBotoes", "Panel", &mut problems) },
            btnDesfazer: Button { id: handles::resolve(ui, root, "btnDesfazer", "Button", &mut problems) },
            estHistorico: EmptyState { id: handles::resolve(ui, root, "estHistorico", "EmptyState", &mut problems) },
            mdRegistro: Markdown { id: handles::resolve(ui, root, "mdRegistro", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmHistorico não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmHistoricoComponents {
            form: instance.form,
            pnlListaHistorico: instance.pnlListaHistorico,
            lblListaHistoricoRotulo: instance.lblListaHistoricoRotulo,
            lstHistorico: instance.lstHistorico,
            pnlRegistro: instance.pnlRegistro,
            lblRegistroTitulo: instance.lblRegistroTitulo,
            lblRegistroQuando: instance.lblRegistroQuando,
            pnlRegistroBotoes: instance.pnlRegistroBotoes,
            btnDesfazer: instance.btnDesfazer,
            estHistorico: instance.estHistorico,
            mdRegistro: instance.mdRegistro,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmHistorico aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmHistorico chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmHistoricoComponents> {
        ui.form_components(ui.find_path("frmHistorico")?)
    }

    /// Cria o frmHistorico (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmHistorico")
    }

    /// Cria mais um frmHistorico dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmHistorico`, `frmHistorico2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmHistoricoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmHistorico")?;
        let name = ui.free_name_in(parent, "frmHistorico");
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

    /// Os componentes de uma instância do frmHistorico (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmHistoricoComponents> {
        ui.form_components(root)
    }

    /// O frmHistorico aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmHistorico, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmHistorico> {
        ui.form_instance(ui.find_path("frmHistorico")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmHistorico> {
        let form = ui.find_path("frmHistorico")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnDesfazer" => Some(self.btnDesfazer),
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
            "estHistorico" => Some(self.estHistorico),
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
            "lblListaHistoricoRotulo" => Some(self.lblListaHistoricoRotulo),
            "lblRegistroTitulo" => Some(self.lblRegistroTitulo),
            "lblRegistroQuando" => Some(self.lblRegistroQuando),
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
            "lstHistorico" => Some(self.lstHistorico),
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
            "mdRegistro" => Some(self.mdRegistro),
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
            "pnlListaHistorico" => Some(self.pnlListaHistorico),
            "pnlRegistro" => Some(self.pnlRegistro),
            "pnlRegistroBotoes" => Some(self.pnlRegistroBotoes),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
