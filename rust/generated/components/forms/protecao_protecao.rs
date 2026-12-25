
/// O form frmProtecao: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmProtecao {
    pub form: Form,
    pub bnrProtecao: Banner,
    pub grdProtecao: GridLayout,
    pub kpiNota: KpiCard,
    pub kpiGraves: KpiCard,
    pub kpiMedios: KpiCard,
    pub kpiEscutando: KpiCard,
    pub pnlProtDireita: Panel,
    pub pnlSistema: Panel,
    pub lblSistemaRotulo: Label,
    pub mdSistema: Markdown,
    pub pnlAtualizacoes: Panel,
    pub lblAtualizacoesRotulo: Label,
    pub pnlAtuBotoes: Panel,
    pub btnAbrirSoftware: Button,
    pub btnVerAtualizacoes: Button,
    pub lblAtualizacoes: Label,
    pub pnlItens: Panel,
    pub lblItensRotulo: Label,
    pub pnlItemBotoes: Panel,
    pub btnFazerItem: Button,
    pub lblItemDica: Label,
    pub pnlEscutando: Panel,
    pub lblEscutandoRotulo: Label,
    pub mdEscutando: Markdown,
    pub lstItens: ListBox,
    pub mdItem: Markdown,
    pub data: super::protecao_protecao::Data,
}

/// Os componentes do frmProtecao sem o estado, para o código fora dos handlers
/// (`FrmProtecao::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmProtecaoComponents {
    pub form: Form,
    pub bnrProtecao: Banner,
    pub grdProtecao: GridLayout,
    pub kpiNota: KpiCard,
    pub kpiGraves: KpiCard,
    pub kpiMedios: KpiCard,
    pub kpiEscutando: KpiCard,
    pub pnlProtDireita: Panel,
    pub pnlSistema: Panel,
    pub lblSistemaRotulo: Label,
    pub mdSistema: Markdown,
    pub pnlAtualizacoes: Panel,
    pub lblAtualizacoesRotulo: Label,
    pub pnlAtuBotoes: Panel,
    pub btnAbrirSoftware: Button,
    pub btnVerAtualizacoes: Button,
    pub lblAtualizacoes: Label,
    pub pnlItens: Panel,
    pub lblItensRotulo: Label,
    pub pnlItemBotoes: Panel,
    pub btnFazerItem: Button,
    pub lblItemDica: Label,
    pub pnlEscutando: Panel,
    pub lblEscutandoRotulo: Label,
    pub mdEscutando: Markdown,
    pub lstItens: ListBox,
    pub mdItem: Markdown,
}

