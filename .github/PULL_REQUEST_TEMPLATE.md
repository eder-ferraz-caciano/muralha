## O que muda

<!-- Descreva a mudança e por quê. Ligue a issue, se houver. -->

## Checklist
- [ ] `cd rust && cargo test` passa (inclui a matriz de risco e a do Vigia)
- [ ] `aylis-tool check Muralha.aylisproj` sem erros (se mexeu em telas)
- [ ] Testei **só em simulação** (`MURALHA_SIMULACAO=1`) ou em VM descartável — nunca no meu PC real
- [ ] Nenhum binário, arquivo compilado, captura com dado pessoal ou segredo no diff
- [ ] Nenhuma dependência nova — ou a justificativa está abaixo (o que faz, quem mantém, por que não dá sem)
- [ ] Mudança nova no sistema tem descrição, desfazer, risco pela avaliação única, aplicação no real e no falso, e teste
- [ ] Nada de `sudo`, `pkexec`, shell com texto do usuário ou senha pedida pelo app

## Dependências novas (se houver)

<!-- nome, versão, para quê, alternativas consideradas -->
