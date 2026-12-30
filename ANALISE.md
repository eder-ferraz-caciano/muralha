# Muralha — análise inicial

Interface gráfica para administrar o firewall do próprio PC (Fedora 45, firewalld
2.5.2, interface D-Bus 1.15), escrita para quem não quer decorar `firewall-cmd`.

## 1. Cenário de exemplo (o mesmo do modo de simulação)

Um PC doméstico típico, usado nos testes e na simulação. Não é o estado de nenhuma máquina real.

| Zona | Ligada a | O que deixa entrar |
|---|---|---|
| `FedoraWorkstation` (padrão) | interface wifi `wlp2s0` | `dhcpv6-client`, `mdns`; nenhuma porta |
| `home` | source `192.168.50.0/24` | `ssh`, `mdns`, `samba-client`, `dhcpv6-client`, portas `1025-65535/tcp` |
| `docker` | bridges `docker0`, `br-…` | (zona dos contêineres) |

- Modo pânico desligado; `LogDenied` = `off` (o padrão do Fedora: nenhuma tentativa bloqueada vai para o journal).
- O pacote que chega pela wifi vindo de `192.168.50.x` cai na zona `home` (a source vence a
  interface); o resto, vindo da internet, cai na `FedoraWorkstation`.

## 2. Stack proposta

**Rust + Aylis (desktop), com `zbus` (blocking) para o D-Bus.** É a stack sugerida e é boa
aqui; não há motivo para trocar.

| Necessidade | Como fica |
|---|---|
| Falar com o firewalld | `zbus` 5, `Connection::system()`, interfaces `org.fedoraproject.FirewallD1` (runtime) e `.config` (permanente). Puro Rust, sem libdbus. |
| Autorização | O próprio firewalld consulta o polkit a cada método de escrita. As mensagens vão com a flag `ALLOW_INTERACTIVE_AUTHORIZATION`, e o agente do GNOME mostra a janela de senha. O app nunca vê a senha. |
| Tela | Aylis (o mesmo do AuraFetch), renderizador Skia **CPU** no Linux e vigia que cai para X11 se o Wayland não abrir a janela em 5 s. |
| Testes | Trait `Firewall` com dois adaptadores: `FirewallDbus` (real) e `FirewallFalso` (memória). Todo teste de mutação usa o falso; telas testadas no modo headless do Aylis, com fotos PNG. |

Alternativas descartadas:
- **Python + GTK4/libadwaita**: o `firewall-config` já é isso; teria D-Bus fácil, mas foge do
  padrão do usuário e não traz ganho real.
- **App web + servidor local**: obriga um servidor em 127.0.0.1, abre superfície (CSRF,
  outro usuário local, DNS rebinding) sem necessidade. O Muralha **não tem servidor**.
- **Chamar `firewall-cmd`/`pkexec`**: proibido pelo pedido e pior (texto de shell, parse de saída).

## 3. Plano em fases

| Fase | Entrega | Estado |
|---|---|---|
| 1 | Análise, CLAUDE.md, README, DESIGN, esqueleto Aylis | esta entrega |
| 2 | Núcleo: modelo, leitura D-Bus, adaptador falso, análise de exposição, mudanças com inverso, validação | esta entrega |
| 3 | Telas: Saúde, Zonas, Ações (com confirmação), Presets, Histórico com desfazer | esta entrega |
| 4 | Bloqueios: leitura do journal (LogDenied), só leitura | esta entrega (básico) |
| 5 | QA às cegas em loop até não sobrar CRÍTICO/ALTO/MÉDIO | em andamento |
| 6 | (futuro) teste de integração real numa VM/contêiner descartável com firewalld próprio; pacote RPM | depois |

## 4. Modelo de ameaças

Ativos: as regras do firewall (o que deixa a internet entrar no PC) e a senha do usuário.

