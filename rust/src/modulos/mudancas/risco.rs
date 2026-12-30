//! O risco de cada mudança, calculado sobre o estado atual, para a tela de confirmação.

use crate::modulos::firewall::modelo::Estado;
use crate::modulos::mudancas::mudanca::Mudanca;
use crate::modulos::mudancas::validacao::tamanho_faixa;
use crate::modulos::saude::exposicao::{Alcance, Nivel, alcance, explicar_servico};

// #region Tipos
/// O risco de uma mudança: nível e a explicação em linguagem leiga.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Risco {
    pub nivel: Nivel,
    pub texto: String,
}
// #endregion

// #region Cálculo
// Quem a zona alcança, pelo nome
fn alcance_de(estado: &Estado, zona: &str) -> Alcance {
    estado
        .zona(zona)
        .map(|z| alcance(estado, z))
        .unwrap_or(Alcance::Inativa)
}

// O risco de uma mudança sozinha
pub fn risco(estado: &Estado, mudanca: &Mudanca) -> Risco {
    let base = risco_da_acao(estado, mudanca);
    com_avaliacao(estado, mudanca, base)
}

// O estado depois da mudança (a mesma aplicação do adaptador falso); None se ela não se aplica
pub fn simular(estado: &Estado, mudanca: &Mudanca) -> Option<Estado> {
    use crate::modulos::firewall::porta::Firewall;
    let mut f = crate::modulos::firewall::falso::FirewallFalso::exemplo();
    f.estado = estado.clone();
    f.aplicar(mudanca).ok()?;
    Some(f.estado)
}

// FONTE ÚNICA: o que a avaliação do PC (a mesma da Saúde e da Proteção) passa a apontar depois da
// mudança decide o nível mínimo, e cada ponto novo vira um motivo no texto
fn com_avaliacao(estado: &Estado, mudanca: &Mudanca, mut base: Risco) -> Risco {
    let Some(depois) = simular(estado, mudanca) else {
        return base;
    };
    let (_, antes) = crate::modulos::protecao::nota::avaliar(estado);
    let (_, novos) = crate::modulos::protecao::nota::avaliar(&depois);
    let mut motivos = Vec::new();
    for i in novos.iter().filter(|i| i.nivel <= Nivel::Medio) {
        if crate::modulos::protecao::nota::e_novo(&antes, i) {
            if i.nivel < base.nivel {
                base.nivel = i.nivel;
            }
            motivos.push(format!("{}: {}", i.nivel.nome(), i.titulo.trim_start_matches("Firewall: ")));
        }
    }
    if !motivos.is_empty() {
        base.texto = format!("{} Depois disso, o PC passa a ter: {}.", base.texto, motivos.join("; "));
    }
    base
}

