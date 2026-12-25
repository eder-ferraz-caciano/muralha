//! Integridade dos pacotes: `rpm -Va` filtrado para mostrar só programas e bibliotecas cujo
//! conteúdo mudou (configuração e documentação ficam de fora).

use super::modelo::{Aviso, Nivel};

// #region Leitura
/// Pastas de programas e bibliotecas.
const PASTAS: &[&str] = &["/usr/bin/", "/usr/sbin/", "/usr/lib/", "/usr/lib64/", "/usr/libexec/", "/bin/", "/sbin/", "/lib/", "/lib64/", "/boot/"];

// Roda o rpm -Va com prioridade baixa (fixo, sem texto do usuário). Leva alguns minutos.
pub fn verificar() -> Result<Vec<Aviso>, String> {
    let saida = std::process::Command::new("nice")
        .args(["-n", "19", "rpm", "-Va", "--nodeps", "--noscripts", "--nomtime"])
        .output()
        .map_err(|e| format!("Não deu para rodar o rpm: {e}"))?;
    Ok(interpretar(&String::from_utf8_lossy(&saida.stdout)))
}

// Lê a saída do rpm -Va e devolve só o que importa
pub fn interpretar(texto: &str) -> Vec<Aviso> {
    let mut avisos = Vec::new();
    for l in texto.lines() {
        let Some((flags, resto)) = l.split_once(' ') else { continue };
        let resto = resto.trim_start();
        let (tipo, caminho) = match resto.split_once(' ') {
            Some((t, c)) if t.len() == 1 && c.trim_start().starts_with('/') => (t, c.trim_start()),
            _ => ("", resto),
        };
        if ["c", "d", "g", "l", "r", "a"].contains(&tipo) || !PASTAS.iter().any(|p| caminho.starts_with(p)) {
            continue;
        }
        if flags == "missing" {
            avisos.push(Aviso::novo(Nivel::Baixo, "rpm-faltando", format!("Falta um arquivo de programa: {caminho}"), caminho, l,
                "Um arquivo instalado por pacote sumiu. Pode ser só limpeza manual; reinstalar o pacote resolve."));
            continue;
        }
        if flags.len() != 9 {
            continue;
        }
        let conteudo = flags.contains('5') || flags.contains('S');
        let dono = flags.contains('M') || flags.contains('U') || flags.contains('G');
        if conteudo {
            avisos.push(Aviso::novo(Nivel::Alto, "rpm-conteudo", format!("O conteúdo de {caminho} não é o que o pacote instalou"), caminho, l,
                "Um programa do sistema alterado fora do dnf é sinal clássico de invasão (ou de alguém que trocou o arquivo à mão). Reinstale o pacote e investigue."));
        } else if dono {
            avisos.push(Aviso::novo(Nivel::Medio, "rpm-permissao", format!("Permissão ou dono de {caminho} mudou"), caminho, l,
                "Permissão diferente da do pacote (por exemplo, um programa que ganhou setuid) pode dar poder de administrador a quem não devia."));
        }
    }
    super::modelo::ordenar(&mut avisos);
    avisos
}

// Explica as letras do rpm -Va
pub fn legenda() -> &'static str {
    "S = tamanho · M = permissão · 5 = conteúdo (hash) · U/G = dono · T = data. Só programas e bibliotecas; arquivos de configuração mudam de propósito e ficam de fora."
}
// #endregion
