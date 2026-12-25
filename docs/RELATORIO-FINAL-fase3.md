# Relatório final — fase 3: Vigia

Branch `feat/vigia`, criada a partir de `feat/muralha-inicial`. Commits locais, **sem push**.

## O que entrou
A aba **Vigia** tem quatro partes. Cada aviso traz nível, evidência (arquivo e trecho), "por que importa" e "o que fazer".

1. **Projetos e dependências**
   - Pastas escolhidas pelo usuário (padrão `~/Documentos/GitHub`). Varredura incremental agendada a cada 30 min, mais "Examinar agora", "Refazer do zero" e "Inspecionar antes de instalar".
   - git:
     - hooks ativos;
     - `core.fsmonitor`, `hooksPath`, `insteadOf`, `sshCommand` e filtros;
     - submódulos;
     - repositório sem remote;
     - cache e `.min.js` versionados, lidos do `.git/index` sem rodar git.
   - Editores e ambiente: `.vscode/tasks.json` (`folderOpen`), `settings.json` apontando para programa do repositório, devcontainer (`initializeCommand` ALTO, `post*Command` BAIXO) e `.envrc`.
   - npm:
     - scripts de instalação (do projeto e de `node_modules`);
     - código ofuscado e comandos de "baixar e executar";
     - lockfile com download de fora do registro ou sem `integrity`;
     - typosquat: corte do fim MÉDIO, troca de letras ALTO;
     - versão `latest` ou `*`;
     - `node_modules` sem `package.json`.
   - Cargo:
     - fontes git e path, registro alternativo, typosquat;
     - `build.rs` e proc-macros de crates incomuns;
     - downloads oficiais (como `skia-bindings`) contam só como INFO.
   - pip e Gradle:
     - pip: `--extra-index-url`, `--trusted-host`, URLs, typosquat, `setup.py` com `cmdclass`;
     - Gradle: `distributionUrl`, JitPack, repositórios `http://`, `gradle-wrapper.jar` comparado com o checksum oficial.
   - Binários versionados e pastas de projeto fora do git.
   - **OSV opt-in.** Manda só `{ecosystem, name, version}`, e o teste confere o corpo exato. Os resultados aparecem em dois grupos separados: **maliciosos (não rode)** e **falhas conhecidas (atualize)**. O achado também aparece no repositório, citando o lockfile.
2. **O que roda sozinho**
   - A fotografia aprovada cobre:
     - systemd de usuário e de sistema, autostart, cron e timers;
     - `.bashrc`, `.profile` e `.zshrc` (e similares);
     - `authorized_keys` (uma entrada por chave);
     - `/etc/ld.so.preload`;
     - `~/.local/bin` e `~/bin`, com ALTO se o nome imita um comando do sistema;
     - extensões do VS Code;
     - repositórios dnf e flatpak, com ALTO para `gpgcheck=0` ou `http://`;
     - `~/.npmrc`, `~/.cargo/config`, `pip.conf` e o init do Gradle.
   - **Aprovar / Investigar / Desativar**, com "Reativar" para desfazer. Item CRÍTICO ou ALTO exige marcar "Entendi".
   - Arquivos de root mostram o comando para o usuário rodar; o app nunca usa sudo.
   - Units do systemd são desativadas pelo D-Bus, com o polkit pedindo a senha. Em desenvolvimento esse caminho não roda: o build de depuração recusa, e a simulação usa o falso.
3. **Integridade:** `nice rpm -Va --nodeps --noscripts --nomtime`, mostrando só programas e bibliotecas com conteúdo ou permissão alterados, com a linha do rpm e a legenda.
4. **ClamAV opcional:** sob demanda e só se já estiver instalado. Se não estiver, a aba mostra como instalar; o app nunca instala.

## Segurança
- **Leitura apenas.** O Vigia nunca executa nada dos repositórios, nem git. Não segue links simbólicos e ignora arquivos de mais de 2 MiB.
- **Mutações:** só o desativar, que roda no falso na simulação e nos testes e é recusado no build de depuração. Nenhuma mudança real foi feita no PC.
- **Nomes vindos do disco** aparecem entre aspas, sem os sinais de gravidade e sem `;` nem quebra de linha. Um arquivo malicioso não consegue criar uma linha falsa de alerta.
- **Exemplos inofensivos:** a simulação e os testes usam repositórios falsos em pasta temporária. Os scripts começam com `exit 0` e os endereços usam `.invalid`.
- **Divergências do pedido** (registradas no ANALISE §11):
  - sem pkexec, porque o CLAUDE.md proíbe; units vão pelo D-Bus com polkit, e arquivos de root viram comando para o usuário;
  - sem `npm audit`, porque rodaria o npm.

## QA às cegas (simulação)

Placar de cada rodada: CRÍTICO / ALTO / MÉDIO / BAIXO.

| Rodada | Placar | Commit da correção |
|---|---|---|
| 1 | 0 / 0 / 8 / 9 | 69f28c8 |
| 2 | 0 / 1 / 1 / 8 | f11cd87 |
| 3 | **0 / 0 / 0 / 4** | 3d5c301 (os 4 BAIXOs corrigidos) |

Entre as rodadas 1 e 2 entrou a calibração com a auditoria real de repositórios de um PC de desenvolvimento: d2b52d1, com fixtures equivalentes, sem tocar nos repositórios.

## Testes
- `tests/vigia.rs`, 16 testes:
  - repositórios de exemplo, incluindo um limpo que não acusa nada;
  - **matriz de 67 casos**, positivos e de falso positivo. Com a detecção de comandos perigosos desligada de propósito, 8 deles falham;
  - fotografia e diferenças; aprovar; comentar e descomentar devolve o texto exato;
  - desativar real recusado no build de depuração;
  - integridade, ClamAV e OSV;
  - `.git/index`; `build.rs` e proc-macro do registro;
  - pastas soltas; `;` nos nomes; `.repo` sem assinatura;
  - **desempenho:** a 2ª varredura não relê nada, e um hook novo faz reler só aquele repositório.
- `tests/vigia_tela.rs`: o fluxo da tela em simulação, com clique duplo, "Entendi", desativar e reativar, aprovar, investigar, integridade e ClamAV.
- `leitura_real_vigia` (ignorado, só lê): fotografia real com 205 itens em menos de 1 s; o repositório do Muralha tem só 1 aviso BAIXO (sem remote).
- Suíte inteira verde; `aylis-tool check`: 0 erros, 0 avisos.

Capturas: `docs/capturas/final/vigia-*.png`.

## O que não foi coberto
- Conferir se o tarball instalado bate com o `integrity` do lock.
- Varrer os caches globais (`~/.npm`, `~/.cargo/registry`, `~/.m2`, `~/.gradle/caches`). Só os `build.rs` e proc-macros das crates incomuns em uso são lidos.
- Varredura com o app fechado: o agendamento roda enquanto o Muralha está aberto.
- Interface em inglês: os textos estão em pt-BR; os READMEs pt/en descrevem o Vigia.

## Comandos que precisam de root
Nenhum para usar o Vigia. Para o ClamAV opcional, se você quiser: `sudo dnf install clamav clamav-update && sudo freshclam`.