// O risco próprio da ação (o texto explicativo); o nível final sai de `risco`
fn risco_da_acao(estado: &Estado, mudanca: &Mudanca) -> Risco {
    let mut base = risco_sem_aviso(estado, mudanca);
    // Expor o SSH ligado e sem chave à internet: CRÍTICO, venha por onde vier
    let internet = |z: &str| crate::modulos::saude::exposicao::zonas_da_internet(estado).iter().any(|x| x.nome == z);
    let p22 = crate::modulos::firewall::modelo::Porta::nova("22", "tcp");
    let expoe_ssh = match mudanca {
        Mudanca::AbrirServico { zona, servico, .. } => servico == "ssh" && internet(zona),
        Mudanca::AbrirPorta { zona, porta, .. } => internet(zona) && crate::modulos::presets::presets::cobre(porta, &p22),
        _ => false,
    };
    // Qualquer outro caminho (mover interface, origem...): compara antes e depois
    let ssh_na_internet = |e: &Estado| {
        crate::modulos::saude::exposicao::zonas_da_internet(e).iter().any(|z| {
            z.runtime.target.eq_ignore_ascii_case("ACCEPT")
                || z.runtime.servicos.iter().any(|s| s == "ssh")
                || z.runtime.portas.iter().any(|p| crate::modulos::presets::presets::cobre(p, &p22))
        })
    };
    let mut depois = estado.clone();
    let expoe_ssh = expoe_ssh
        || (crate::modulos::firewall::falso::aplicar_camada(&mut depois, mudanca, true).is_ok()
            && !ssh_na_internet(estado)
            && ssh_na_internet(&depois));
    if expoe_ssh && estado.ssh.ativo && !estado.ssh.tem_chave && base.nivel > Nivel::Critico {
        base.nivel = Nivel::Critico;
        base.texto = format!("O servidor SSH está LIGADO e não há chave configurada (deve aceitar senha): qualquer um na internet poderia tentar adivinhar a senha e entrar no terminal deste PC. {}", base.texto);
    }
    // Interface movida só "agora": o NetworkManager mantém a zona nova até reconectar
    if let Mudanca::MoverInterface { camada: crate::modulos::firewall::modelo::Camada::Runtime, .. } = mudanca {
        base.texto += " Atenção: interface movida só \"agora\" continua na zona nova mesmo ao recarregar o firewall; volta à zona salva quando a conexão reconectar ou o PC reiniciar.";
    }
    // Porta já coberta por outra liberação da mesma zona: avisa que é redundante
    if let Mudanca::AbrirPorta { zona, porta, .. } = mudanca {
        if let Some(z) = estado.zona(zona) {
            if let Some(ja) = z
                .runtime
                .portas
                .iter()
                .find(|p| *p != porta && crate::modulos::presets::presets::cobre(p, porta))
            {
                base.texto = format!(
                    "{} Atenção: a zona {zona} já libera {} e isso inclui esta porta; a mudança é redundante.",
                    base.texto,
                    ja.texto()
                );
            }
        }
    }
    base
}

