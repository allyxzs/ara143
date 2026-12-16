//! Núcleo do ARA 143 Filosofia para Todos: grandes perguntas e um
//! analisador de argumentos (premissas → conclusão) com detecção de
//! falácias informais por padrões de linguagem. É uma ferramenta de
//! estudo: aponta suspeitas para você revisar, não decreta verdades.

pub const VERSAO: &str = "1.0.0";
pub const PORTA_PADRAO: u16 = 1430;

#[derive(Debug, Clone)]
pub struct Pergunta {
    pub texto: &'static str,
    pub area: &'static str,
    pub pensadores: &'static str,
    pub gancho: &'static str,
}

pub const PERGUNTAS: &[Pergunta] = &[
    Pergunta {
        texto: "O que é justiça?",
        area: "Ética",
        pensadores: "Platão, Aristóteles, Rawls",
        gancho: "Dar a cada um o que merece — mas quem decide o merecimento?",
    },
    Pergunta {
        texto: "Temos livre-arbítrio?",
        area: "Metafísica",
        pensadores: "Descartes, Spinoza, Sartre",
        gancho: "Se tudo tem causa, onde entra a escolha? Se não tem, é liberdade ou acaso?",
    },
    Pergunta {
        texto: "O que posso saber de verdade?",
        area: "Epistemologia",
        pensadores: "Descartes, Hume, Kant",
        gancho: "Descartes duvidou de tudo e achou uma certeza: penso, logo existo.",
    },
    Pergunta {
        texto: "A vida tem um sentido dado ou a gente inventa?",
        area: "Existencialismo",
        pensadores: "Nietzsche, Sartre, Beauvoir",
        gancho: "Sartre: a existência precede a essência — primeiro existimos, depois nos definimos.",
    },
    Pergunta {
        texto: "O que é a mente?",
        area: "Filosofia da mente",
        pensadores: "Descartes, Ryle, Chalmers",
        gancho: "Por que processos no cérebro vêm acompanhados de experiência subjetiva?",
    },
    Pergunta {
        texto: "Como devemos viver juntos?",
        area: "Filosofia política",
        pensadores: "Aristóteles, Hobbes, Rousseau",
        gancho: "Do contrato social à democracia: o que legitima o poder de uns sobre outros?",
    },
];

#[derive(Debug, Clone, PartialEq)]
pub struct Falacia {
    pub tipo: &'static str,
    pub trecho: String,
    pub explicacao: &'static str,
    pub sugestao: &'static str,
}

#[derive(Debug, Clone)]
pub struct Analise {
    pub premissas: Vec<String>,
    pub conclusao: String,
    pub falacias: Vec<Falacia>,
    pub pontuacao: i32,
    pub veredito: &'static str,
    pub observacoes: Vec<String>,
}

/// Minúsculas sem acentos, para casar padrões em português.
pub fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c.to_lowercase().next().unwrap_or(c) {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'û' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

struct Regra {
    tipo: &'static str,
    padroes: &'static [&'static str],
    explicacao: &'static str,
    sugestao: &'static str,
}

const REGRAS: &[Regra] = &[
    Regra {
        tipo: "Ad hominem",
        padroes: &["idiota", "burro", "incompetente", "hipocrita", "nao sabe nada"],
        explicacao: "Ataca a pessoa em vez de responder ao argumento dela.",
        sugestao: "Troque o ataque por uma resposta à ideia: onde ela falha?",
    },
    Regra {
        tipo: "Apelo à autoridade",
        padroes: &["especialista disse", "famoso disse", "cientista famoso", "porque o doutor falou"],
        explicacao: "Usa o prestígio de alguém como prova, sem mostrar as razões.",
        sugestao: "Cite as evidências que a autoridade apresentou, não só o nome.",
    },
    Regra {
        tipo: "Apelo à popularidade",
        padroes: &["todo mundo faz", "todo mundo sabe", "a maioria acredita", "milhoes de pessoas"],
        explicacao: "Muita gente acreditar não torna uma ideia verdadeira.",
        sugestao: "Mostre por que a ideia se sustenta, independentemente de quantos a seguem.",
    },
    Regra {
        tipo: "Falso dilema",
        padroes: &["so existem duas", "apenas duas opcoes", "ou voce esta comigo", "ou isso ou aquilo"],
        explicacao: "Reduz o debate a duas opções quando há alternativas no meio.",
        sugestao: "Liste uma terceira possibilidade e veja se o argumento sobrevive.",
    },
    Regra {
        tipo: "Generalização apressada",
        padroes: &["todos os", "todas as", "sempre acontece", "nunca funciona", "ninguem consegue"],
        explicacao: "Conclui sobre todos a partir de poucos casos (ou de nenhum).",
        sugestao: "Troque 'todos/sempre/nunca' por quantidades e exemplos verificáveis.",
    },
    Regra {
        tipo: "Espantalho",
        padroes: &["quer dizer que voce quer", "entao voce acha que", "no fundo voce quer"],
        explicacao: "Reformula a posição do outro de um jeito mais fraco e ataca a caricatura.",
        sugestao: "Resuma a posição alheia do jeito que o próprio autor aceitaria.",
    },
    Regra {
        tipo: "Causa falsa",
        padroes: &["logo foi por causa", "depois que isso aconteceu", "foi so comecar que"],
        explicacao: "Só porque uma coisa veio depois da outra, não significa que a causou.",
        sugestao: "Procure o mecanismo: como A produziria B? Há outra explicação?",
    },
];