| # | Ameaça | Mitigação |
|---|---|---|
| A1 | **O próprio app abre a máquina por engano** (clique errado, preset mal pensado) | Toda mudança passa pela confirmação com o texto exato e o risco; risco ALTO pede marcar "entendi"; presets só mexem em zonas da rede de casa; histórico com desfazer. |
| A2 | Entrada maliciosa vira injeção (porta `22; rm`, rich rule) | Nada de shell. Os argumentos vão tipados no D-Bus; porta, protocolo, CIDR, interface, serviço e zona são validados antes (listas fechadas onde dá). Rich rule não é editada pelo app nesta versão (só lida). |
| A3 | Roubo da senha | O app não pede nem guarda senha; quem pede é o agente do polkit do sistema. |
| A4 | Outro programa do usuário usa o app como ponte | Sem servidor, sem porta aberta, sem MCP de QA ligado por padrão. O polkit continua pedindo a senha para qualquer escrita. |
| A5 | Histórico adulterado faz o "desfazer" aplicar outra coisa | O desfazer mostra a mesma confirmação, com o texto recalculado do registro; o arquivo fica em `~/.local/share/muralha/` com permissão 0600. |
| A6 | Estado lido desatualizado (outra ferramenta mudou) | Releitura depois de cada mudança (e após erro) e no botão Atualizar; o firewalld recusa o que já está feito (`ALREADY_ENABLED`) e o app traduz. Ouvir os sinais `Reloaded`/`PanicMode*` fica para a fase 6. |
| A7 | Modo pânico derruba a rede no meio de algo | Risco ALTO explicado ("corta toda a rede, inclusive esta sessão de download"); o desligar fica sempre à mão. |
| A8 | Mudança só em runtime some no reboot (ou só permanente não vale agora) | Escolha explícita runtime / permanente / os dois, e a tela de Zonas mostra a diferença. |
| A9 | **Desenvolvimento mexe no firewall do desenvolvedor** | Build de depuração recusa escrita no adaptador real (só com `MURALHA_PERMITIR_ESCRITA=1`); `MURALHA_SIMULACAO=1` usa o falso; testes só com o falso. |

## 5. Riscos do próprio firewall que o app vai apontar

- `ssh` aberto na zona `home`: qualquer aparelho da rede 192.168.50.x tenta login. Aceitável
  se a senha/chave for forte; o painel avisa como risco médio da rede de casa.
- `1025-65535/tcp` na `home`: largo de propósito (dev). O painel lembra que vale para todo
  aparelho da rede, inclusive visitante no wifi.
- `LogDenied off`: sem registro de tentativas; a tela de Bloqueios explica e oferece ligar.

---

# Fase 2: painel de proteção do PC de casa

O Muralha deixa de ser só o firewall e vira o painel visual de proteção de um PC Linux pessoal.
É local, sem gestão remota, sem VNC e sem servidor. As regras de segurança continuam as mesmas:
no desenvolvimento não há escrita real, toda mutação passa pelo adaptador falso, o polkit pede a
senha e o app nunca a vê.

## 6. O que o app precisa ler (e como, sem root)
| Item | Como o app lê | Sem acesso |
| --- | --- | --- |
| USBGuard | D-Bus `org.usbguard1` | seção USB explica como instalar |
| sshd | systemd pelo D-Bus (`ActiveState`, `UnitFileState`) + `/proc/net/tcp` | — |
| `/etc/ssh/sshd_config.d/` | ilegível sem root no Fedora | "desconhecido" (helper fica para a fase 2b) |
| Atualizações | `pkcon get-updates` (PackageKit, só leitura) | mensagem de erro |
| SELinux | `/sys/fs/selinux/enforce` | "não deu para saber" |
| Secure Boot | variável EFI `SecureBoot-*` | "não deu para saber" |
| Criptografia de disco | `/sys/block/dm-*/dm/uuid` (`CRYPT-`) | "não deu para saber" |

## 7. Decisões por recurso

### 7.1 USB: **USBGuard** pelo D-Bus (`org.usbguard1`)
- **Rejeitado: regras udev próprias ou `authorized=0` no sysfs.** Exigiriam um helper root do
  próprio app, ou seja, um serviço privilegiado novo para auditar. Também não persistem a política
  e não tratam o dispositivo que chega com o PC desligado. O USBGuard já resolve isso, é
  empacotado no Fedora, tem polkit e emite sinais D-Bus (`DevicePresenceChanged`,
  `DevicePolicyChanged`).
- **Instalação** (o usuário roda):
  ```bash
  sudo dnf install usbguard usbguard-dbus
  sudo sh -c 'usbguard generate-policy > /etc/usbguard/rules.conf'
  sudo systemctl enable --now usbguard usbguard-dbus
  ```
  O `generate-policy` libera tudo o que está ligado no momento: é a lista inicial com o teclado e
  o mouse atuais.
