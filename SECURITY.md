# Política de segurança

O Muralha mexe no firewall, no SSH e no USB do PC. Falhas de segurança são levadas a sério.

## Como relatar
**Não abra issue pública para vulnerabilidades.** Use o relato privado do repositório
("Security" → "Report a vulnerability" / GitHub Security Advisories). Se o repositório não tiver essa opção, abra uma issue pedindo um contato privado, sem detalhes da falha. Inclua:
- versão (ou commit) e distribuição;
- passos para reproduzir (de preferência em simulação, `MURALHA_SIMULACAO=1`);
- o impacto que você vê.

Resposta inicial em até 7 dias. Correções de segurança têm prioridade sobre qualquer outra coisa.

## O que conta como vulnerabilidade
- O app aplicar uma mudança sem a confirmação, ou diferente do texto mostrado.
- Um risco subestimado (ex.: algo que expõe o PC à internet aparecer como BAIXO).
- O desfazer não devolver o estado anterior de forma que deixe o PC mais exposto.
- Qualquer caminho em que o app peça, veja ou guarde senha, ou rode shell/`sudo`.
- O servidor de QA (só em simulação, 127.0.0.1, com token) ficar acessível de outra forma.

## Modelo de ameaças
Ver [ANALISE.md](ANALISE.md): o app roda como o usuário, sem privilégio próprio; toda escrita
passa pelo polkit do sistema, que pede a senha na janela dele.