// O risco da mudança, sem o aviso de redundância
fn risco_sem_aviso(estado: &Estado, mudanca: &Mudanca) -> Risco {
    let r = |nivel, texto: String| Risco { nivel, texto };
    match mudanca {
        Mudanca::AbrirPorta { zona, porta, .. } => match alcance_de(estado, zona) {
            Alcance::Internet if tamanho_faixa(porta) > 1000 => r(
                Nivel::Critico,
                format!(
                    "Faixa enorme ({} portas) aberta para a INTERNET: na prática é quase igual a aceitar tudo. Não faça isso.",
                    tamanho_faixa(porta)
                ),
            ),
            Alcance::Internet if crate::modulos::presets::presets::cobre(porta, &crate::modulos::firewall::modelo::Porta::nova("22", "tcp")) => r(
                Nivel::Alto,
                format!(
                    "{} Na zona {zona}, que recebe tráfego da INTERNET, qualquer pessoa de fora poderá tentar entrar neste PC. Para usar o SSH em casa, use a seção SSH → \"Só para a rede de casa\".",
                    if porta.porta == "22" {
                        "A porta 22 é a do SSH (acesso remoto ao terminal).".to_string()
                    } else {
                        format!("A faixa {} ({} portas) inclui a 22, que é a do SSH (acesso remoto ao terminal).", porta.texto(), tamanho_faixa(porta))
                    }
                ),
            ),
            Alcance::Internet => r(
                Nivel::Alto,
                format!(
                    "A zona {zona} recebe tráfego da INTERNET: qualquer pessoa de fora poderá tentar falar com a porta {}. Para dev, prefira a zona da rede de casa.",
                    porta.texto()
                ),
            ),
            Alcance::RedeDeCasa if tamanho_faixa(porta) > 1000 => r(
                Nivel::Medio,
                {
                    let inicio: u32 = porta.porta.split('-').next().and_then(|a| a.trim().parse().ok()).unwrap_or(0);
                    let sistema = if inicio < 1024 { " Inclui portas de sistema (abaixo de 1024), usadas por serviços do próprio PC." } else { "" };
                    let ja: Vec<String> = estado
                        .zona(zona)
                        .map(|z| z.runtime.portas.iter().filter(|f| {
                            let lim = |t: &str| -> (u32, u32) {
                                let (a, b) = t.split_once('-').unwrap_or((t, t));
                                (a.trim().parse().unwrap_or(0), b.trim().parse().unwrap_or(0))
                            };
                            let ((a, b), (c, d)) = (lim(&porta.porta), lim(&f.porta));
                            f.protocolo == porta.protocolo && a <= d && c <= b
                        }).map(|f| f.texto()).collect())
                        .unwrap_or_default();
                    let parte = if ja.is_empty() { String::new() } else { format!(" Parte já estava liberada ({}).", ja.join(", ")) };
                    format!(
                        "Faixa grande ({} portas) para todo aparelho da rede de casa. Da internet, não entra.{sistema}{parte}",
                        tamanho_faixa(porta)
                    )
                },
            ),
            Alcance::RedeDeCasa => {
                // Porta de um serviço sensível (SSH, Samba...): o mesmo nível que a Saúde dá
                let sensivel = ["ssh", "samba", "cockpit", "vnc-server", "rdp", "mysql", "postgresql"].into_iter().find(|s| {
                    crate::modulos::presets::presets::portas_do_servico(s)
                        .iter()
                        .any(|p| crate::modulos::presets::presets::cobre(porta, p))
                });
                match sensivel {
                    Some(s) => {
                        let ja = estado.zona(zona).is_some_and(|z| z.runtime.servicos.iter().any(|x| x == s));
                        r(
                            Nivel::Medio,
                            format!(
                                "{} é do serviço {s} ({}). Só a rede de casa alcança; da internet, não entra.{}",
                                porta.texto(),
                                primeira_maiuscula(explicar_servico(s).0),
                                if ja { format!(" A zona {zona} já libera o serviço {s}: abrir a porta é redundante.") } else { String::new() }
                            ),
                        )
                    }
                    None => r(Nivel::Baixo, "Só aparelhos da rede de casa alcançam esta porta. Da internet, não entra.".into()),
                }
            }
            Alcance::Conteineres => r(
                Nivel::Baixo,
                "Só os contêineres do Docker alcançam esta zona.".into(),
            ),
            Alcance::Inativa => r(
                if tamanho_faixa(porta) > 1000 { Nivel::Medio } else { Nivel::Baixo },
                format!("A zona {zona} não tem interface nem origem: hoje não tem efeito. A regra fica guardada e passa a valer se uma placa de rede ou origem for posta nessa zona depois."),
            ),
        },
        Mudanca::AbrirServico { zona, servico, .. } => {
            let (o_que, inofensivo) = explicar_servico(servico);
            let o_que = primeira_maiuscula(o_que);
            match alcance_de(estado, zona) {
                Alcance::Internet if !inofensivo => r(
                    Nivel::Alto,
                    format!("{o_que}. Na zona {zona}, fica exposto a qualquer um na INTERNET."),
                ),
                Alcance::RedeDeCasa if servico == "ssh" => r(
                    Nivel::Medio,
                    "Qualquer aparelho da rede de casa poderá tentar entrar no terminal deste PC."
                        .into(),
                ),
                Alcance::Internet => r(Nivel::Baixo, format!("{o_que}.")),
                _ => r(Nivel::Baixo, format!("{o_que}. Da internet, não entra.")),
            }
        }
        Mudanca::FecharPorta { porta, .. } if tamanho_faixa(porta) > 1 => r(
            Nivel::Medio,
            format!(
                "Fecha a FAIXA INTEIRA {} ({} portas), não só uma: tudo o que usa qualquer porta dessa faixa deixa de receber conexões. Se precisa de alguma delas, abra de novo só essa depois.",
                porta.texto(),
                tamanho_faixa(porta)
            ),
        ),
        Mudanca::FecharPorta { porta, .. } => r(
            Nivel::Baixo,
            format!(
                "Fecha a entrada. O que usava a porta {} deixa de receber conexões de fora.",
                porta.texto()
            ),
        ),
        Mudanca::FecharServico { servico, .. } if servico == "dhcpv6-client" => r(
            Nivel::Medio,
            "O dhcpv6-client deixa o roteador dar o endereço IPv6 a este PC. Sem ele, o IPv6 pode parar de funcionar (o IPv4 continua).".into(),
        ),
        Mudanca::FecharServico { servico, .. } => r(
            Nivel::Baixo,
            if servico.ends_with("-client") {
                format!("Fecha a entrada das respostas de {servico}: este PC pode deixar de ver o que os outros aparelhos da rede compartilham.")
            } else {
                format!("Fecha a entrada. Quem usava {servico} de outro aparelho para falar com este PC deixa de conseguir.")
            },
        ),
        Mudanca::MoverInterface { interface, para, .. } => {
            // Sem zona de destino: volta a seguir a zona padrão
            let para = if para.is_empty() { &estado.zona_padrao } else { para };
            let destino = estado.zona(para);
            let aceita = destino.is_some_and(|z| z.runtime.target.eq_ignore_ascii_case("ACCEPT"));
            let real = !crate::modulos::saude::exposicao::interface_virtual(interface);
            let expostos = destino.map(itens_expostos).unwrap_or_default();
            let libera = destino.map(itens_todos).unwrap_or_default();
            if aceita && real {
                r(
                    Nivel::Critico,
                    format!("A zona {para} aceita TUDO: a interface {interface} deixaria a internet entrar em qualquer porta deste PC.{}",
                        if estado.ssh.ativo && !estado.ssh.tem_chave { " Inclusive no SSH, que está ligado e entra com senha." } else { "" }),
                )
            } else if real && !expostos.is_empty() {
                r(
                    Nivel::Alto,
                    format!("A interface {interface} fala com a internet (ou com o wifi onde o PC estiver). Na zona {para}, ficariam expostos a quem estiver lá: {}.", expostos.join(", ")),
                )
            } else {
                r(
                    Nivel::Medio,
                    format!(
                        "Tudo que chega por {interface} passa a seguir a zona {para}, que libera: {}. A conexão pode cair por um instante. Interfaces do NetworkManager guardam a zona na conexão: o permanente pode precisar ser ajustado lá.",
                        if aceita { "TUDO (alvo ACCEPT)".to_string() } else if libera.is_empty() { "nada".to_string() } else { libera.join(", ") }
                    ) + if real && libera.is_empty() {
                        " Sem nada liberado, o IPv6 automático (DHCPv6) e a descoberta de aparelhos na rede (mDNS) também param."
                    } else {
                        ""
                    },
                )
            }
        }
        Mudanca::MoverSource { source, para, .. } => {
            let destino = estado.zona(para);
            let aceita = destino.is_some_and(|z| z.runtime.target.eq_ignore_ascii_case("ACCEPT"));
            let publica = !crate::modulos::mudancas::validacao::source_privada(source);
            let expostos = destino.map(itens_expostos).unwrap_or_default();
            // Endereço único ou rede inteira, no texto
            let unico = !source.contains('/') || source.ends_with("/32") || source.ends_with("/128");
            let quem = if unico {
                format!("o aparelho {}", source.split('/').next().unwrap_or(source))
            } else {
                format!("todo aparelho de {source}")
            };
            if para.is_empty() && publica {
                r(
                    Nivel::Baixo,
                    format!("Tira a origem {source}, que inclui endereços da INTERNET: isso PROTEGE. Os aparelhos dela voltam a ser tratados pela zona da interface."),
                )
            } else if para.is_empty() {
                r(
                    Nivel::Medio,
                    format!("Os aparelhos de {source} voltam a ser tratados pela zona da interface (a da internet)."),
                )
            } else if publica && aceita {
                r(
                    Nivel::Critico,
                    format!("{source} inclui endereços da INTERNET e a zona {para} aceita TUDO: eles entrariam em qualquer porta deste PC."),
                )
            } else if aceita {
                r(
                    Nivel::Alto,
                    format!("A zona {para} aceita TUDO: {quem} entraria em qualquer porta deste PC."),
                )
            } else if publica
                && estado.ssh.ativo
                && !estado.ssh.tem_chave
                && destino.is_some_and(|z| {
                    z.runtime.servicos.iter().any(|s| s == "ssh")
                        || z.runtime.portas.iter().any(|p| crate::modulos::presets::presets::cobre(p, &crate::modulos::firewall::modelo::Porta::nova("22", "tcp")))
                })
            {
                r(
                    Nivel::Critico,
                    format!("{source} inclui endereços da INTERNET e o servidor SSH está LIGADO sem chave configurada (deve aceitar senha): qualquer um na internet poderia tentar adivinhar a senha e entrar no terminal deste PC."),
                )
            } else if publica && !expostos.is_empty() {
                r(
                    Nivel::Alto,
                    format!("{source} inclui endereços da INTERNET: eles teriam acesso a {}.", expostos.join(", ")),
                )
            } else if !expostos.is_empty() {
                r(
                    Nivel::Medio,
                    format!("Com a zona {para}, {quem} passa a alcançar: {}.", expostos.join(", ")),
                )
            } else {
                r(
                    Nivel::Medio,
                    format!("{} passa a seguir as regras da zona {para}.", primeira_maiuscula(&quem)),
                )
            }
        }
        Mudanca::Panico { ligar: true } => r(
            Nivel::Alto,
            "Corta TODA a rede deste PC na hora: downloads, chamadas e o próprio acesso à internet param até desligar.".into(),
        ),
        Mudanca::Panico { ligar: false } => {
            // O que volta a valer quando o pânico sai
            let mut sem_panico = estado.clone();
            sem_panico.panico = false;
            match crate::modulos::saude::exposicao::analisar(&sem_panico).first() {
                Some(a) if a.nivel <= Nivel::Alto => r(
                    a.nivel,
                    format!("A rede volta com as regras das zonas, e elas têm problema: {}.", a.titulo),
                ),
                _ => r(Nivel::Baixo, "A rede volta, com as regras normais das zonas.".into()),
            }
        }
        Mudanca::LogNegados { .. } => r(
            Nivel::Baixo,
            "Só muda o que é anotado no registro do sistema (journal); não abre nem fecha nada.".into(),
        ),
        Mudanca::Unidade { nome, para, .. } if para.ativo => r(
            Nivel::Medio,
            format!("O {nome} volta a esperar conexões. Quem o firewall deixa chegar pode usá-lo."),
        ),
        Mudanca::Unidade { nome, .. } => r(
            Nivel::Baixo,
            format!("O {nome} para. O que dependia dele na rede (pastas, impressoras, descoberta de aparelhos) deixa de funcionar até religar."),
        ),
        Mudanca::SshDefinir { para, .. } if para.ativo => {
            let mut r0 = risco_ssh(estado);
            if para.no_boot && !estado.ssh.no_boot {
                r0.texto += " Ele também vai LIGAR SOZINHO sempre que o PC iniciar.";
            }
            r0
        }
        // Volta a ligar no início do PC, mas continua parado agora (o inverso de "Não ligar ao iniciar")
        Mudanca::SshDefinir { de, para } if !de.ativo && !para.ativo && para.no_boot => r(
            Nivel::Medio,
            "Continua parado agora, mas volta a LIGAR SOZINHO quando o PC iniciar.".into(),
        ),
        Mudanca::SshDefinir { para, .. } if para.no_boot => r(
            Nivel::Medio,
            "Desliga só agora: o SSH continua marcado para LIGAR SOZINHO quando o PC iniciar. Para desligar de vez, use \"Não ligar ao iniciar\" na seção SSH.".into(),
        ),
        // Já parado: só deixa de ligar sozinho no início do PC
        Mudanca::SshDefinir { de, .. } if !de.ativo => r(
            Nivel::Baixo,
            "O SSH já está parado; agora ele também deixa de ligar sozinho quando o PC iniciar.".into(),
        ),
        Mudanca::SshDefinir { .. } => r(
            Nivel::Baixo,
            "Quem estiver conectado por SSH cai. O PC deixa de aceitar acesso remoto ao terminal.".into(),
        ),
        Mudanca::Ssh { ligar: true, .. } => risco_ssh(estado),
        Mudanca::Ssh { ligar: false, no_boot: false } if estado.ssh.no_boot => r(
            Nivel::Medio,
            "Desliga só até reiniciar: o SSH está marcado para LIGAR SOZINHO quando o PC iniciar. Para desligar de vez, use \"Não ligar ao iniciar\" na seção SSH depois.".into(),
        ),
        Mudanca::Ssh { ligar: false, .. } => r(
            Nivel::Baixo,
            "Quem estiver conectado por SSH cai. O PC deixa de aceitar acesso remoto ao terminal.".into(),
        ),
        Mudanca::Usb { id, para, permanente, .. } => risco_usb(estado, *id, *para, *permanente),
        Mudanca::Recarregar => {
            let perdas: Vec<String> = estado
                .zonas
                .iter()
                .filter_map(|z| {
                    crate::modulos::saude::exposicao::diferenca_texto(z)
                        .map(|t| format!("{}: {t}", z.nome))
                })
                .collect();
            if perdas.is_empty() {
                r(
                    Nivel::Baixo,
                    "O que vale agora (runtime) já é igual ao permanente: nada muda na prática.".into(),
                )
            } else {
                r(
                    Nivel::Medio,
                    format!("O que muda ao recarregar (o que só vale \"agora\" some e o que está só no permanente passa a valer): {}", perdas.join(" | ")),
                )
            }
        }
    }
}