- **O app:**
  - lista os dispositivos com fabricante, produto, interfaces (HID, armazenamento, rede) e estado;
  - ao chegar um dispositivo bloqueado, notifica com "Permitir uma vez" (`applyDevicePolicy`
    allow, sem permanente), "Sempre" (allow + permanente) e "Bloquear";
  - grava cada decisão no histórico, com desfazer.
- **Trava anti-autobloqueio:**
  - Bloquear um dispositivo com interface HID (teclado ou mouse) é **CRÍTICO**. A confirmação
    exige digitar o nome do dispositivo.
  - Se for o último HID permitido, o app **recusa**.
  - Bloqueio de HID só vale de forma temporária por 60 s, com uma contagem "Manter bloqueado?"
    que precisa ser confirmada pelo mouse ou teclado que restaram. Sem resposta, o app desfaz.
  - O caminho de volta fica documentado: `sudo usbguard allow-device <id>`, ou desligar o
    usbguard num TTY.
- **Ameaças:**
  - **U1, BadUSB que se passa por teclado:** a política nova bloqueia todo HID novo. A
    notificação mostra "este pendrive diz ser um TECLADO", com risco ALTO.
  - **U2, app bloqueia o próprio usuário:** coberto pela trava acima.
  - **U3, outro processo pede liberação:** só o polkit autoriza, e a ação `org.usbguard1` exige
    admin.

### 7.2 SSH
- **Ligar e desligar:** `org.freedesktop.systemd1` (`StartUnit`, `StopUnit`, `EnableUnitFiles`
  e `DisableUnitFiles` de `sshd.service`), autorizado pelo polkit `org.freedesktop.systemd1.manage-units`.
  - Ligar o sshd é **ALTO** se alguma zona da internet tiver `ssh`.
  - Antes de ligar, o app oferece "só para a rede de casa": um preset que já existe e fecha o ssh
    nas zonas da internet, mantendo-o na zona da casa (origem 192.168.50.0/24).
- **Como o app lê o estado do SSH:**
  - "Escuta?" e "em qual porta" vêm do `ActiveState` do systemd e de `/proc/net/tcp{,6}`, que é
    legível sem root e casa a porta com o inode e o processo.
  - Senha, root e chave **não são legíveis sem root**: `sshd_config.d` é 0700. Para isso o app
    usa `sshd -T` por um helper com polkit (`pkexec` de um binário fixo, sem texto do usuário),
    ou mostra "desconhecido" com o botão "Ler configuração (pede senha)". Decisão: **fase 2b**.
    Até lá o painel mostra o que é legível e diz o que não é.
- **Endurecimento sugerido**, com texto para leigo: `PasswordAuthentication no` (só com chave já
  cadastrada), `PermitRootLogin no`, `MaxAuthTries 3`.
  - Escrever um arquivo de drop-in `/etc/ssh/sshd_config.d/50-muralha.conf` também exige o
    helper. Fica para a **fase 2b**, com o mesmo helper.
  - Trava: o app nunca desliga a senha sem uma `authorized_keys` não vazia do usuário.
- **Ameaças:**
  - **S1, ligar o ssh exposto:** o risco ALTO e o preset casa.
  - **S2, trancar o usuário fora** ao desligar a senha sem chave: coberto pela trava.
  - **S3, helper root virar porta de escalada:** o helper só aceita argumentos de uma lista
    fechada, não recebe texto livre e é avaliado em revisão própria.

