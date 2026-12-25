# Como contribuir

Obrigado pelo interesse! Algumas regras do projeto — várias são de segurança e não negociáveis.

## Regras de segurança
- **Nunca teste mudanças no firewall/SSH/USB do seu próprio PC.** Rode em simulação
  (`MURALHA_SIMULACAO=1`) ou numa VM/contêiner descartável. O build de depuração recusa escrita
  real a menos que `MURALHA_PERMITIR_ESCRITA=1` esteja definida — use só em VM.
- Falar com o sistema **só pelas APIs D-Bus** (`zbus`). Nada de `firewall-cmd`, `sudo`, `pkexec`
  ou shell com texto do usuário. O app nunca pede nem guarda senha (isso é do polkit).
- Sem servidor e sem porta aberta.

## Toda mudança nova
Toda ação vira `Vec<Mudanca>` e passa pela confirmação comum (`compartilhado/confirmacao.rs`).
Uma mudança nova precisa de:
1. descrição em português simples e o **inverso** (desfazer);
2. aplicação no adaptador real (`firewall/dbus.rs`) **e** no falso (`firewall/falso.rs`);
3. precondição (`mudancas/precondicao.rs`);
4. teste em `rust/tests/nucleo.rs` — e entrar na matriz de `rust/tests/matriz.rs`.

**Risco:** não escreva nível de risco em tela nenhuma. O nível sai de `mudancas/risco.rs::risco`,
que compara a avaliação do PC antes e depois (`protecao::nota::avaliar`, a mesma da Saúde e da
Proteção). Se a sua mudança cria um perigo novo, ensine a **avaliação** a vê-lo; a matriz confere
que prévia, confirmação, Saúde e Proteção concordam e que o desfazer devolve o estado.

## Organização
- `forms/<assunto>/<assunto>.json` saem de `ferramentas/gerar_forms.py` (edite lá, rode o script
  e `aylis-tool generate Muralha.aylisproj`). `rust/generated/` é gerado: não edite.
- `rust/src/forms/` = telas; `rust/src/modulos/` = lógica sem tela; `rust/src/compartilhado/` =
  o que duas ou mais telas usam.
- Rust com `rustfmt`, 4 espaços, `// #region` / `// #endregion`, um comentário curto acima de
  cada função, nomes de domínio em português, sem `unwrap` em caminho de usuário.

## Antes de abrir um PR
```bash
cd rust && cargo test
aylis-tool check Muralha.aylisproj
```

## Traduções
A interface está em português do Brasil. Os textos ainda estão no código (Rust e
`ferramentas/gerar_forms.py`), escritos em frases completas e sem concatenação de pedaços de
frase, para facilitar a extração. O próximo passo é movê-los para `locales/` (um arquivo por
idioma); PRs nesse sentido são muito bem-vindos — comece pelo inglês.