// O risco de ligar o SSH: depende de quem o firewall deixa chegar na porta 22
fn risco_ssh(estado: &Estado) -> Risco {
    let libera = |z: &crate::modulos::firewall::modelo::Zona| {
        z.runtime.servicos.iter().any(|s| s == "ssh")
            || z.runtime.portas.iter().any(|p| p.protocolo == "tcp" && crate::modulos::presets::presets::cobre(p, &crate::modulos::firewall::modelo::Porta::nova("22", "tcp")))
            || z.runtime.target.eq_ignore_ascii_case("ACCEPT")
    };
    let internet: Vec<String> = crate::modulos::saude::exposicao::zonas_da_internet(estado)
        .into_iter()
        .filter(|z| libera(z))
        .map(|z| z.nome.clone())
        .collect();
    let casa = crate::modulos::saude::exposicao::zona_de_casa(estado).is_some_and(|z| libera(z));
    let senha = if estado.ssh.tem_chave {
        ""
    } else {
        " Você não tem chave SSH cadastrada: o servidor deve aceitar SENHA, que pode ser adivinhada (só o administrador confirma na configuração)."
    };
    if !internet.is_empty() {
        Risco {
            // Sem chave (senha provável) e com a internet chegando: crítico, como nas outras telas
            nivel: if estado.ssh.tem_chave { Nivel::Alto } else { Nivel::Critico },
            texto: format!(
                "O firewall deixa a INTERNET chegar no SSH (zona {}): qualquer pessoa de fora poderá tentar entrar no terminal deste PC. Use antes \"Só para a rede de casa\".{senha}",
                internet.join(", ")
            ),
        }
    } else if casa {
        Risco {
            nivel: Nivel::Medio,
            texto: format!("Só aparelhos da rede de casa alcançam o SSH. Da internet, não entra.{senha}"),
        }
    } else {
        Risco {
            nivel: Nivel::Baixo,
            texto: "O SSH liga, mas o firewall não deixa ninguém chegar nele. Para usar da rede de casa, aplique \"Só para a rede de casa\".".into(),
        }
    }
}