### 7.3 Outros itens do painel, por prioridade
| Prio | Item | Leitura/escrita | Nota |
| --- | --- | --- | --- |
| 1 | **Portas escutando + processo dono** | leitura (`/proc/net/*` + `/proc/<pid>/fd`; processo de outro usuário aparece como "do sistema") | cruza com o firewall: "escuta E está liberada para a internet" é ALTO |
| 1 | **Nota geral de saúde** | leitura | soma ponderada dos achados; cada um tem uma ação de 1 clique que gera `Vec<Mudanca>`, passa pela confirmação e tem desfazer |
| 2 | **SELinux / Secure Boot / disco** | só leitura (`/sys/fs/selinux/enforce`, efivars, `lsblk`) | disco sem LUKS: aviso informativo com link; o app **não** criptografa |
| 2 | **Atualizações pendentes** | leitura PackageKit (`GetUpdates`) | botão abre o GNOME Software; o app não instala |
| 2 | **Compartilhamentos** (Samba, NFS, Avahi, KDE Connect) | leitura (units do systemd + portas) | ação = fechar serviço no firewall ou parar unit (polkit) |
| 3 | **Logins falhos** | leitura do journal (`_COMM=sshd`, `gdm`), sem root só o do usuário | pode ficar vazio sem grupo `wheel`/`adm`: diz isso |
| 3 | **Bloqueio de tela** | leitura `org.gnome.desktop.screensaver` | ação: link para Configurações |
| — | *Cortado:* antivírus, varredura de rede da casa, VPN | — | fora do escopo de "meu PC"; risco ou ruído alto |

### 7.4 Projeto aberto
- **Licença:** GPL-3.0-or-later. É uma ferramenta de segurança do usuário: quem a redistribuir
  modificada precisa publicar o código, e o usuário pode auditar o que roda com o polkit. É a
  mesma licença do firewalld e do GNOME, e as dependências (Rust, zbus MIT/Apache) são compatíveis.
- **README** em pt-BR e en. Os textos da tela ficam centralizados em `compartilhado/texto.rs`, a
  base para a tradução (gettext ou fluent na fase 3).
- **Empacotamento:** `.desktop`, ícone SVG e **RPM** primeiro, com um `.spec` em `pacote/`.
  - O **Flatpak** consegue falar com o D-Bus do sistema (`--system-talk-name=org.fedoraproject.FirewallD1`,
    `org.usbguard1`, `org.freedesktop.systemd1`), e o polkit funciona pela sessão.
  - Mas o `/proc` do host e o journal ficam limitados no sandbox. Por isso o Flatpak fica para a
    fase 3, com as leituras degradando com aviso.
- CONTRIBUTING.md, SECURITY.md (relato privado por e-mail ou GitHub Security Advisories) e
  capturas por etapa.

## 8. Blocos da fase 2
1. **USB:** adaptador `usb` (trait + `dbus` + `falso`), tela, notificação, trava, testes, QA.
2. **SSH:** estado legível, ligar e desligar pelo systemd, preset casa, testes, QA.
3. **Painel:** portas escutando, SELinux, Secure Boot, disco, atualizações, compartilhamentos e
   nota geral, testes, QA.
4. **Projeto aberto:** licença, READMEs, `.desktop`, ícone, `.spec`, CONTRIBUTING, SECURITY,
   capturas.
5. **Fase 2b:** helper root fechado para ler e escrever o `sshd_config`, com revisão de segurança
   própria antes.

## 9. Andamento da fase 2 (25/12/2026)
- **USB:** feito. 6 rodadas de QA às cegas, a última sem achados.
- **SSH:** feito. Estado, quem alcança, ligar/desligar e o boot; o desfazer volta exatamente ao estado anterior. 8 rodadas de QA.
- **Painel de proteção:** seção "Proteção", que é a tela inicial. Tem:
  - a nota de 0 a 100;
  - os itens do mais grave ao mais leve, com ação de 1 clique onde ela é segura: desligar Samba, NFS, Cockpit ou Avahi pelo systemd, e fechar na internet a porta de um programa que escuta;
  - SELinux, Secure Boot, disco, bloqueio de tela, programas escutando e atualizações pelo `pkcon`, só leitura.
  - O app só pode parar ou ligar as units da lista `COMPARTILHAMENTOS`; qualquer outra é recusada no adaptador real.
- **Adiado:**
  - Logins falhos: sem o grupo `adm`/`wheel`, o journal do sistema não é legível. Fica para a fase 2b, com o helper.
  - Mudar o bloqueio de tela pelo app: hoje ele só aponta o caminho nas Configurações.

## 10. Projeto aberto (25/12/2026)
- **Licença:** GPL-3.0-or-later (`LICENSE`, `Cargo.toml`). Um painel de segurança precisa ser auditável por quem usa, e as melhorias devem voltar para a comunidade.
- **Documentos:**
  - `README.md` (pt-BR) e `README.en.md`, com capturas em `docs/capturas/final/`;
  - `CONTRIBUTING.md`, com as regras de segurança, a fonte única de risco e a matriz;
  - `SECURITY.md`, com o relato privado.
