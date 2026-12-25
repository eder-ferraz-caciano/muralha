
/// O form frmAcoes: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAcoes {
    pub form: Form,
    pub pnlFormAcao: Panel,
    pub lblAcaoRotulo: Label,
    pub segAcao: SegmentedControl,
    pub grdCampos: GridLayout,
    pub cmbZona: ComboBox,
    pub cmbItem: ComboBox,
    pub cmbProtocolo: ComboBox,
    pub lblCamadaRotulo: Label,
    pub segCamada: SegmentedControl,
    pub pnlAcaoBotoes: Panel,
    pub btnRevisar: Button,
    pub lblErroAcao: Label,
    pub grdRapidas: GridLayout,
    pub pnlPanico: Panel,
    pub lblPanicoRotulo: Label,
    pub btnPanico: Button,
    pub lblPanico: Label,
    pub pnlRecarregar: Panel,
    pub lblRecarregarRotulo: Label,
    pub btnRecarregar: Button,
    pub lblRecarregar: Label,
    pub pnlLog: Panel,
    pub lblLogRotulo: Label,
    pub pnlLogLinha: Panel,
    pub btnLog: Button,
    pub cmbLog: ComboBox,
    pub lblLog: Label,
    pub pnlDica: Panel,
    pub lblDicaRotulo: Label,
    pub mdDica: Markdown,
    pub data: super::acoes_acoes::Data,
}

/// Os componentes do frmAcoes sem o estado, para o código fora dos handlers
/// (`FrmAcoes::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAcoesComponents {
    pub form: Form,
    pub pnlFormAcao: Panel,
    pub lblAcaoRotulo: Label,
    pub segAcao: SegmentedControl,
    pub grdCampos: GridLayout,
    pub cmbZona: ComboBox,
    pub cmbItem: ComboBox,
    pub cmbProtocolo: ComboBox,
    pub lblCamadaRotulo: Label,
    pub segCamada: SegmentedControl,
    pub pnlAcaoBotoes: Panel,
    pub btnRevisar: Button,
    pub lblErroAcao: Label,
    pub grdRapidas: GridLayout,
    pub pnlPanico: Panel,
    pub lblPanicoRotulo: Label,
    pub btnPanico: Button,
    pub lblPanico: Label,
    pub pnlRecarregar: Panel,
    pub lblRecarregarRotulo: Label,
    pub btnRecarregar: Button,
    pub lblRecarregar: Label,
    pub pnlLog: Panel,
    pub lblLogRotulo: Label,
    pub pnlLogLinha: Panel,
    pub btnLog: Button,
    pub cmbLog: ComboBox,
    pub lblLog: Label,
    pub pnlDica: Panel,
    pub lblDicaRotulo: Label,
    pub mdDica: Markdown,
}