impl std::ops::Deref for FrmProtecao {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmProtecao {
    /// Monta a instância de um frmProtecao recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            bnrProtecao: Banner { id: handles::resolve(ui, root, "bnrProtecao", "Banner", &mut problems) },
            grdProtecao: GridLayout { id: handles::resolve(ui, root, "grdProtecao", "GridLayout", &mut problems) },
            kpiNota: KpiCard { id: handles::resolve(ui, root, "kpiNota", "KpiCard", &mut problems) },
            kpiGraves: KpiCard { id: handles::resolve(ui, root, "kpiGraves", "KpiCard", &mut problems) },
            kpiMedios: KpiCard { id: handles::resolve(ui, root, "kpiMedios", "KpiCard", &mut problems) },
            kpiEscutando: KpiCard { id: handles::resolve(ui, root, "kpiEscutando", "KpiCard", &mut problems) },
            pnlProtDireita: Panel { id: handles::resolve(ui, root, "pnlProtDireita", "Panel", &mut problems) },
            pnlSistema: Panel { id: handles::resolve(ui, root, "pnlSistema", "Panel", &mut problems) },
            lblSistemaRotulo: Label { id: handles::resolve(ui, root, "lblSistemaRotulo", "Label", &mut problems) },
            mdSistema: Markdown { id: handles::resolve(ui, root, "mdSistema", "Markdown", &mut problems) },
            pnlAtualizacoes: Panel { id: handles::resolve(ui, root, "pnlAtualizacoes", "Panel", &mut problems) },
            lblAtualizacoesRotulo: Label { id: handles::resolve(ui, root, "lblAtualizacoesRotulo", "Label", &mut problems) },
            pnlAtuBotoes: Panel { id: handles::resolve(ui, root, "pnlAtuBotoes", "Panel", &mut problems) },
            btnAbrirSoftware: Button { id: handles::resolve(ui, root, "btnAbrirSoftware", "Button", &mut problems) },
            btnVerAtualizacoes: Button { id: handles::resolve(ui, root, "btnVerAtualizacoes", "Button", &mut problems) },
            lblAtualizacoes: Label { id: handles::resolve(ui, root, "lblAtualizacoes", "Label", &mut problems) },
            pnlItens: Panel { id: handles::resolve(ui, root, "pnlItens", "Panel", &mut problems) },
            lblItensRotulo: Label { id: handles::resolve(ui, root, "lblItensRotulo", "Label", &mut problems) },
            pnlItemBotoes: Panel { id: handles::resolve(ui, root, "pnlItemBotoes", "Panel", &mut problems) },
            btnFazerItem: Button { id: handles::resolve(ui, root, "btnFazerItem", "Button", &mut problems) },
            lblItemDica: Label { id: handles::resolve(ui, root, "lblItemDica", "Label", &mut problems) },
            pnlEscutando: Panel { id: handles::resolve(ui, root, "pnlEscutando", "Panel", &mut problems) },
            lblEscutandoRotulo: Label { id: handles::resolve(ui, root, "lblEscutandoRotulo", "Label", &mut problems) },
            mdEscutando: Markdown { id: handles::resolve(ui, root, "mdEscutando", "Markdown", &mut problems) },
            lstItens: ListBox { id: handles::resolve(ui, root, "lstItens", "ListBox", &mut problems) },
            mdItem: Markdown { id: handles::resolve(ui, root, "mdItem", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmProtecao não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmProtecaoComponents {
            form: instance.form,
            bnrProtecao: instance.bnrProtecao,
            grdProtecao: instance.grdProtecao,
            kpiNota: instance.kpiNota,
            kpiGraves: instance.kpiGraves,
            kpiMedios: instance.kpiMedios,
            kpiEscutando: instance.kpiEscutando,
            pnlProtDireita: instance.pnlProtDireita,
            pnlSistema: instance.pnlSistema,
            lblSistemaRotulo: instance.lblSistemaRotulo,
            mdSistema: instance.mdSistema,
            pnlAtualizacoes: instance.pnlAtualizacoes,
            lblAtualizacoesRotulo: instance.lblAtualizacoesRotulo,
            pnlAtuBotoes: instance.pnlAtuBotoes,
            btnAbrirSoftware: instance.btnAbrirSoftware,
            btnVerAtualizacoes: instance.btnVerAtualizacoes,
            lblAtualizacoes: instance.lblAtualizacoes,
            pnlItens: instance.pnlItens,
            lblItensRotulo: instance.lblItensRotulo,
            pnlItemBotoes: instance.pnlItemBotoes,
            btnFazerItem: instance.btnFazerItem,
            lblItemDica: instance.lblItemDica,
            pnlEscutando: instance.pnlEscutando,
            lblEscutandoRotulo: instance.lblEscutandoRotulo,
            mdEscutando: instance.mdEscutando,
            lstItens: instance.lstItens,
            mdItem: instance.mdItem,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmProtecao aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmProtecao chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmProtecaoComponents> {
        ui.form_components(ui.find_path("frmProtecao")?)
    }

    /// Cria o frmProtecao (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmProtecao")
    }

    /// Cria mais um frmProtecao dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmProtecao`, `frmProtecao2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmProtecaoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmProtecao")?;
        let name = ui.free_name_in(parent, "frmProtecao");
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

    /// Os componentes de uma instância do frmProtecao (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmProtecaoComponents> {
        ui.form_components(root)
    }

    /// O frmProtecao aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmProtecao, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmProtecao> {
        ui.form_instance(ui.find_path("frmProtecao")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmProtecao> {
        let form = ui.find_path("frmProtecao")?;
        ui.form_instance_mut(form)
    }

    /// O Banner deste form com o nome (`None` se não há um Banner com ele).
    pub fn find_banner(&self, name: &str) -> Option<Banner> {
        match name {
            "bnrProtecao" => Some(self.bnrProtecao),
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
            "btnAbrirSoftware" => Some(self.btnAbrirSoftware),
            "btnVerAtualizacoes" => Some(self.btnVerAtualizacoes),
            "btnFazerItem" => Some(self.btnFazerItem),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O GridLayout deste form com o nome (`None` se não há um GridLayout com ele).
    pub fn find_grid_layout(&self, name: &str) -> Option<GridLayout> {
        match name {
            "grdProtecao" => Some(self.grdProtecao),
            _ => None,
        }
    }

    /// O GridLayout que disparou o evento (`None` se o `sender` não é um GridLayout deste form).
    pub fn sender_as_grid_layout(&self, ui: &Ui, sender: ComponentId) -> Option<GridLayout> {
        self.find_grid_layout(ui.name(sender)?)
    }

    /// O KpiCard deste form com o nome (`None` se não há um KpiCard com ele).
    pub fn find_kpi_card(&self, name: &str) -> Option<KpiCard> {
        match name {
            "kpiNota" => Some(self.kpiNota),
            "kpiGraves" => Some(self.kpiGraves),
            "kpiMedios" => Some(self.kpiMedios),
            "kpiEscutando" => Some(self.kpiEscutando),
            _ => None,
        }
    }

    /// O KpiCard que disparou o evento (`None` se o `sender` não é um KpiCard deste form).
    pub fn sender_as_kpi_card(&self, ui: &Ui, sender: ComponentId) -> Option<KpiCard> {
        self.find_kpi_card(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblSistemaRotulo" => Some(self.lblSistemaRotulo),
            "lblAtualizacoesRotulo" => Some(self.lblAtualizacoesRotulo),
            "lblAtualizacoes" => Some(self.lblAtualizacoes),
            "lblItensRotulo" => Some(self.lblItensRotulo),
            "lblItemDica" => Some(self.lblItemDica),
            "lblEscutandoRotulo" => Some(self.lblEscutandoRotulo),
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
            "lstItens" => Some(self.lstItens),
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
            "mdSistema" => Some(self.mdSistema),
            "mdEscutando" => Some(self.mdEscutando),
            "mdItem" => Some(self.mdItem),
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
            "pnlProtDireita" => Some(self.pnlProtDireita),
            "pnlSistema" => Some(self.pnlSistema),
            "pnlAtualizacoes" => Some(self.pnlAtualizacoes),
            "pnlAtuBotoes" => Some(self.pnlAtuBotoes),
            "pnlItens" => Some(self.pnlItens),
            "pnlItemBotoes" => Some(self.pnlItemBotoes),
            "pnlEscutando" => Some(self.pnlEscutando),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