- **Pacote:** `pacote/` tem `muralha.desktop` (validado pelo desktop-file-validate), `muralha.svg` e `muralha.spec`. O RPM compila sem o aylis-tool, porque `rust/generated/` está versionado.
- **Flatpak:** adiado. O app precisa de `--system-talk-name` para firewalld, systemd1 e usbguard1. Esses furos anulam a maior parte do sandbox e a ação precisaria de polkit no host. O RPM é o caminho honesto.
- **Tradução:** os textos estão em frases completas e sem concatenação, prontos para extrair para `locales/`. A extração é o próximo passo.
- **Coerência de risco:**
  - `risco()` compara a avaliação do PC antes e depois da mudança: a mesma avaliação da Saúde e da Proteção;
  - `tests/matriz.rs` confere todas as combinações (SSH × chave × origem pública × zonas × ações, mais o desfazer e o pânico).

## 11. Fase 3: Vigia (25/12/2026)
Um vigia leve e honesto contra repositórios e dependências infectados de propósito e contra programas que passam a rodar sozinhos. Não é um antivírus.

**Decisões**
- **Nunca executar nada do repositório.**
  - Nem `git`: `git status` pode rodar um `core.fsmonitor` malicioso.
  - O Vigia só lê arquivos, sem seguir links simbólicos e sem abrir arquivo com mais de 2 MiB.
  - A lista de binários sai do disco, não de `git ls-files`.
- **Varredura incremental.**
  - Cada repositório tem uma "impressão" barata: tamanho e data de `.git/config`, `HEAD`, `index`, hooks, manifestos, lockfiles, `node_modules`, `.vscode` e `.devcontainer`.
  - Só o que mudou é relido.
  - Há varredura agendada a cada 30 min e "Refazer do zero" sob demanda.
  - O teste de desempenho exige que a 2ª passada não releia nada.
- **Allowlist para não dar alarme falso:**
  - gerenciadores de hooks: husky, pre-commit, lefthook, git-lfs;
  - pacotes npm com script de instalação legítimo: esbuild, sharp, @swc/core, puppeteer…;
  - scripts de rotina: `husky`, `tsc`, `prisma generate`…;
  - nomes legítimos parecidos com populares: color, preact, md-5, libm, boto….
- **Severidade:**
  - CRÍTICO só com evidência de "baixar e executar", shell reverso, roubo de credencial ou código ofuscado que executa;
  - ALTO para mecanismos que rodam sozinhos sem necessidade: `fsmonitor`, `folderOpen`, `initializeCommand`, registro alternativo, typosquat;
  - MÉDIO para "confira";
  - BAIXO para o normalmente legítimo.
- **Hooks:** o Git não copia hooks no clone. Hook executável que o usuário não criou foi posto por algum programa neste PC, e o "por que importa" diz isso.
- **OSV e Gradle (opt-in, desligado por padrão):**
  - para o OSV vai só `{ecosystem, name, version}`; o teste confere o corpo byte a byte;
  - o `gradle-wrapper.jar` é comparado com o SHA-256 oficial da versão do `distributionUrl`; diferença vira ALTO, porque pode ser jar de outra versão.
- **Execução automática:**
  - a primeira fotografia vira a aprovada;
  - as diferenças mostram as linhas novas como evidência.
- **Desativar:**
  - **Sem pkexec**, porque o CLAUDE.md proíbe; isso diverge do pedido original da central.
  - Units do systemd: o real usa o D-Bus do systemd (sessão para as do usuário, sistema com polkit pedindo a senha).
  - Arquivos do usuário: autostart renomeado; linhas novas de `.bashrc` e chaves comentadas com marca; `chmod -x` em `~/.local/bin`.
  - Arquivos de root (cron, `ld.so.preload`, repositórios): viram um comando que o usuário roda.
  - Tudo tem "Reativar".
  - No build de depuração, o real é recusado; na simulação, o falso só anota.
