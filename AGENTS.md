# Guia para agentes e contribuidores — Muralha

Painel de proteção para Linux (firewalld, SSH, USB, Vigia). Rust + Aylis. Veja `ANALISE.md` e `docs/DESIGN.md`.

## Regras de segurança
- **Nunca aplique mudança real no sistema durante o desenvolvimento.** Leitura pode.
  - Rode o app só em simulação: `MURALHA_SIMULACAO=1 aylis-tool run Muralha.aylisproj` (selo "Simulação" no cabeçalho).
  - O build de depuração recusa escrita no sistema real. Testes de mutação só no adaptador falso; integração real só em VM/contêiner descartável.
- Fale com o firewalld e o systemd só pela API D-Bus (`zbus`). Nada de `firewall-cmd`, `sudo`, `pkexec` ou shell com texto do usuário. A senha é do polkit; o app nunca pede nem guarda.
- O Vigia só LÊ os repositórios analisados: nunca executa nada deles (nem git, install ou build).
- Comandos que precisam de root viram texto para o usuário rodar.

## Organização
- `forms/<assunto>/<assunto>.json` → `rust/src/forms/<assunto>/<assunto>.rs`. Os JSON saem de `ferramentas/gerar_forms.py` (rode o script + `aylis-tool generate`).
- `rust/src/modulos/<assunto>/`: lógica sem tela. `rust/src/compartilhado/`: o que 2+ telas usam.
- `rust/generated/` é gerado pelo Aylis: não editar.

## Convenções
- 4 espaços, `rustfmt`, `// #region X` / `// #endregion`, um comentário curto acima de cada função.
- Nomes de domínio em português. Sem `unwrap` em caminho de usuário. D-Bus e disco em segundo plano.
- Toda ação vira `Vec<Mudanca>` e passa pela tela de confirmação (texto exato + risco). Mudança nova: descrição, inverso, risco, aplicação no real e no falso, teste.

## Verificação
```bash
cd rust && cargo test
aylis-tool check Muralha.aylisproj
```
