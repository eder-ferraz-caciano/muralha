# Checklist de publicação no GitHub

Tudo abaixo é configuração no site, feita pelo dono do repositório. Nada disso foi aplicado automaticamente.

## 0. Antes do primeiro push
- [ ] Confira o autor do commit (`git log -1 --format='%an <%ae>'`). Para não expor o e-mail pessoal, use o endereço `@users.noreply.github.com` (Settings → Emails → "Keep my email addresses private") e refaça o commit com `git commit --amend --reset-author`.
- [ ] Publique só a branch `publicacao` como `main`: `git push -u origin publicacao:main`. As branches antigas (com o histórico completo) ficam só no seu PC.
- [ ] Confirme que `CLAUDE.md` e `code-sync.json` não estão no commit (`git ls-files | grep -E 'CLAUDE|code-sync'` não mostra nada).

## 1. Proteção da branch `main` (Settings → Rules → Rulesets, ou Branches)
- [ ] Exigir pull request antes do merge, com **1 aprovação**.
- [ ] Exigir revisão de **code owner**.
- [ ] Descartar aprovações antigas quando chegam commits novos.
- [ ] Exigir que o check **CI / testes** passe (e branch atualizada).
- [ ] **Bloquear force-push** e **bloquear deleção**.
- [ ] Opcional: exigir commits assinados (configure antes uma chave SSH ou GPG de assinatura).
- [ ] Não liste ninguém em "bypass" (nem você), para valer para todos.

## 2. Actions (Settings → Actions → General)
- [ ] Fork pull request workflows: **"Require approval for all outside collaborators"**.
- [ ] Workflow permissions: **"Read repository contents and packages permissions"** (token só leitura).
- [ ] Desmarque "Allow GitHub Actions to create and approve pull requests".
- [ ] Mantenha desmarcado "Send secrets and variables to workflows from fork pull requests".
- [ ] Opcional: "Allow select actions" com as três usadas (`actions/checkout`, `dtolnay/rust-toolchain`, `Swatinem/rust-cache`), já fixadas por SHA no `ci.yml`.

## 3. Segurança (Settings → Code security)
- [ ] **Private vulnerability reporting**: ligado (o `SECURITY.md` e o modelo de issue apontam para ele).
- [ ] **Secret scanning** e **Push protection**: ligados.
- [ ] **Dependabot alerts** e **security updates**: ligados (o `dependabot.yml` cuida das atualizações de cargo e actions).
- [ ] Opcional: CodeQL não cobre Rust de forma madura; dispense.
- [ ] Conta: **2FA** ligado (de preferência chave de segurança ou app, não SMS).

## 4. Releases
- [ ] Proteja as tags de versão (Rulesets → alvo "tags", padrão `v*`): só você cria, sem deleção nem atualização.
- [ ] Gere o pacote localmente ou numa Action própria de release e publique os arquivos com `SHA256SUMS` (`sha256sum muralha-* > SHA256SUMS`).
- [ ] Opcional: assine `SHA256SUMS` (`gpg --detach-sign` ou `cosign`) e use **artifact attestations** (`actions/attest-build-provenance`) numa Action de release que rode só em tag e só no repositório principal.

## O que já está no repositório
- `.github/ISSUE_TEMPLATE/` (bug, ideia; issue em branco desligada; falhas de segurança → relato privado).
- `.github/PULL_REQUEST_TEMPLATE.md` (testes, simulação, sem binários, dependência nova justificada).
- `.github/CODEOWNERS` (dono de tudo, com destaque para `.github/`, `pacote/`, `build.rs`, `Cargo.*`, `ferramentas/`).
- `.github/workflows/ci.yml`: `permissions: contents: read`, só `pull_request` (nunca `pull_request_target`), `persist-credentials: false`, actions por SHA, nenhuma secret.
- `.github/dependabot.yml` (cargo em `/rust` e github-actions, semanal).
