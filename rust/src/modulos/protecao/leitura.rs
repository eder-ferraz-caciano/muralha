//! As leituras do painel, todas sem root: /sys, /proc, systemd (D-Bus) e gsettings.

use std::collections::HashMap;

use super::modelo::{COMPARTILHAMENTOS, Compartilhamento, EstadoProtecao, Escuta};

// #region Leitura
// Lê tudo (cada parte que falha fica como "não deu para saber")
pub fn ler() -> EstadoProtecao {
    EstadoProtecao {
        selinux: std::fs::read_to_string("/sys/fs/selinux/enforce").ok().map(|t| t.trim() == "1"),
        secure_boot: secure_boot(),
        disco_cripto: disco_cripto(),
        bloqueio_tela: gsettings("org.gnome.desktop.screensaver", "lock-enabled").map(|t| t == "true"),
        espera_tela: gsettings("org.gnome.desktop.session", "idle-delay")
            .and_then(|t| t.trim_start_matches("uint32 ").parse().ok()),
        escutando: escutando(),
        compartilhamentos: compartilhamentos(),
        kdeconnect: processo_rodando("kdeconnectd"),
    }
}

// A variável EFI SecureBoot: 4 bytes de atributos e 1 de valor
fn secure_boot() -> Option<bool> {
    let pasta = std::fs::read_dir("/sys/firmware/efi/efivars").ok()?;
    let arquivo = pasta
        .flatten()
        .find(|e| e.file_name().to_string_lossy().starts_with("SecureBoot-"))?;
    let bytes = std::fs::read(arquivo.path()).ok()?;
    bytes.get(4).map(|b| *b == 1)
}

// Algum volume do device-mapper é LUKS (uuid CRYPT-...)? Sem device-mapper: não
fn disco_cripto() -> Option<bool> {
    let pasta = std::fs::read_dir("/sys/block").ok()?;
    let mut algum = false;
    for e in pasta.flatten() {
        if let Ok(uuid) = std::fs::read_to_string(e.path().join("dm/uuid"))
            && uuid.starts_with("CRYPT-")
        {
            algum = true;
        }
    }
    Some(algum)
}

// `gsettings get` com argumentos fixos (sem texto do usuário)
fn gsettings(esquema: &str, chave: &str) -> Option<String> {
    let saida = std::process::Command::new("gsettings").args(["get", esquema, chave]).output().ok()?;
    saida.status.success().then(|| String::from_utf8_lossy(&saida.stdout).trim().to_string())
}

// O estado de cada compartilhamento conhecido (pelo systemd, só lendo)
fn compartilhamentos() -> Vec<Compartilhamento> {
    COMPARTILHAMENTOS
        .iter()
        .map(|(unit, nome, o_que)| {
            let (instalado, ativo, no_boot) =
                crate::modulos::ssh::systemd::estado_da_unit(unit).unwrap_or((false, false, false));
            Compartilhamento { unit: unit.to_string(), nome: nome.to_string(), o_que: o_que.to_string(), instalado, ativo, no_boot }
        })
        .collect()
}

// Algum processo com esse nome (/proc/*/comm)
fn processo_rodando(nome: &str) -> bool {
    std::fs::read_dir("/proc")
        .map(|p| {
            p.flatten()
                .any(|e| std::fs::read_to_string(e.path().join("comm")).is_ok_and(|c| c.trim() == nome))
        })
        .unwrap_or(false)
}
// #endregion

// #region Portas escutando
// TCP em LISTEN e UDP sem conexão, com o programa dono quando é do usuário
fn escutando() -> Vec<Escuta> {
    let donos = donos_dos_sockets();
    let mut v: Vec<Escuta> = Vec::new();
    for (arquivo, protocolo) in [("/proc/net/tcp", "tcp"), ("/proc/net/tcp6", "tcp"), ("/proc/net/udp", "udp"), ("/proc/net/udp6", "udp")] {
        let Ok(texto) = std::fs::read_to_string(arquivo) else {
            continue;
        };
        for e in ler_tabela(&texto, protocolo, &donos) {
            // A mesma porta em IPv4 e IPv6 vira uma linha; "aberta para fora" ganha de "só local"
            match v.iter_mut().find(|x| x.protocolo == e.protocolo && x.porta == e.porta) {
                Some(x) => {
                    x.so_local &= e.so_local;
                    if x.processo == "do sistema" {
                        x.processo = e.processo;
                    }
                }
                None => v.push(e),
            }
        }
    }
    v.sort_by_key(|e| (e.so_local, e.porta));
    v
}

// Uma tabela de /proc/net: (porta, só local, inode) → Escuta
pub fn ler_tabela(texto: &str, protocolo: &str, donos: &HashMap<u64, String>) -> Vec<Escuta> {
    texto
        .lines()
        .skip(1)
        .filter_map(|l| {
            let c: Vec<&str> = l.split_whitespace().collect();
            let estado = *c.get(3)?;
            // TCP: só LISTEN (0A). UDP: só o que não tem par (07 = sem conexão)
            if (protocolo == "tcp" && estado != "0A") || (protocolo == "udp" && estado != "07") {
                return None;
            }
            let (endereco, porta) = c.get(1)?.rsplit_once(':')?;
            let porta = u16::from_str_radix(porta, 16).ok()?;
            let inode: u64 = c.get(9)?.parse().ok()?;
            let so_local = endereco == "0100007F" || endereco == "00000000000000000000000001000000";
            Some(Escuta {
                protocolo: protocolo.into(),
                porta,
                so_local,
                processo: donos.get(&inode).cloned().unwrap_or_else(|| "do sistema".into()),
            })
        })
        .collect()
}

// inode do socket → nome do programa (só os processos do próprio usuário são legíveis)
fn donos_dos_sockets() -> HashMap<u64, String> {
    let mut m = HashMap::new();
    let Ok(pasta) = std::fs::read_dir("/proc") else {
        return m;
    };
    for p in pasta.flatten() {
        let Ok(fds) = std::fs::read_dir(p.path().join("fd")) else {
            continue;
        };
        let nome = std::fs::read_to_string(p.path().join("comm")).unwrap_or_default().trim().to_string();
        for fd in fds.flatten() {
            if let Ok(alvo) = std::fs::read_link(fd.path()) {
                let t = alvo.to_string_lossy();
                if let Some(n) = t.strip_prefix("socket:[").and_then(|x| x.strip_suffix(']')).and_then(|x| x.parse().ok()) {
                    m.insert(n, nome.clone());
                }
            }
        }
    }
    m
}
// #endregion
