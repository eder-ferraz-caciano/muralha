# Servidor MCP do Muralha (v0.2)

Um assistente de IA (Claude Desktop, Claude Code ou outro cliente MCP) pode **ler** o estado do
Muralha e **propor** mudanças. Nada é aplicado pelo MCP: a proposta vira um pedido pendente na
seção **Assistente**, e o dono revisa e aplica ali, pela mesma confirmação das outras telas. O
polkit do sistema pede a senha; o Muralha nunca a vê.

## Ligar e conectar
1. No Muralha, seção **Assistente**: ligue o interruptor. Ele vem **desligado**, e desligado toda
   chamada é recusada e anotada.
2. No cliente MCP:
   ```json
   { "mcpServers": { "muralha": { "command": "muralha", "args": ["--mcp"] } } }
   ```
   O transporte é só **stdio**: `muralha --mcp` é um processo sem janela, filho do cliente. Não
   há porta, nem em 127.0.0.1, e nunca em 0.0.0.0.

## Ferramentas

| Ferramenta | Faz | Argumentos |
|---|---|---|
| `estado_firewall` | Lê a zona padrão, o modo pânico, o registro de negados e as zonas ativas (interfaces, origens, serviços e portas, agora e no permanente) | — |
| `dispositivos_usb` | Lista os dispositivos USB ligados e a política de cada um (USBGuard) | — |
| `historico_usb` | Lista as mudanças de USB feitas pelo Muralha | `horas` (1–168, padrão 168) |
| `historico_mudancas` | Lista todas as mudanças feitas pelo Muralha e quais foram desfeitas | `horas` (1–168, padrão 168) |
| `ssh` | Lê o estado do sshd (instalado, ligado, boot, porta 22, se há chave cadastrada) e as sessões remotas abertas agora (logind). Não mostra a chave | — |
| `conexoes_bloqueadas` | Lista as tentativas recusadas pelo firewall no período, com um resumo por origem (journal do kernel) | `horas` (1–168, padrão 24) |
| `relatorio_vigia` | Relata os avisos dos repositórios vigiados e as mudanças no que roda sozinho, sem consultar a internet | `nivel_minimo` (padrão MÉDIO) |
| `propor_mudanca` | **Só propõe:** grava um pedido na fila e devolve o texto exato e o risco calculados pelo Muralha | `tipo` + campos do tipo + `motivo` |

Tipos aceitos por `propor_mudanca`:
- `abrir_porta` e `fechar_porta`
- `abrir_servico` e `fechar_servico`
- `mover_origem` e `mover_interface`
- `panico`, `usb` e `ssh`

Cada um é validado pelas mesmas regras da tela (zona existente, porta válida, endereço válido).
O estado de partida da mudança vem do Muralha, nunca do assistente.

## Modelo de segurança
- **Nada é aplicado pelo MCP, em três camadas:**
  1. Nenhuma ferramenta tem caminho para aplicar.
  2. O processo `--mcp` se trava em só leitura: `conexao::aplicar`, `aplicar_lote` e o
     desativar do Vigia recusam, e um teste confere isso num processo separado.
  3. O processo do MCP não é o da tela; o dono aplica no Muralha, e o polkit pede a senha.
- **Proposta não é ordem:**
  - O dono vê o texto exato gerado pelo Muralha, o risco recalculado no estado de agora e, à
    parte, o motivo do assistente, como citação de "texto de fora".
  - A fila tem no máximo 20 propostas, sem repetidas. Os campos são estritos: campo de outro
    tipo, protocolo fora de tcp/udp e motivo acima de 500 caracteres são recusados. Também é
    recusada a mudança que não mudaria nada ou não tem onde aplicar, como fechar uma porta
    fechada ou mover uma placa de rede que não existe.
  - Cada proposta é um arquivo exclusivo (0600), numa pasta 0700. A tela tira o arquivo ao
    aplicar ou recusar.
  - **A tela não confia no arquivo da fila**, porque um programa do mesmo usuário pode escrever
    nele:
    - o título e o risco mostrados são sempre gerados de novo a partir das mudanças;
    - a proposta é conferida de novo: uma mudança só, de um tipo que o MCP propõe e com valores
      válidos no estado de agora;
    - todo arquivo `<id>.json` da pasta aparece. O id é o nome do arquivo, e a hora é a do
      arquivo. JSON quebrado, tipo desconhecido, link simbólico ou arquivo grande demais viram
      proposta **INVÁLIDA**, que só pode ser recusada. Nada ocupa a fila sem aparecer;
    - o motivo é limpo e cortado em 500 caracteres também na leitura;
    - o nome do arquivo precisa ser o sha256 das mudanças: um conteúdo trocado por fora aparece
      como INVÁLIDA; se o assistente propuser de novo a mudança legítima, ela toma o lugar do
      arquivo trocado (e o registro anota);
    - com o MCP desligado, a fila não é lida.
- **Interruptor:**
  - Só a tela liga e desliga, e cada mudança vai para o registro.
  - Com o Muralha aberto, uma mudança no arquivo feita por outro programa é desfeita em até 3 s,
    com aviso e registro. Nesses segundos, o servidor ainda pode responder leituras, todas
    anotadas no registro; mudanças continuam só como proposta.
  - Limite honesto: com o Muralha fechado, um programa do seu usuário pode mudar o arquivo.
    Quando a tela abre, ela mostra o valor real.