impl std::ops::Deref for FrmAcoes {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAcoes {
    /// Monta a instância de um frmAcoes recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlFormAcao: Panel { id: handles::resolve(ui, root, "pnlFormAcao", "Panel", &mut problems) },
            lblAcaoRotulo: Label { id: handles::resolve(ui, root, "lblAcaoRotulo", "Label", &mut problems) },
            segAcao: SegmentedControl { id: handles::resolve(ui, root, "segAcao", "SegmentedControl", &mut problems) },
            grdCampos: GridLayout { id: handles::resolve(ui, root, "grdCampos", "GridLayout", &mut problems) },
            cmbZona: ComboBox { id: handles::resolve(ui, root, "cmbZona", "ComboBox", &mut problems) },
            cmbItem: ComboBox { id: handles::resolve(ui, root, "cmbItem", "ComboBox", &mut problems) },
            cmbProtocolo: ComboBox { id: handles::resolve(ui, root, "cmbProtocolo", "ComboBox", &mut problems) },
            lblCamadaRotulo: Label { id: handles::resolve(ui, root, "lblCamadaRotulo", "Label", &mut problems) },
            segCamada: SegmentedControl { id: handles::resolve(ui, root, "segCamada", "SegmentedControl", &mut problems) },
            pnlAcaoBotoes: Panel { id: handles::resolve(ui, root, "pnlAcaoBotoes", "Panel", &mut problems) },
            btnRevisar: Button { id: handles::resolve(ui, root, "btnRevisar", "Button", &mut problems) },
            lblErroAcao: Label { id: handles::resolve(ui, root, "lblErroAcao", "Label", &mut problems) },
            grdRapidas: GridLayout { id: handles::resolve(ui, root, "grdRapidas", "GridLayout", &mut problems) },
            pnlPanico: Panel { id: handles::resolve(ui, root, "pnlPanico", "Panel", &mut problems) },
            lblPanicoRotulo: Label { id: handles::resolve(ui, root, "lblPanicoRotulo", "Label", &mut problems) },
            btnPanico: Button { id: handles::resolve(ui, root, "btnPanico", "Button", &mut problems) },
            lblPanico: Label { id: handles::resolve(ui, root, "lblPanico", "Label", &mut problems) },
            pnlRecarregar: Panel { id: handles::resolve(ui, root, "pnlRecarregar", "Panel", &mut problems) },
            lblRecarregarRotulo: Label { id: handles::resolve(ui, root, "lblRecarregarRotulo", "Label", &mut problems) },
            btnRecarregar: Button { id: handles::resolve(ui, root, "btnRecarregar", "Button", &mut problems) },
            lblRecarregar: Label { id: handles::resolve(ui, root, "lblRecarregar", "Label", &mut problems) },
            pnlLog: Panel { id: handles::resolve(ui, root, "pnlLog", "Panel", &mut problems) },
            lblLogRotulo: Label { id: handles::resolve(ui, root, "lblLogRotulo", "Label", &mut problems) },
            pnlLogLinha: Panel { id: handles::resolve(ui, root, "pnlLogLinha", "Panel", &mut problems) },
            btnLog: Button { id: handles::resolve(ui, root, "btnLog", "Button", &mut problems) },
            cmbLog: ComboBox { id: handles::resolve(ui, root, "cmbLog", "ComboBox", &mut problems) },
            lblLog: Label { id: handles::resolve(ui, root, "lblLog", "Label", &mut problems) },
            pnlDica: Panel { id: handles::resolve(ui, root, "pnlDica", "Panel", &mut problems) },
            lblDicaRotulo: Label { id: handles::resolve(ui, root, "lblDicaRotulo", "Label", &mut problems) },
            mdDica: Markdown { id: handles::resolve(ui, root, "mdDica", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAcoes não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAcoesComponents {
            form: instance.form,
            pnlFormAcao: instance.pnlFormAcao,
            lblAcaoRotulo: instance.lblAcaoRotulo,
            segAcao: instance.segAcao,
            grdCampos: instance.grdCampos,
            cmbZona: instance.cmbZona,
            cmbItem: instance.cmbItem,
            cmbProtocolo: instance.cmbProtocolo,
            lblCamadaRotulo: instance.lblCamadaRotulo,
            segCamada: instance.segCamada,
            pnlAcaoBotoes: instance.pnlAcaoBotoes,
            btnRevisar: instance.btnRevisar,
            lblErroAcao: instance.lblErroAcao,
            grdRapidas: instance.grdRapidas,
            pnlPanico: instance.pnlPanico,
            lblPanicoRotulo: instance.lblPanicoRotulo,
            btnPanico: instance.btnPanico,
            lblPanico: instance.lblPanico,
            pnlRecarregar: instance.pnlRecarregar,
            lblRecarregarRotulo: instance.lblRecarregarRotulo,
            btnRecarregar: instance.btnRecarregar,
            lblRecarregar: instance.lblRecarregar,
            pnlLog: instance.pnlLog,
            lblLogRotulo: instance.lblLogRotulo,
            pnlLogLinha: instance.pnlLogLinha,
            btnLog: instance.btnLog,
            cmbLog: instance.cmbLog,
            lblLog: instance.lblLog,
            pnlDica: instance.pnlDica,
            lblDicaRotulo: instance.lblDicaRotulo,
            mdDica: instance.mdDica,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAcoes aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAcoes chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAcoesComponents> {
        ui.form_components(ui.find_path("frmAcoes")?)
    }

    /// Cria o frmAcoes (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAcoes")
    }

    /// Cria mais um frmAcoes dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAcoes`, `frmAcoes2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAcoesComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAcoes")?;
        let name = ui.free_name_in(parent, "frmAcoes");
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

    /// Os componentes de uma instância do frmAcoes (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAcoesComponents> {
        ui.form_components(root)
    }

    /// O frmAcoes aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAcoes, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAcoes> {
        ui.form_instance(ui.find_path("frmAcoes")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAcoes> {
        let form = ui.find_path("frmAcoes")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnRevisar" => Some(self.btnRevisar),
            "btnPanico" => Some(self.btnPanico),
            "btnRecarregar" => Some(self.btnRecarregar),
            "btnLog" => Some(self.btnLog),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cmbZona" => Some(self.cmbZona),
            "cmbItem" => Some(self.cmbItem),
            "cmbProtocolo" => Some(self.cmbProtocolo),
            "cmbLog" => Some(self.cmbLog),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O GridLayout deste form com o nome (`None` se não há um GridLayout com ele).
    pub fn find_grid_layout(&self, name: &str) -> Option<GridLayout> {
        match name {
            "grdCampos" => Some(self.grdCampos),
            "grdRapidas" => Some(self.grdRapidas),
            _ => None,
        }
    }

    /// O GridLayout que disparou o evento (`None` se o `sender` não é um GridLayout deste form).
    pub fn sender_as_grid_layout(&self, ui: &Ui, sender: ComponentId) -> Option<GridLayout> {
        self.find_grid_layout(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblAcaoRotulo" => Some(self.lblAcaoRotulo),
            "lblCamadaRotulo" => Some(self.lblCamadaRotulo),
            "lblErroAcao" => Some(self.lblErroAcao),
            "lblPanicoRotulo" => Some(self.lblPanicoRotulo),
            "lblPanico" => Some(self.lblPanico),
            "lblRecarregarRotulo" => Some(self.lblRecarregarRotulo),
            "lblRecarregar" => Some(self.lblRecarregar),
            "lblLogRotulo" => Some(self.lblLogRotulo),
            "lblLog" => Some(self.lblLog),
            "lblDicaRotulo" => Some(self.lblDicaRotulo),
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
            "mdDica" => Some(self.mdDica),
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
            "pnlFormAcao" => Some(self.pnlFormAcao),
            "pnlAcaoBotoes" => Some(self.pnlAcaoBotoes),
            "pnlPanico" => Some(self.pnlPanico),
            "pnlRecarregar" => Some(self.pnlRecarregar),
            "pnlLog" => Some(self.pnlLog),
            "pnlLogLinha" => Some(self.pnlLogLinha),
            "pnlDica" => Some(self.pnlDica),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O SegmentedControl deste form com o nome (`None` se não há um SegmentedControl com ele).
    pub fn find_segmented_control(&self, name: &str) -> Option<SegmentedControl> {
        match name {
            "segAcao" => Some(self.segAcao),
            "segCamada" => Some(self.segCamada),
            _ => None,
        }
    }

    /// O SegmentedControl que disparou o evento (`None` se o `sender` não é um SegmentedControl deste form).
    pub fn sender_as_segmented_control(&self, ui: &Ui, sender: ComponentId) -> Option<SegmentedControl> {
        self.find_segmented_control(ui.name(sender)?)
    }
}
