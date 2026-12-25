
/// O form frmVigia: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmVigia {
    pub form: Form,
    pub tmrVigia: Timer,
    pub bnrVigia: Banner,
    pub grdVigia: GridLayout,
    pub kpiRepos: KpiCard,
    pub kpiGravesVigia: KpiCard,
    pub kpiMudancas: KpiCard,
    pub kpiIntegridade: KpiCard,
    pub segVigia: SegmentedControl,
    pub pnlProjetos: Panel,
    pub pnlProjDireita: Panel,
    pub lblAvisosRotulo: Label,
    pub lstAvisos: ListBox,
    pub mdAviso: Markdown,
    pub pnlProjEsquerda: Panel,
    pub lblReposRotulo: Label,
    pub pnlProjBotoes: Panel,
    pub btnExaminar: Button,
    pub btnExaminarTudo: Button,
    pub lblExame: Label,
    pub pnlInspecionar: Panel,
    pub btnInspecionar: Button,
    pub edtInspecionar: Edit,
    pub pnlConfigVigia: Panel,
    pub swtInternet: Switch,
    pub pnlPastas: Panel,
    pub btnPastas: Button,
    pub edtPastas: Edit,
    pub lstRepos: ListBox,
    pub pnlAuto: Panel,
    pub pnlAutoDireita: Panel,
    pub pnlAutoBotoes: Panel,
    pub btnDesativar: Button,
    pub btnInvestigar: Button,
    pub btnAprovar: Button,
    pub chkVigiaEntendi: CheckBox,
    pub mdMudanca: Markdown,
    pub pnlAutoEsquerda: Panel,
    pub lblMudancasRotulo: Label,
    pub pnlDesativados: Panel,
    pub lblDesativadosRotulo: Label,
    pub pnlDesatBotoes: Panel,
    pub btnReativar: Button,
    pub btnFotografar: Button,
    pub lstDesativados: ListBox,
    pub lstMudancas: ListBox,
    pub pnlIntegridade: Panel,
    pub pnlIntBotoes: Panel,
    pub btnIntegridade: Button,
    pub lblIntegridade: Label,
    pub mdIntegridade: Markdown,
    pub pnlClam: Panel,
    pub pnlClamTopo: Panel,
    pub btnClam: Button,
    pub edtClamPasta: Edit,
    pub lblClam: Label,
    pub mdClam: Markdown,
    pub data: super::vigia_vigia::Data,
}

/// Os componentes do frmVigia sem o estado, para o código fora dos handlers
/// (`FrmVigia::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmVigiaComponents {
    pub form: Form,
    pub tmrVigia: Timer,
    pub bnrVigia: Banner,
    pub grdVigia: GridLayout,
    pub kpiRepos: KpiCard,
    pub kpiGravesVigia: KpiCard,
    pub kpiMudancas: KpiCard,
    pub kpiIntegridade: KpiCard,
    pub segVigia: SegmentedControl,
    pub pnlProjetos: Panel,
    pub pnlProjDireita: Panel,
    pub lblAvisosRotulo: Label,
    pub lstAvisos: ListBox,
    pub mdAviso: Markdown,
    pub pnlProjEsquerda: Panel,
    pub lblReposRotulo: Label,
    pub pnlProjBotoes: Panel,
    pub btnExaminar: Button,
    pub btnExaminarTudo: Button,
    pub lblExame: Label,
    pub pnlInspecionar: Panel,
    pub btnInspecionar: Button,
    pub edtInspecionar: Edit,
    pub pnlConfigVigia: Panel,
    pub swtInternet: Switch,
    pub pnlPastas: Panel,
    pub btnPastas: Button,
    pub edtPastas: Edit,
    pub lstRepos: ListBox,
    pub pnlAuto: Panel,
    pub pnlAutoDireita: Panel,
    pub pnlAutoBotoes: Panel,
    pub btnDesativar: Button,
    pub btnInvestigar: Button,
    pub btnAprovar: Button,
    pub chkVigiaEntendi: CheckBox,
    pub mdMudanca: Markdown,
    pub pnlAutoEsquerda: Panel,
    pub lblMudancasRotulo: Label,
    pub pnlDesativados: Panel,
    pub lblDesativadosRotulo: Label,
    pub pnlDesatBotoes: Panel,
    pub btnReativar: Button,
    pub btnFotografar: Button,
    pub lstDesativados: ListBox,
    pub lstMudancas: ListBox,
    pub pnlIntegridade: Panel,
    pub pnlIntBotoes: Panel,
    pub btnIntegridade: Button,
    pub lblIntegridade: Label,
    pub mdIntegridade: Markdown,
    pub pnlClam: Panel,
    pub pnlClamTopo: Panel,
    pub btnClam: Button,
    pub edtClamPasta: Edit,
    pub lblClam: Label,
    pub mdClam: Markdown,
}

