# Muralha

**A protection panel for your Linux PC, in plain language.** It shows what is exposed to the
internet and what only your home network can reach, gives the PC a protection score, and changes
the firewall, SSH and USB always with a confirmation, an explained risk and undo.

*[Versão em português](README.md)*

![Protection](docs/capturas/final/protecao.png)

> The interface is currently in Brazilian Portuguese only. Translations are welcome — see
> [CONTRIBUTING.md](CONTRIBUTING.md).

## What it does
| Section | Purpose |
|---|---|
| **Proteção** (Protection, start screen) | Score from 0 to 100 and what to improve, most serious first, with a one-click fix when a safe one exists. SELinux, Secure Boot, disk encryption, screen lock, listening programs, pending updates (read-only). |
| **Saúde** (Health) | What the internet reaches, what only the home network reaches, findings by severity, runtime vs permanent differences. |
| **Zonas** (Zones) | Every firewalld zone: who is in it and what it allows, in both layers. |
| **Ações** (Actions) | Open/close ports or services, move interfaces or sources, panic mode, reload, logging of denied packets. |
| **Presets** | Dev port for home only, SSH at home only, close everything from the internet, Samba at home only, log attempts. |
| **Histórico** (History) | Everything Muralha applied to the firewall, USB and SSH, with undo (and redo). What the Vigia disables has its own list, with "Reativar" (re-enable). |
| **Bloqueios** (Blocks) | Denied attempts read from the kernel journal (read-only). |
| **USB** | Devices through USBGuard: allow once, always, or block; new-device prompt and an anti-lockout guard (blocking the keyboard in use reverts by itself after 60 s). |
| **SSH** | Real server state, who can reach it, start/stop (now and at boot) and "home network only". |
| **Vigia** (Watch) | Suspicious repositories and dependencies (git hooks, fsmonitor, VS Code tasks, npm install scripts, lockfiles downloading from elsewhere, typosquats, obfuscated code, Cargo/pip/Gradle sources, committed binaries), what started running by itself (systemd, autostart, cron, `.bashrc`, SSH keys, `ld.so.preload`…) with Approve/Investigate/Disable and undo, package integrity (`rpm -Va`) and optional ClamAV. Read-only; never runs anything from the projects. Optional OSV lookup (sends only name and version). |
| **Assistente** (MCP) | Optional MCP server (off by default, stdio only): an AI assistant reads firewall, USB, SSH, blocked connections and Vigia, and **only proposes** changes that you review and apply in the app. Every call goes to an audit log; text from logs and repositories is marked as untrusted. See [docs/MCP.md](docs/MCP.md) (Portuguese). |

Every change opens a confirmation screen with the exact text and the risk. The risk level comes
from **a single evaluation** (before → after), the same one used by Health and Protection; HIGH or
CRITICAL requires ticking "I understand the risk".

## Security
- Talks to firewalld, systemd and USBGuard only through their official D-Bus APIs. The password
  prompt belongs to the system's polkit; Muralha never sees or stores passwords. No `sudo`, no shell.
- No server, no open port. (Only in simulation mode, and only if you set `MURALHA_QA_TOKEN`, an automated-testing server listens on 127.0.0.1.)
- Threat model and design decisions: [ANALISE.md](ANALISE.md) (Portuguese). Reporting
  vulnerabilities: [SECURITY.md](SECURITY.md).

## Requirements
- Linux with systemd and firewalld (tested on Fedora 45, GNOME; on Wayland the window may open through XWayland).
- Optional: `usbguard` (USB section) and `openssh-server` (SSH section).

## Running from source
Requires Rust 1.92+. `aylis-tool` (the Aylis framework tool, 0.26) regenerates the screen code
and runs the app; the generated code is committed (`rust/generated/`), so plain cargo works too:
`cd rust && cargo build --release`. The first build takes a minute or two.

```bash
# Simulation: nothing is applied to the system (yellow "Simulação" badge in the header)
MURALHA_SIMULACAO=1 aylis-tool run Muralha.aylisproj

# For real (reads the system; each change asks for the password through polkit)
aylis-tool run Muralha.aylisproj

# Without aylis-tool (plain cargo)
cd rust && MURALHA_SIMULACAO=1 cargo run --release
```

Tests:
```bash
cd rust && cargo test              # includes the risk-consistency matrix (tests/matriz.rs)
aylis-tool check Muralha.aylisproj
```

## Packaging
`pacote/` holds the `.desktop` file, the icon and an RPM `.spec` (Fedora). Flatpak is deferred:
the app must talk to system services over the system bus, which needs sandbox holes that cancel
most of the benefit.

## License
[GPL-3.0-or-later](LICENSE).