// O risco de permitir ou bloquear um dispositivo USB
fn risco_usb(estado: &Estado, id: u32, para: crate::modulos::usb::modelo::Politica, permanente: bool) -> Risco {
    use crate::modulos::usb::modelo::Politica;
    let r = |nivel, texto: String| Risco { nivel, texto };
    let Some(d) = estado.usb.dispositivo(id) else {
        return r(Nivel::Baixo, "O dispositivo não está mais ligado.".into());
    };
    let tipo = d.tipo();
    match para {
        Politica::Permitir if d.hid() && d.armazenamento() => r(
            Nivel::Critico,
            format!("Este dispositivo diz ser {tipo} ao mesmo tempo. Pendrive que se apresenta como TECLADO é o golpe \"BadUSB\": ele pode digitar comandos sozinho. Só permita se você sabe exatamente o que é."),
        ),
        Politica::Permitir if d.entrada_confiavel() && d.na_lista => r(
            Nivel::Baixo,
            format!("Volta a liberar um {tipo} que já está na sua lista de permitidos."),
        ),
        Politica::Permitir if d.hid() => r(
            Nivel::Alto,
            format!("Um {tipo} novo pode digitar e clicar neste PC. Se você não acabou de ligar um teclado ou mouse, NÃO permita: pode ser um dispositivo de ataque."),
        ),
        Politica::Permitir if d.rede() => r(
            Nivel::Alto,
            "Uma placa de rede USB nova pode criar um caminho de rede que não passa pelas suas regras.".into(),
        ),
        Politica::Permitir if d.armazenamento() => r(
            if permanente { Nivel::Medio } else { Nivel::Baixo },
            format!("O sistema vai montar este {tipo}. {}", if permanente { "Ficando na lista, ele entra sozinho sempre que for ligado." } else { "Vale só até desconectar." }),
        ),
        Politica::Permitir => r(Nivel::Baixo, format!("Libera um {tipo}.")),
        _ if d.entrada_confiavel() && d.politica == Politica::Permitir => r(
            Nivel::Critico,
            format!("Você vai bloquear um {tipo} EM USO. Se for o que você está usando, ele para de funcionar. Por segurança, o bloqueio se desfaz sozinho em 60 segundos, a não ser que você clique em \"Manter bloqueado\" usando outro teclado ou mouse. Último recurso para voltar (num terminal, pede senha): sudo usbguard allow-device {id}"),
        ),
        _ => r(Nivel::Baixo, format!("O {tipo} deixa de funcionar até ser permitido de novo.")),
    }
}