- **Integridade:** `nice rpm -Va --nodeps --noscripts --nomtime`, filtrado para programas e bibliotecas com conteúdo (5/S) ou permissão (M/U/G) diferentes. Configuração (`c`) e documentação ficam de fora.
- **ClamAV:** só se já estiver instalado; senão, o Vigia mostra `sudo dnf install clamav clamav-update && sudo freshclam` para o usuário rodar.
- **Simulação:**
  - cenário de exemplo inofensivo numa pasta temporária: scripts começam com `exit 0` e endereços usam `.invalid`;
  - fotografia, cache e desativados ficam só em memória.

**Testes** (`tests/vigia.rs`, `tests/vigia_tela.rs`)
- repositórios de exemplo;
- matriz de 58 casos (positivos e falsos positivos);
- execução automática com aprovar e comentar/descomentar exato;
- integridade, ClamAV e OSV;
- desempenho incremental;
- `leitura_real_vigia`, que só lê.
- Com a detecção de comandos perigosos desligada de propósito, a matriz acusa 8 casos.

**Calibração com a auditoria real dos repositórios (25/12/2026)**

Os casos viraram fixtures equivalentes; os repositórios reais não foram tocados.

O que passou a ser detectado:
- **Typosquat que só corta ou acrescenta o fim** (`body-parse` em vez de `body-parser`): MÉDIO. A troca de letras continua ALTO.
- **Versão `latest`, `*` ou vazia:** MÉDIO.
- **Comandos automáticos do devcontainer** (`postStartCommand` etc.): BAIXO. `initializeCommand` continua ALTO.
- **JitPack:** MÉDIO.
- **Repositório sem remote:** BAIXO.
- **Pasta de projeto fora do git:** BAIXO.
- **`node_modules` sem `package.json`** (`npm i` no lugar errado): MÉDIO.
- **Cache e `.min.js` versionados:** lidos do `.git/index` (formato v2 e v3) sem rodar git.
- **proc-macros de crates incomuns:** conferidas como o `build.rs`.
- **`~/.npmrc`, `~/.cargo/config`, `pip.conf` e o init do Gradle:** entram na fotografia do que roda sozinho.

Calibração e apresentação:
- **`build.rs` que baixa binário pelo caminho oficial** (`skia-bindings`, `openssl-src`…): só INFO.
- **Allowlist de scripts de instalação:** ganhou `@nativescript/core`. Os outros pacotes citados pela auditoria já estavam nela.
- **Malware separado de vulnerabilidade:** "OSV: pacotes MALICIOSOS conhecidos (não rode)" e "OSV: falhas de segurança conhecidas (atualize)" saem em grupos separados.
- **`npm audit` não é usado**, porque rodaria o npm.

Ficou de fora:
- **Tarball instalado × `integrity`:** exigiria o tarball original. O cache do npm é endereçado por hash, mas conferir byte a byte seria pesado e frágil.
- **Caches globais** (`~/.npm`, `~/.cargo/registry`, `~/.m2`, `~/.gradle/caches`): fora da varredura por peso. Só os `build.rs` e proc-macros das crates incomuns usadas são lidos.

## 12. v0.2: servidor MCP (29/12/2026)
Decisões, registradas aqui; os detalhes estão em `docs/MCP.md`.
- **Transporte só stdio** (`muralha --mcp`), sem 127.0.0.1. Um processo filho do cliente não
  abre porta e evita autenticação local. O pedido aceitava stdio ou 127.0.0.1; ficou o mais
  fechado.
- **Processo separado da tela**, travado em só leitura. A tela e o MCP conversam só por arquivos
  na pasta de dados: o interruptor, a fila de propostas (um arquivo por proposta, sem corrida
  entre os processos) e o registro de auditoria (O_APPEND).
- **Proposta = `Vec<Mudanca>`** montado pelo Muralha a partir do estado atual. Passa pela mesma
  `confirmacao::pedir` (texto exato e risco) e pelo polkit. O motivo do assistente aparece como
  citação de texto de fora.
- **Sem macros do `rmcp`**: o servidor implementa `list_tools` e `call_tool` à mão, com esquema
  JSON explícito. São menos dependências, e o despacho, a validação e a auditoria ficam num lugar
  só (`ferramentas::chamar`), testável sem o protocolo.
- **O MCP não usa a rede e não cria fotografia aprovada do Vigia**, para o assistente não aprovar
  nada indiretamente.
- **Auditoria:** append-only pelo código. A trava do kernel (`chattr +a`) é opcional e fica para
  o dono rodar, porque pede root.