fn palavras(texto: &str) -> Vec<String> {
    normalizar(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.len() > 2)
        .map(|p| p.to_string())
        .collect()
}

/// Argumento circular: a conclusão apenas repete uma premissa.
fn eh_circular(premissas: &[String], conclusao: &str) -> Option<String> {
    let alvo = palavras(conclusao);
    if alvo.len() < 3 {
        return None;
    }
    for premissa in premissas {
        let base = palavras(premissa);
        let comuns = alvo.iter().filter(|p| base.contains(p)).count();
        if comuns * 100 / alvo.len() >= 80 {
            return Some(premissa.clone());
        }
    }
    None
}

pub fn analisar(premissas: Vec<String>, conclusao: String) -> Result<Analise, String> {
    let premissas: Vec<String> = premissas
        .into_iter()
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    let conclusao = conclusao.trim().to_string();
    if premissas.is_empty() {
        return Err("informe ao menos uma premissa".to_string());
    }
    if conclusao.is_empty() {
        return Err("informe a conclusão".to_string());
    }

    let mut falacias = Vec::new();
    let textos: Vec<&String> = premissas.iter().chain(std::iter::once(&conclusao)).collect();
    for regra in REGRAS {
        for texto in &textos {
            let norm = normalizar(texto);
            if regra.padroes.iter().any(|p| norm.contains(p)) {
                falacias.push(Falacia {
                    tipo: regra.tipo,
                    trecho: (*texto).clone(),
                    explicacao: regra.explicacao,
                    sugestao: regra.sugestao,
                });
                break;
            }
        }
    }
    if let Some(trecho) = eh_circular(&premissas, &conclusao) {
        falacias.push(Falacia {
            tipo: "Argumento circular",
            trecho,
            explicacao: "A conclusão já estava assumida numa premissa: o argumento gira em círculo.",
            sugestao: "Traga uma razão independente, que não pressuponha o que quer provar.",
        });
    }

    let mut observacoes = Vec::new();
    let mut pontuacao = 100 - 18 * falacias.len() as i32;
    if premissas.len() < 2 {
        pontuacao -= 10;
        observacoes.push(
            "Uma premissa só: argumentos fortes costumam apoiar a conclusão em mais de uma razão."
                .to_string(),
        );
    }
    if palavras(&conclusao).len() < 3 {
        pontuacao -= 10;
        observacoes.push("Conclusão muito curta: diga exatamente o que você quer concluir.".to_string());
    }
    let tem_conectivo = textos.iter().any(|t| {
        let n = normalizar(t);
        ["portanto", "logo", "porque", "pois", "assim"].iter().any(|c| n.contains(c))
    });
    if tem_conectivo {
        observacoes.push("Há conectivos de raciocínio (portanto/porque/logo): bom sinal de estrutura.".to_string());
    }
    if falacias.is_empty() {
        observacoes.push("Nenhuma falácia conhecida detectada pelos padrões — revise mesmo assim.".to_string());
    }
    pontuacao = pontuacao.clamp(0, 100);
    let veredito = match pontuacao {
        85..=100 => "argumento bem construído",
        60..=84 => "argumento razoável, com pontos a revisar",
        35..=59 => "argumento frágil",
        _ => "argumento muito frágil — reconstrua as premissas",
    };

    Ok(Analise { premissas, conclusao, falacias, pontuacao, veredito, observacoes })
}

pub fn perguntas_por_area(area: &str) -> Vec<&'static Pergunta> {
    let alvo = normalizar(area);
    PERGUNTAS.iter().filter(|p| normalizar(p.area) == alvo).collect()
}

pub fn argumento_bom() -> (Vec<String>, String) {
    (
        vec![
            "Livros baratos espalham ideias porque mais gente consegue lê-los".to_string(),
            "A imprensa de tipos móveis barateou os livros na Europa do século XV".to_string(),
        ],
        "Portanto, a imprensa ajudou a espalhar ideias na Europa".to_string(),
    )
}

pub fn argumento_fraco() -> (Vec<String>, String) {
    (
        vec![
            "Todo mundo sabe que esse político é um idiota".to_string(),
            "Ou você está comigo ou está contra o país".to_string(),
        ],
        "Logo, meu candidato é a única opção".to_string(),
    )
}

pub fn relatorio_demo() -> String {
    let (p1, c1) = argumento_bom();
    let bom = analisar(p1, c1).unwrap();
    let (p2, c2) = argumento_fraco();
    let fraco = analisar(p2, c2).unwrap();
    let mut s = String::new();
    s.push_str("ARA 143 · Filosofia para Todos — demonstração (2026-12-16)\n");
    s.push_str(&format!("{} grandes perguntas em {} áreas\n\n", PERGUNTAS.len(), 6));
    for p in PERGUNTAS {
        s.push_str(&format!("  [{}] {}\n", p.area, p.texto));
    }
    s.push_str(&format!(
        "\nArgumento bem construído: {} pontos — {}\n",
        bom.pontuacao, bom.veredito
    ));
    s.push_str(&format!(
        "Argumento fraco: {} pontos — {} ({} falácias: {})\n",
        fraco.pontuacao,
        fraco.veredito,
        fraco.falacias.len(),
        fraco.falacias.iter().map(|f| f.tipo).collect::<Vec<_>>().join(", ")
    ));
    s
}