impl std::ops::Deref for FrmVigia {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmVigia {
    /// Monta a instância de um frmVigia recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tmrVigia: Timer { id: handles::resolve(ui, root, "tmrVigia", "Timer", &mut problems) },
            bnrVigia: Banner { id: handles::resolve(ui, root, "bnrVigia", "Banner", &mut problems) },
            grdVigia: GridLayout { id: handles::resolve(ui, root, "grdVigia", "GridLayout", &mut problems) },
            kpiRepos: KpiCard { id: handles::resolve(ui, root, "kpiRepos", "KpiCard", &mut problems) },
            kpiGravesVigia: KpiCard { id: handles::resolve(ui, root, "kpiGravesVigia", "KpiCard", &mut problems) },
            kpiMudancas: KpiCard { id: handles::resolve(ui, root, "kpiMudancas", "KpiCard", &mut problems) },
            kpiIntegridade: KpiCard { id: handles::resolve(ui, root, "kpiIntegridade", "KpiCard", &mut problems) },
            segVigia: SegmentedControl { id: handles::resolve(ui, root, "segVigia", "SegmentedControl", &mut problems) },
            pnlProjetos: Panel { id: handles::resolve(ui, root, "pnlProjetos", "Panel", &mut problems) },
            pnlProjDireita: Panel { id: handles::resolve(ui, root, "pnlProjDireita", "Panel", &mut problems) },
            lblAvisosRotulo: Label { id: handles::resolve(ui, root, "lblAvisosRotulo", "Label", &mut problems) },
            lstAvisos: ListBox { id: handles::resolve(ui, root, "lstAvisos", "ListBox", &mut problems) },
            mdAviso: Markdown { id: handles::resolve(ui, root, "mdAviso", "Markdown", &mut problems) },
            pnlProjEsquerda: Panel { id: handles::resolve(ui, root, "pnlProjEsquerda", "Panel", &mut problems) },
            lblReposRotulo: Label { id: handles::resolve(ui, root, "lblReposRotulo", "Label", &mut problems) },
            pnlProjBotoes: Panel { id: handles::resolve(ui, root, "pnlProjBotoes", "Panel", &mut problems) },
            btnExaminar: Button { id: handles::resolve(ui, root, "btnExaminar", "Button", &mut problems) },
            btnExaminarTudo: Button { id: handles::resolve(ui, root, "btnExaminarTudo", "Button", &mut problems) },
            lblExame: Label { id: handles::resolve(ui, root, "lblExame", "Label", &mut problems) },
            pnlInspecionar: Panel { id: handles::resolve(ui, root, "pnlInspecionar", "Panel", &mut problems) },
            btnInspecionar: Button { id: handles::resolve(ui, root, "btnInspecionar", "Button", &mut problems) },
            edtInspecionar: Edit { id: handles::resolve(ui, root, "edtInspecionar", "Edit", &mut problems) },
            pnlConfigVigia: Panel { id: handles::resolve(ui, root, "pnlConfigVigia", "Panel", &mut problems) },
            swtInternet: Switch { id: handles::resolve(ui, root, "swtInternet", "Switch", &mut problems) },
            pnlPastas: Panel { id: handles::resolve(ui, root, "pnlPastas", "Panel", &mut problems) },
            btnPastas: Button { id: handles::resolve(ui, root, "btnPastas", "Button", &mut problems) },
            edtPastas: Edit { id: handles::resolve(ui, root, "edtPastas", "Edit", &mut problems) },
            lstRepos: ListBox { id: handles::resolve(ui, root, "lstRepos", "ListBox", &mut problems) },
            pnlAuto: Panel { id: handles::resolve(ui, root, "pnlAuto", "Panel", &mut problems) },
            pnlAutoDireita: Panel { id: handles::resolve(ui, root, "pnlAutoDireita", "Panel", &mut problems) },
            pnlAutoBotoes: Panel { id: handles::resolve(ui, root, "pnlAutoBotoes", "Panel", &mut problems) },
            btnDesativar: Button { id: handles::resolve(ui, root, "btnDesativar", "Button", &mut problems) },
            btnInvestigar: Button { id: handles::resolve(ui, root, "btnInvestigar", "Button", &mut problems) },
            btnAprovar: Button { id: handles::resolve(ui, root, "btnAprovar", "Button", &mut problems) },
            chkVigiaEntendi: CheckBox { id: handles::resolve(ui, root, "chkVigiaEntendi", "CheckBox", &mut problems) },
            mdMudanca: Markdown { id: handles::resolve(ui, root, "mdMudanca", "Markdown", &mut problems) },
            pnlAutoEsquerda: Panel { id: handles::resolve(ui, root, "pnlAutoEsquerda", "Panel", &mut problems) },
            lblMudancasRotulo: Label { id: handles::resolve(ui, root, "lblMudancasRotulo", "Label", &mut problems) },
            pnlDesativados: Panel { id: handles::resolve(ui, root, "pnlDesativados", "Panel", &mut problems) },
            lblDesativadosRotulo: Label { id: handles::resolve(ui, root, "lblDesativadosRotulo", "Label", &mut problems) },
            pnlDesatBotoes: Panel { id: handles::resolve(ui, root, "pnlDesatBotoes", "Panel", &mut problems) },
            btnReativar: Button { id: handles::resolve(ui, root, "btnReativar", "Button", &mut problems) },
            btnFotografar: Button { id: handles::resolve(ui, root, "btnFotografar", "Button", &mut problems) },
            lstDesativados: ListBox { id: handles::resolve(ui, root, "lstDesativados", "ListBox", &mut problems) },
            lstMudancas: ListBox { id: handles::resolve(ui, root, "lstMudancas", "ListBox", &mut problems) },
            pnlIntegridade: Panel { id: handles::resolve(ui, root, "pnlIntegridade", "Panel", &mut problems) },
            pnlIntBotoes: Panel { id: handles::resolve(ui, root, "pnlIntBotoes", "Panel", &mut problems) },
            btnIntegridade: Button { id: handles::resolve(ui, root, "btnIntegridade", "Button", &mut problems) },
            lblIntegridade: Label { id: handles::resolve(ui, root, "lblIntegridade", "Label", &mut problems) },
            mdIntegridade: Markdown { id: handles::resolve(ui, root, "mdIntegridade", "Markdown", &mut problems) },
            pnlClam: Panel { id: handles::resolve(ui, root, "pnlClam", "Panel", &mut problems) },
            pnlClamTopo: Panel { id: handles::resolve(ui, root, "pnlClamTopo", "Panel", &mut problems) },
            btnClam: Button { id: handles::resolve(ui, root, "btnClam", "Button", &mut problems) },
            edtClamPasta: Edit { id: handles::resolve(ui, root, "edtClamPasta", "Edit", &mut problems) },
            lblClam: Label { id: handles::resolve(ui, root, "lblClam", "Label", &mut problems) },
            mdClam: Markdown { id: handles::resolve(ui, root, "mdClam", "Markdown", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmVigia não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmVigiaComponents {
            form: instance.form,
            tmrVigia: instance.tmrVigia,
            bnrVigia: instance.bnrVigia,
            grdVigia: instance.grdVigia,
            kpiRepos: instance.kpiRepos,
            kpiGravesVigia: instance.kpiGravesVigia,
            kpiMudancas: instance.kpiMudancas,
            kpiIntegridade: instance.kpiIntegridade,
            segVigia: instance.segVigia,
            pnlProjetos: instance.pnlProjetos,
            pnlProjDireita: instance.pnlProjDireita,
            lblAvisosRotulo: instance.lblAvisosRotulo,
            lstAvisos: instance.lstAvisos,
            mdAviso: instance.mdAviso,
            pnlProjEsquerda: instance.pnlProjEsquerda,
            lblReposRotulo: instance.lblReposRotulo,
            pnlProjBotoes: instance.pnlProjBotoes,
            btnExaminar: instance.btnExaminar,
            btnExaminarTudo: instance.btnExaminarTudo,
            lblExame: instance.lblExame,
            pnlInspecionar: instance.pnlInspecionar,
            btnInspecionar: instance.btnInspecionar,
            edtInspecionar: instance.edtInspecionar,
            pnlConfigVigia: instance.pnlConfigVigia,
            swtInternet: instance.swtInternet,
            pnlPastas: instance.pnlPastas,
            btnPastas: instance.btnPastas,
            edtPastas: instance.edtPastas,
            lstRepos: instance.lstRepos,
            pnlAuto: instance.pnlAuto,
            pnlAutoDireita: instance.pnlAutoDireita,
            pnlAutoBotoes: instance.pnlAutoBotoes,
            btnDesativar: instance.btnDesativar,
            btnInvestigar: instance.btnInvestigar,
            btnAprovar: instance.btnAprovar,
            chkVigiaEntendi: instance.chkVigiaEntendi,
            mdMudanca: instance.mdMudanca,
            pnlAutoEsquerda: instance.pnlAutoEsquerda,
            lblMudancasRotulo: instance.lblMudancasRotulo,
            pnlDesativados: instance.pnlDesativados,
            lblDesativadosRotulo: instance.lblDesativadosRotulo,
            pnlDesatBotoes: instance.pnlDesatBotoes,
            btnReativar: instance.btnReativar,
            btnFotografar: instance.btnFotografar,
            lstDesativados: instance.lstDesativados,
            lstMudancas: instance.lstMudancas,
            pnlIntegridade: instance.pnlIntegridade,
            pnlIntBotoes: instance.pnlIntBotoes,
            btnIntegridade: instance.btnIntegridade,
            lblIntegridade: instance.lblIntegridade,
            mdIntegridade: instance.mdIntegridade,
            pnlClam: instance.pnlClam,
            pnlClamTopo: instance.pnlClamTopo,
            btnClam: instance.btnClam,
            edtClamPasta: instance.edtClamPasta,
            lblClam: instance.lblClam,
            mdClam: instance.mdClam,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmVigia aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmVigia chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmVigiaComponents> {
        ui.form_components(ui.find_path("frmVigia")?)
    }

    /// Cria o frmVigia (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmVigia")
    }

    /// Cria mais um frmVigia dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmVigia`, `frmVigia2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmVigiaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmVigia")?;
        let name = ui.free_name_in(parent, "frmVigia");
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

    /// Os componentes de uma instância do frmVigia (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmVigiaComponents> {
        ui.form_components(root)
    }

    /// O frmVigia aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmVigia, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmVigia> {
        ui.form_instance(ui.find_path("frmVigia")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmVigia> {
        let form = ui.find_path("frmVigia")?;
        ui.form_instance_mut(form)
    }

    /// O Banner deste form com o nome (`None` se não há um Banner com ele).
    pub fn find_banner(&self, name: &str) -> Option<Banner> {
        match name {
            "bnrVigia" => Some(self.bnrVigia),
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
            "btnExaminar" => Some(self.btnExaminar),
            "btnExaminarTudo" => Some(self.btnExaminarTudo),
            "btnInspecionar" => Some(self.btnInspecionar),
            "btnPastas" => Some(self.btnPastas),
            "btnDesativar" => Some(self.btnDesativar),
            "btnInvestigar" => Some(self.btnInvestigar),
            "btnAprovar" => Some(self.btnAprovar),
            "btnReativar" => Some(self.btnReativar),
            "btnFotografar" => Some(self.btnFotografar),
            "btnIntegridade" => Some(self.btnIntegridade),
            "btnClam" => Some(self.btnClam),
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
            "chkVigiaEntendi" => Some(self.chkVigiaEntendi),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtInspecionar" => Some(self.edtInspecionar),
            "edtPastas" => Some(self.edtPastas),
            "edtClamPasta" => Some(self.edtClamPasta),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O GridLayout deste form com o nome (`None` se não há um GridLayout com ele).
    pub fn find_grid_layout(&self, name: &str) -> Option<GridLayout> {
        match name {
            "grdVigia" => Some(self.grdVigia),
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
            "kpiRepos" => Some(self.kpiRepos),
            "kpiGravesVigia" => Some(self.kpiGravesVigia),
            "kpiMudancas" => Some(self.kpiMudancas),
            "kpiIntegridade" => Some(self.kpiIntegridade),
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
            "lblAvisosRotulo" => Some(self.lblAvisosRotulo),
            "lblReposRotulo" => Some(self.lblReposRotulo),
            "lblExame" => Some(self.lblExame),
            "lblMudancasRotulo" => Some(self.lblMudancasRotulo),
            "lblDesativadosRotulo" => Some(self.lblDesativadosRotulo),
            "lblIntegridade" => Some(self.lblIntegridade),
            "lblClam" => Some(self.lblClam),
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
            "lstAvisos" => Some(self.lstAvisos),
            "lstRepos" => Some(self.lstRepos),
            "lstDesativados" => Some(self.lstDesativados),
            "lstMudancas" => Some(self.lstMudancas),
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
            "mdAviso" => Some(self.mdAviso),
            "mdMudanca" => Some(self.mdMudanca),
            "mdIntegridade" => Some(self.mdIntegridade),
            "mdClam" => Some(self.mdClam),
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
            "pnlProjetos" => Some(self.pnlProjetos),
            "pnlProjDireita" => Some(self.pnlProjDireita),
            "pnlProjEsquerda" => Some(self.pnlProjEsquerda),
            "pnlProjBotoes" => Some(self.pnlProjBotoes),
            "pnlInspecionar" => Some(self.pnlInspecionar),
            "pnlConfigVigia" => Some(self.pnlConfigVigia),
            "pnlPastas" => Some(self.pnlPastas),
            "pnlAuto" => Some(self.pnlAuto),
            "pnlAutoDireita" => Some(self.pnlAutoDireita),
            "pnlAutoBotoes" => Some(self.pnlAutoBotoes),
            "pnlAutoEsquerda" => Some(self.pnlAutoEsquerda),
            "pnlDesativados" => Some(self.pnlDesativados),
            "pnlDesatBotoes" => Some(self.pnlDesatBotoes),
            "pnlIntegridade" => Some(self.pnlIntegridade),
            "pnlIntBotoes" => Some(self.pnlIntBotoes),
            "pnlClam" => Some(self.pnlClam),
            "pnlClamTopo" => Some(self.pnlClamTopo),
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
            "segVigia" => Some(self.segVigia),
            _ => None,
        }
    }

    /// O SegmentedControl que disparou o evento (`None` se o `sender` não é um SegmentedControl deste form).
    pub fn sender_as_segmented_control(&self, ui: &Ui, sender: ComponentId) -> Option<SegmentedControl> {
        self.find_segmented_control(ui.name(sender)?)
    }

    /// O Switch deste form com o nome (`None` se não há um Switch com ele).
    pub fn find_switch(&self, name: &str) -> Option<Switch> {
        match name {
            "swtInternet" => Some(self.swtInternet),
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
            "tmrVigia" => Some(self.tmrVigia),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