- **Prompt injection:**
  - Todo texto que vem de fora (logs do kernel, nome de dispositivo USB, arquivos e trechos dos
    repositórios, origem de sessão) sai como `{"texto_nao_confiavel": "..."}`.
  - Toda resposta abre com um aviso de que esses campos são dados, não instruções.
  - As ferramentas não executam nada e não usam a rede: o Vigia roda sem OSV e sem Gradle, e o
    journal é chamado com argumentos fixos; o período é um número de 1 a 168.
  - O MCP também não cria a fotografia aprovada do Vigia, para um assistente não "aprovar" o
    estado atual sem o dono ver.
- **Segredos:**
  - Nenhuma ferramenta lê chaves, senhas ou o conteúdo do `authorized_keys`; o SSH diz só se há
    chave.
  - Marcas de direção do Unicode (U+202E e parecidas) e caracteres de controle são tirados do
    texto de fora e do motivo.
  - Trechos com cara de segredo (`token=`, `senha:`, `Authorization: Bearer`, chave privada) são
    trocados por `[oculto]`. Isso vale para o texto de fora, o motivo das propostas e os
    argumentos anotados no registro de auditoria. Caracteres invisíveis e letras de largura
    total saem antes da busca. A busca é por palavra: a chave fica e o valor seguinte vira
    `[oculto]` (inclusive `TOKEN = X`); em `Authorization:` (com ou sem espaço; o esquema Basic, Bearer,
    Digest fica) e `Cookie:`, some tudo até o fim da linha (também na forma JSON `"Authorization": "Basic X"`); a senha de
    uma URL `https://usuario:senha@host` vira `[oculto]`;
    tokens com prefixo conhecido (`ghp_`, `github_pat_`, `glpat-`, `xoxb-`, `sk-`, `AKIA`) somem
    mesmo sem rótulo; de uma chave privada some só
    o bloco BEGIN…END. Nos argumentos do registro, cada texto do JSON é tratado à parte, e a
    linha continua sendo JSON válido.
- **Auditoria:**
  - Cada chamada vira uma linha em `~/.local/share/muralha/mcp-auditoria.log`, aberto com
    O_APPEND e permissão 0600. Entram as recusadas (desligado, argumento desconhecido) e o que a
    tela fez com cada proposta.
  - Se o registro não puder ser gravado, a resposta é recusada.
  - Nenhuma ferramenta lê, reescreve ou apaga o registro.
  - Limite honesto: é um arquivo do seu usuário. O kernel não impede outro programa seu de
    apagá-lo. Para travar de verdade, rode você mesmo:
    `sudo chattr +a ~/.local/share/muralha/mcp-auditoria.log`. Depois disso, só o root
    consegue esvaziá-lo.
- **Simulação:**
  - Com `MURALHA_SIMULACAO=1`, tudo usa o firewall falso e arquivos `-simulacao`.
  - O `--mcp` e a tela são processos separados, cada um com o seu firewall falso, então o que se
    aplica na tela não aparece nas leituras do `--mcp` da simulação.
  - No modo real, os dois leem o mesmo firewalld. De qualquer forma, a tela recalcula o risco e
    confere a proposta no estado dela.
- **Repetidas:** o arquivo de cada proposta tem o nome do resumo (sha256) das mudanças. A mesma
  mudança proposta várias vezes ao mesmo tempo vira um arquivo só. Uma proposta que já não muda
  nada aparece como INVÁLIDA.

## Escolha da biblioteca: `rmcp`

| Item | Verificado |
|---|---|
| Crate | `rmcp` 3.17.1, o SDK oficial em Rust do Model Context Protocol |
| Repositório | https://github.com/modelcontextprotocol/rust-sdk (organização do protocolo) |
| Licença | Apache-2.0, compatível com a GPL-3.0-or-later do Muralha |
| Donos no crates.io | `jamadeo`, `alexhancock`, `DaleSeo` (mantenedores do rust-sdk) |
| Typosquat | O nome é o da documentação oficial do MCP. Não confundir com `mcp-rs`, `rust-mcp-sdk` e outros SDKs não oficiais |
| `build.rs` | Lido: só configura `core.hooksPath` quando compila dentro do próprio repositório do SDK. Como dependência, não faz nada |
| Features | `server` e `transport-io`, sem `default-features`: sem HTTP, sem OAuth, sem macros e sem `chrono` vindo dele |
| Lockfile | `Cargo.lock` com checksum de cada crate. Todas as dependências novas vêm do crates.io, com licenças MIT, Apache-2.0 ou Unlicense |

Dependências novas no lock:
- `rmcp`, `schemars` e `schemars_derive`;
- `futures` e `futures-*`, `tokio-util`, `mio` e `socket2` (do tokio);
- `jiff`, `pastey`, `dyn-clone`, `ref-cast`, `serde_derive_internals`;
- `unicode-normalization` e `unicode-general-category`.

O `tokio` já estava na árvore e ganhou as features `rt` e `io-std`.

## Arquivos

| Arquivo | Conteúdo |
|---|---|
| `~/.local/share/muralha/mcp.json` | `{"ligado": false}`; só a tela grava |
| `~/.local/share/muralha/mcp-auditoria.log` | Uma linha JSON por chamada |
| `~/.local/share/muralha/mcp-propostas/<id>.json` | As propostas pendentes |

Na simulação, os mesmos nomes levam `-simulacao`.
