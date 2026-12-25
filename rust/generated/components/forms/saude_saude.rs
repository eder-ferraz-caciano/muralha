
/// O form frmSaude: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmSaude {
    pub form: Form,
    pub bnrSituacao: Banner,
    pub grdKpis: GridLayout,
    pub kpiInternet: KpiCard,
    pub kpiCasa: KpiCard,
    pub kpiAlertas: KpiCard,
    pub kpiDiferencas: KpiCard,
    pub grdLados: GridLayout,
    pub pnlInternet: Panel,
    pub lblInternetRotulo: Label,
    pub mdInternet: Markdown,
    pub pnlCasa: Panel,
    pub lblCasaRotulo: Label,
    pub mdCasa: Markdown,
    pub pnlAchados: Panel,
    pub lblAchadosRotulo: Label,
    pub mdAchados: Markdown,
    pub data: super::saude_saude::Data,
}

/// Os componentes do frmSaude sem o estado, para o código fora dos handlers
/// (`FrmSaude::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmSaudeComponents {
    pub form: Form,
    pub bnrSituacao: Banner,
    pub grdKpis: GridLayout,
    pub kpiInternet: KpiCard,
    pub kpiCasa: KpiCard,
    pub kpiAlertas: KpiCard,
    pub kpiDiferencas: KpiCard,
    pub grdLados: GridLayout,
    pub pnlInternet: Panel,
    pub lblInternetRotulo: Label,
    pub mdInternet: Markdown,
    pub pnlCasa: Panel,
    pub lblCasaRotulo: Label,
    pub mdCasa: Markdown,
    pub pnlAchados: Panel,
    pub lblAchadosRotulo: Label,
    pub mdAchados: Markdown,
}

impl std::ops::Deref for FrmSaude {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmSaude {
    /// Monta a instância de um frmSaude recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            bnrSituacao: Banner { id: handles::resolve(ui, root, "bnrSituacao", "Banner", &mut problems) },
            grdKpis: GridLayout { id: handles::resolve(ui, root, "grdKpis", "GridLayout", &mut problems) },
            kpiInternet: KpiCard { id: handles::resolve(ui, root, "kpiInternet", "KpiCard", &mut problems) },
            kpiCasa: KpiCard { id: handles::resolve(ui, root, "kpiCasa", "KpiCard", &mut problems) },
            kpiAlertas: KpiCard { id: handles::resolve(ui, root, "kpiAlertas", "KpiCard", &mut problems) },
            kpiDiferencas: KpiCard { id: handles::resolve(ui, root, "kpiDiferencas", "KpiCard", &mut problems) },
            grdLados: GridLayout { id: handles::resolve(ui, root, "grdLados", "GridLayout", &mut problems) },
            pnlInternet: Panel { id: handles::resolve(ui, root, "pnlInternet", "Panel", &mut problems) },
            lblInternetRotulo: Label { id: handles::resolve(ui, root, "lblInternetRotulo", "Label", &mut problems) },
            mdInternet: Markdown { id: handles::resolve(ui, root, "mdInternet", "Markdown", &mut problems) },
            pnlCasa: Panel { id: handles::resolve(ui, root, "pnlCasa", "Panel", &mut problems) },
            lblCasaRotulo: Label { id: handles::resolve(ui, root, "lblCasaRotulo", "Label", &mut problems) },
            mdCasa: Markdown { id: handles::resolve(ui, root, "mdCasa", "Markdown", &mut problems) },
            pnlAchados: Panel { id: handles::resolve(ui, root, "pnlAchados", "Panel", &mut problems) },
            lblAchadosRotulo: Label { id: handles::resolve(ui, root, "lblAchadosRotulo", "Label", &mut problems) },
            mdAchados: Markdown { id: handles::resolve(ui, root, "mdAchados", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmSaude não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmSaudeComponents {
            form: instance.form,
            bnrSituacao: instance.bnrSituacao,
            grdKpis: instance.grdKpis,
            kpiInternet: instance.kpiInternet,
            kpiCasa: instance.kpiCasa,
            kpiAlertas: instance.kpiAlertas,
            kpiDiferencas: instance.kpiDiferencas,
            grdLados: instance.grdLados,
            pnlInternet: instance.pnlInternet,
            lblInternetRotulo: instance.lblInternetRotulo,
            mdInternet: instance.mdInternet,
            pnlCasa: instance.pnlCasa,
            lblCasaRotulo: instance.lblCasaRotulo,
            mdCasa: instance.mdCasa,
            pnlAchados: instance.pnlAchados,
            lblAchadosRotulo: instance.lblAchadosRotulo,
            mdAchados: instance.mdAchados,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmSaude aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmSaude chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmSaudeComponents> {
        ui.form_components(ui.find_path("frmSaude")?)
    }

    /// Cria o frmSaude (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmSaude")
    }

    /// Cria mais um frmSaude dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmSaude`, `frmSaude2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmSaudeComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmSaude")?;
        let name = ui.free_name_in(parent, "frmSaude");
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

    /// Os componentes de uma instância do frmSaude (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmSaudeComponents> {
        ui.form_components(root)
    }

    /// O frmSaude aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmSaude, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmSaude> {
        ui.form_instance(ui.find_path("frmSaude")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmSaude> {
        let form = ui.find_path("frmSaude")?;
        ui.form_instance_mut(form)
    }

    /// O Banner deste form com o nome (`None` se não há um Banner com ele).
    pub fn find_banner(&self, name: &str) -> Option<Banner> {
        match name {
            "bnrSituacao" => Some(self.bnrSituacao),
            _ => None,
        }
    }

    /// O Banner que disparou o evento (`None` se o `sender` não é um Banner deste form).
    pub fn sender_as_banner(&self, ui: &Ui, sender: ComponentId) -> Option<Banner> {
        self.find_banner(ui.name(sender)?)
    }

    /// O GridLayout deste form com o nome (`None` se não há um GridLayout com ele).
    pub fn find_grid_layout(&self, name: &str) -> Option<GridLayout> {
        match name {
            "grdKpis" => Some(self.grdKpis),
            "grdLados" => Some(self.grdLados),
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
            "kpiInternet" => Some(self.kpiInternet),
            "kpiCasa" => Some(self.kpiCasa),
            "kpiAlertas" => Some(self.kpiAlertas),
            "kpiDiferencas" => Some(self.kpiDiferencas),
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
            "lblInternetRotulo" => Some(self.lblInternetRotulo),
            "lblCasaRotulo" => Some(self.lblCasaRotulo),
            "lblAchadosRotulo" => Some(self.lblAchadosRotulo),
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
            "mdInternet" => Some(self.mdInternet),
            "mdCasa" => Some(self.mdCasa),
            "mdAchados" => Some(self.mdAchados),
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
            "pnlInternet" => Some(self.pnlInternet),
            "pnlCasa" => Some(self.pnlCasa),
            "pnlAchados" => Some(self.pnlAchados),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
