# Muralha — design

## Princípios
1. **Linguagem de gente.** "Quem está na internet alcança", "só a rede de casa", "agora" e
   "permanente". O termo técnico (runtime, source, rich rule, LogDenied) aparece entre parênteses.
2. **Nada muda sem ver o que muda.** Toda ação desemboca na mesma caixa de confirmação:
   lista numerada do que muda, risco de cada item e o pior risco em destaque.
3. **O perigo tem cor.** Verde = protegido; amarelo = atenção; vermelho = algo aberto para a
   internet ou rede cortada. O selo do cabeçalho diz se é **Simulação** (amarelo) ou o
   **firewalld** real (verde).
4. **Leitura antes de escrita.** A primeira tela é Saúde; ações ficam em seção própria.

## Layout
```
┌──────┬──────────────────────────────────────────────────────────────┐
│ ◈    │ Título da seção                   [Simulação] [⟳ Atualizar] │
│Saúde │ descrição curta                                              │
│ ≡    ├──────────────────────────────────────────────────────────────┤
│Zonas │                                                              │
│ ☰    │                 FormStack (uma tela por seção)               │
│Ações │                                                              │
│ ✓    │                                                              │
│Presets                                                              │
│ ⟲    │                                           ┌ toasts ┐         │
│Hist. │                                           └────────┘         │
│ ⊘    │                                                              │
│Bloq. │                                                              │
└──────┴──────────────────────────────────────────────────────────────┘
```
- `frmPrincipal`: `NavigationRail` (estilo sidebar) + cabeçalho + `FormStack` + `ToastStack`
  + `pnlConfirmacao` (cartão centralizado, por cima de tudo).
- Cada seção é um form em `forms/<assunto>/` montado no `FormStack`; no `on_show` ela se
  redesenha com o último estado lido (`conexao::ultimo`).

## Telas
| Seção | Componentes | Captura |
|---|---|---|
| Saúde | `Banner` da situação, 4 `KpiCard`, 2 cartões lado a lado (internet × casa), cartão de achados (`Markdown`) | `etapa1/01-saude.png`, `08-saude-alerta.png` |
| Zonas | `ListBox` de zonas (padrão primeiro; ◉ internet, ⌂ casa, ▣ contêineres) + detalhe em `Markdown` com tabela agora × permanente | `02-zonas.png` |
| Ações | `SegmentedControl` da ação, `ComboBox` zona/item/protocolo, `SegmentedControl` da camada, cartões de pânico, recarga e registro, dica contextual | `03-acoes.png` |
| Presets | lista de receitas + prévia do lote com risco | `04-presets.png` |
| Histórico | lista (• aplicado, ↺ desfazer, ↩︎ desfeito) + detalhe + Desfazer | `05`, `09` |
| Bloqueios | botão de leitura, tabela de tentativas, "quem mais tentou" | `06-bloqueios.png` |
| Confirmação | `Banner` do risco, `Markdown` dos itens, "Entendi o risco" (ALTO/CRÍTICO), Cancelar/Aplicar | `07`, `10` |

## Tema (`themes/muralha-escuro.json`)
Base "Aylis Dark", família própria.

| Papel | Cor |
|---|---|
| fundo | `#0A0F14` |
| superfície / superfície 2 | `#111922` / `#17212C` |
| texto / apagado | `#E8EEF3` / `#8FA1B3` |
| primária (verde-segurança) | `#2DD4A7` |
| destaque | `#38BDF8` |
| perigo / atenção / sucesso | do tema base (`#F87171` / `#FBBF24` / `#34D399`) |

Fontes: Inter (texto) e JetBrains Mono (portas, interfaces, serviços em `código`).
Sem emoji colorido no Markdown (o renderizador não tem fonte de emoji): marcas em texto
`▲▲` crítico, `▲` alto, `●` médio, `○` baixo, `·` info.

## Estados
- **Lendo:** selo "Lendo o firewall…", botão Atualizar desligado.
- **Sem firewalld:** selo vermelho "Sem conexão com o firewalld" + aviso com o motivo.
- **Aplicando:** botão "Aplicando…", Cancelar desligado (o polkit pode estar pedindo a senha).
- **Erro do firewalld:** toast vermelho com a tradução (ex.: "Autorização negada ou cancelada")
  e o código original entre colchetes; o estado é relido.
- **Histórico vazio / journal vazio:** `EmptyState` com o próximo passo.
