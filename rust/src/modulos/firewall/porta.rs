//! A porta de acesso ao firewall: o app só conhece esta trait. Há o adaptador real (D-Bus)
//! e o falso (memória), usado nos testes, nas fotos e com `MURALHA_SIMULACAO=1`.

use crate::modulos::firewall::modelo::Estado;
use crate::modulos::mudancas::mudanca::Mudanca;

// #region Trait
/// Ler o estado e aplicar uma mudança.
pub trait Firewall: Send {
    // Lê tudo (zonas nas duas camadas, pânico, LogDenied, serviços conhecidos)
    fn ler(&self) -> Result<Estado, String>;

    // Aplica uma mudança (o polkit do sistema pede a senha, se precisar)
    fn aplicar(&mut self, mudanca: &Mudanca) -> Result<(), String>;

    // Só o USB, mais leve que ler tudo (o aviso de dispositivo novo usa a cada 3 s)
    fn ler_usb(&mut self) -> crate::modulos::usb::modelo::EstadoUsb {
        self.ler().map(|e| e.usb).unwrap_or_default()
    }

    // Nome curto do adaptador para o selo da tela
    fn origem(&self) -> &'static str;
}
// #endregion

// #region Lote
// Aplica um lote na ordem; se uma falha, desfaz as que já foram e devolve o erro
pub fn aplicar_lote(firewall: &mut dyn Firewall, lote: &[Mudanca]) -> Result<(), String> {
    if crate::compartilhado::conexao::e_somente_leitura() {
        return Err("Este processo é só de leitura (servidor MCP): nada é aplicado por aqui.".into());
    }
    for (i, mudanca) in lote.iter().enumerate() {
        if let Err(erro) = firewall.aplicar(mudanca) {
            let mut desfeitas = 0;
            for feita in lote[..i].iter().rev() {
                if let Some(inverso) = feita.inverso()
                    && firewall.aplicar(&inverso).is_ok()
                {
                    desfeitas += 1;
                }
            }
            return Err(if i == 0 {
                erro
            } else {
                format!(
                    "{erro}\nO lote parou no passo {} de {}; {desfeitas} passo(s) anterior(es) foram desfeitos.",
                    i + 1,
                    lote.len()
                )
            });
        }
    }
    Ok(())
}
// #endregion