// Serviços e portas da zona que abrem algo de verdade (sem DHCPv6/mDNS)
fn itens_expostos(z: &crate::modulos::firewall::modelo::Zona) -> Vec<String> {
    let mut v: Vec<String> = z
        .runtime
        .servicos
        .iter()
        .filter(|s| !explicar_servico(s).1)
        .cloned()
        .collect();
    v.extend(z.runtime.portas.iter().map(|p| p.texto()));
    v
}

// Tudo que a zona libera
fn itens_todos(z: &crate::modulos::firewall::modelo::Zona) -> Vec<String> {
    let mut v = z.runtime.servicos.clone();
    v.extend(z.runtime.portas.iter().map(|p| p.texto()));
    v
}

// O pior risco de um lote (e todos os textos)
pub fn risco_do_lote(estado: &Estado, lote: &[Mudanca]) -> (Nivel, Vec<Risco>) {
    // Cada passo é avaliado sobre o estado que os passos anteriores deixam
    let mut falso = crate::modulos::firewall::falso::FirewallFalso::exemplo();
    falso.estado = estado.clone();
    let mut riscos = Vec::new();
    for m in lote {
        riscos.push(risco(&falso.estado, m));
        use crate::modulos::firewall::porta::Firewall;
        let _ = falso.aplicar(m);
    }
    let pior = riscos.iter().map(|r| r.nivel).min().unwrap_or(Nivel::Baixo);
    (pior, riscos)
}
// #endregion

// A primeira letra em maiúscula
fn primeira_maiuscula(texto: &str) -> String {
    let mut c = texto.chars();
    c.next().map(|p| p.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}
