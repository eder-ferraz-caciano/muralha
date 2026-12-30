# Muralha

**Painel de proteção do PC Linux, em português simples.** Mostra o que está exposto à internet
e o que só a rede de casa alcança, dá uma nota de proteção ao PC e muda o firewall, o SSH e o
USB sempre com confirmação, risco explicado e desfazer.

*[English version](README.en.md)*

![Proteção](docs/capturas/final/protecao.png)

## O que faz
| Seção | Para quê |
|---|---|
| **Proteção** (tela inicial) | Nota de 0 a 100 e o que melhorar, do mais grave ao mais leve, com ação de 1 clique quando há uma segura. SELinux, Secure Boot, disco, bloqueio de tela, programas esperando conexão, atualizações (só leitura). |
| **Saúde** | O que a internet alcança, o que só a rede de casa alcança, alertas por gravidade e diferenças entre "agora" e permanente. |
| **Zonas** | Cada zona do firewalld: quem está nela e o que libera, nas duas camadas. |
| **Ações** | Abrir/fechar porta ou serviço, mover interface ou origem, modo pânico, recarregar, registro de bloqueios. |
| **Presets** | Porta de dev só para a rede de casa, SSH só em casa, fechar tudo da internet, Samba só em casa, registrar tentativas. |
| **Histórico** | Tudo que o Muralha aplicou no firewall, no USB e no SSH, com desfazer (e refazer). O que o Vigia desativa tem a própria lista, com "Reativar". |
| **Bloqueios** | Tentativas recusadas, lidas do journal do kernel (só leitura). |
| **USB** | Dispositivos pelo USBGuard: permitir uma vez, sempre, ou bloquear; aviso de dispositivo novo e trava contra se trancar fora (bloquear o teclado em uso se desfaz sozinho em 60 s). |
| **SSH** | Estado real do servidor, quem alcança, ligar/desligar (agora e no boot) e "só para a rede de casa". |
| **Vigia** | Repositórios e dependências suspeitos (git hooks, fsmonitor, tarefas do VS Code, scripts de instalação do npm, lockfile com download de fora, typosquat, código ofuscado, fontes do Cargo/pip/Gradle, binários), o que passou a rodar sozinho (systemd, autostart, cron, `.bashrc`, chaves SSH, `ld.so.preload`…) com Aprovar/Investigar/Desativar e desfazer, integridade dos programas (`rpm -Va`) e ClamAV opcional. Só lê; nunca executa nada dos projetos. Consulta ao OSV opcional (manda só nome e versão). |
| **Assistente (MCP)** | Servidor MCP opcional (desligado por padrão, só stdio): um assistente de IA lê firewall, USB, SSH, bloqueios e o Vigia e **só propõe** mudanças, que você revisa e aplica na tela. Cada chamada vai para um registro de auditoria; texto de logs e repositórios sai marcado como não confiável. Veja [docs/MCP.md](docs/MCP.md). |

Toda mudança vira uma tela de confirmação com o texto exato e o risco. O nível de risco sai de
**uma só avaliação** (antes → depois), a mesma da Saúde e da Proteção; ALTO ou CRÍTICO exige
marcar "Entendi o risco".

| Saúde | SSH | USB |
|---|---|---|
| ![Saúde](docs/capturas/final/01-saude.png) | ![SSH](docs/capturas/final/ssh.png) | ![USB](docs/capturas/final/usb.png) |

## Segurança
- Fala com o firewalld, o systemd e o USBGuard só pelas APIs D-Bus oficiais. Quem pede a senha é
  o polkit do sistema, na janela dele; o Muralha nunca vê nem guarda senha. Nada de `sudo` ou shell.
- Sem servidor e sem porta aberta. (Só no modo de simulação, e só se você definir `MURALHA_QA_TOKEN`, sobe um servidor de testes automatizados em 127.0.0.1.)
- Modelo de ameaças e decisões: [ANALISE.md](ANALISE.md). Como relatar falhas: [SECURITY.md](SECURITY.md).

## Requisitos
- Linux com systemd e firewalld (testado no Fedora 45, GNOME; no Wayland a janela pode abrir pelo XWayland).
- Opcional: `usbguard` (seção USB) e `openssh-server` (seção SSH).

## Rodar a partir do código
Requisitos: Rust 1.92+. O `aylis-tool` (ferramenta do framework Aylis, 0.26) é usado para
gerar o código das telas e rodar; o código gerado já está no repositório (`rust/generated/`),
então dá para compilar só com o cargo: `cd rust && cargo build --release`. A primeira compilação
leva um ou dois minutos.

```bash
# Simulação: nada é aplicado no sistema (selo amarelo "Simulação" no cabeçalho)
MURALHA_SIMULACAO=1 aylis-tool run Muralha.aylisproj

# De verdade (lê o sistema; cada mudança pede a senha pelo polkit)
aylis-tool run Muralha.aylisproj

# Sem o aylis-tool (só o cargo)
cd rust && MURALHA_SIMULACAO=1 cargo run --release
```

Testes:
```bash
cd rust && cargo test              # inclui a matriz de coerência de risco (tests/matriz.rs)
aylis-tool check Muralha.aylisproj
```

## Pacote
`pacote/` tem o `.desktop`, o ícone e um `.spec` de RPM (Fedora). Flatpak fica para depois: o
app precisa falar com serviços do sistema (firewalld, systemd, USBGuard) pelo barramento do
sistema, o que exige furos no sandbox que anulam boa parte do ganho — ver ANALISE.md.

## Contribuir
Veja [CONTRIBUTING.md](CONTRIBUTING.md).

## Licença
[GPL-3.0-or-later](LICENSE). Um painel de segurança precisa ser auditável por quem o usa, e
melhorias devem voltar para a comunidade.
