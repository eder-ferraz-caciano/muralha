//! O firewall em uso pelo app inteiro: o real (D-Bus) ou a simulação, escolhido na abertura.
//! Fica atrás de um Mutex para o trabalho em segundo plano usar sem a tela.

use std::sync::Mutex;

use crate::modulos::firewall::dbus::FirewallDbus;
use crate::modulos::firewall::falso::FirewallFalso;
use crate::modulos::firewall::modelo::Estado;
use crate::modulos::firewall::porta::{Firewall, aplicar_lote};
use crate::modulos::historico::historico::{self, Registro};
use crate::modulos::mudancas::mudanca::Mudanca;

// #region Estado global
/// Variável que liga a simulação (adaptador falso).
pub const SIMULACAO: &str = "MURALHA_SIMULACAO";

/// O firewall escolhido (None até a primeira leitura).
static FIREWALL: Mutex<Option<Box<dyn Firewall>>> = Mutex::new(None);

/// O último estado lido, para as telas montarem sem esperar o D-Bus.
static ULTIMO: Mutex<Option<Estado>> = Mutex::new(None);

// A simulação está pedida pela variável de ambiente?
pub fn simulacao_pedida() -> bool {
    std::env::var(SIMULACAO).is_ok_and(|v| v == "1")
}

/// A simulação está em uso (variável ou adaptador falso posto pelos testes).
static SIMULANDO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Processo só de leitura (o servidor MCP): aplicar qualquer mudança é recusado.
static SO_LEITURA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// Trava este processo em só leitura (não tem volta)
pub fn somente_leitura() {
    SO_LEITURA.store(true, std::sync::atomic::Ordering::SeqCst);
}

// Este processo é só de leitura?
pub fn e_somente_leitura() -> bool {
    SO_LEITURA.load(std::sync::atomic::Ordering::SeqCst)
}

// A simulação está em uso?
pub fn simulacao_ativa() -> bool {
    simulacao_pedida() || SIMULANDO.load(std::sync::atomic::Ordering::SeqCst)
}

// Troca o firewall em uso (testes e fotos passam o falso)
pub fn usar(firewall: Box<dyn Firewall>) {
    SIMULANDO.store(
        firewall.origem() == "simulação",
        std::sync::atomic::Ordering::SeqCst,
    );
    *FIREWALL.lock().unwrap_or_else(|e| e.into_inner()) = Some(firewall);
    *ULTIMO.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

// Usa a simulação com o estado do PC de exemplo
pub fn usar_simulacao() {
    usar(Box::new(FirewallFalso::da_simulacao()));
}

// Roda algo com o firewall, conectando na primeira vez (simulação ou D-Bus)
fn com_firewall<R>(f: impl FnOnce(&mut dyn Firewall) -> Result<R, String>) -> Result<R, String> {
    let mut guarda = FIREWALL.lock().unwrap_or_else(|e| e.into_inner());
    if guarda.is_none() {
        let novo: Box<dyn Firewall> = if simulacao_pedida() {
            Box::new(FirewallFalso::da_simulacao())
        } else {
            Box::new(FirewallDbus::conectar()?)
        };
        *guarda = Some(novo);
    }
    match guarda.as_mut() {
        Some(fw) => f(fw.as_mut()),
        None => Err("firewall indisponível".into()),
    }
}
// #endregion

// O erro do firewalld ainda em código (ALREADY_ENABLED...) vira português
fn traduzir_se_cru(erro: &str) -> String {
    if erro.contains(" [") || erro.starts_with("Build de desenvolvimento") {
        erro.to_string()
    } else {
        crate::modulos::firewall::dbus::traduzir_texto(erro)
    }
}

// #region Operações
// Lê o estado agora (bloqueia: chame em segundo plano) e guarda como último
pub fn ler() -> Result<Estado, String> {
    let estado = com_firewall(|fw| fw.ler())?;
    *ULTIMO.lock().unwrap_or_else(|e| e.into_inner()) = Some(estado.clone());
    Ok(estado)
}

// Só o USB (para o aviso de dispositivo novo); atualiza o último estado
pub fn ler_usb() -> Option<crate::modulos::usb::modelo::EstadoUsb> {
    let usb = com_firewall(|fw| Ok(fw.ler_usb())).ok()?;
    if let Some(e) = ULTIMO.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        e.usb = usb.clone();
    }
    Some(usb)
}

// O último estado lido (sem ir ao D-Bus)
pub fn ultimo() -> Option<Estado> {
    ULTIMO.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

// "simulação" ou "firewalld"
pub fn origem() -> String {
    com_firewall(|fw| Ok(fw.origem().to_string())).unwrap_or_else(|_| "desconectado".into())
}

// Aplica o lote, anota no histórico e relê o estado
pub fn aplicar(
    titulo: &str,
    lote: &[Mudanca],
    desfaz: Option<u64>,
) -> Result<(Registro, Estado), String> {
    if e_somente_leitura() {
        return Err("Este processo é só de leitura (servidor MCP): nada é aplicado por aqui.".into());
    }
    let origem = com_firewall(|fw| {
        // Confere no estado de AGORA: o que a tela mostrava pode ter mudado com a caixa aberta
        let agora = fw.ler()?;
        crate::modulos::mudancas::precondicao::lote_aplicavel(&agora, lote)
            .map_err(|e| format!("O estado mudou enquanto a confirmação estava aberta: {e}"))?;
        aplicar_lote(fw, lote).map_err(|e| traduzir_se_cru(&e))?;
        Ok(fw.origem().to_string())
    })?;
    let registro = historico::registrar(titulo, lote, desfaz, &origem)
        .map_err(|e| format!("A mudança foi aplicada, mas não entrou no histórico: {e}"))?;
    let estado = ler()?;
    Ok((registro, estado))
}
// #endregion
