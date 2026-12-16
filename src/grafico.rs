//! Gráfico SVG determinístico: pontuação de quatro argumentos de
//! exemplo analisados pelo próprio núcleo (do bem construído ao frágil).

use crate::nucleo::analisar;

fn exemplos() -> Vec<(&'static str, i32, usize)> {
    let casos: Vec<(&str, Vec<&str>, &str)> = vec![
        (
            "Imprensa e ideias",
            vec![
                "Livros baratos espalham ideias porque mais gente consegue lê-los",
                "A imprensa de tipos móveis barateou os livros na Europa do século XV",
            ],
            "Portanto, a imprensa ajudou a espalhar ideias na Europa",
        ),
        (
            "Estudar com espaçamento",
            vec![
                "Revisar em intervalos crescentes fixa a memória melhor que reler tudo na véspera",
                "Testes de recuperação fortalecem a lembrança de longo prazo",
            ],
            "Logo, vale revisar um pouco por dia em vez de virar a noite",
        ),
        (
            "Apelo à maioria",
            vec!["A maioria acredita que esse remédio caseiro funciona"],
            "Portanto, esse remédio caseiro funciona",
        ),
        (
            "Ataque e dilema",
            vec![
                "Todo mundo sabe que esse político é um idiota",
                "Ou você está comigo ou está contra o país",
            ],
            "Logo, meu candidato é a única opção",
        ),
    ];
    casos
        .into_iter()
        .map(|(nome, premissas, conclusao)| {
            let a = analisar(
                premissas.iter().map(|s| s.to_string()).collect(),
                conclusao.to_string(),
            )
            .unwrap();
            (nome, a.pontuacao, a.falacias.len())
        })
        .collect()
}

pub fn gerar_grafico() -> String {
    let dados = exemplos();
    let (largura, altura, base, topo) = (880, 460, 380, 90);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\">\n"
    );
    s.push_str(&format!(
        "  <rect width=\"{largura}\" height=\"{altura}\" rx=\"24\" fill=\"#0a0a0f\"/>\n"
    ));
    s.push_str("  <text x=\"48\" y=\"48\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#f5f3ff\">Pontuação de argumentos de exemplo</text>\n");
    s.push_str("  <text x=\"48\" y=\"74\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#a78bfa\">0–100 · cada falácia desconta 18 · ARA 143 Filosofia para Todos</text>\n");
    s.push_str(&format!(
        "  <line x1=\"48\" y1=\"{base}\" x2=\"{}\" y2=\"{base}\" stroke=\"#3b2d5c\" stroke-width=\"2\"/>\n",
        largura - 40
    ));
    let cores = ["#a78bfa", "#8b5cf6", "#f59e0b", "#ef4444"];
    for (i, (nome, pontos, falacias)) in dados.iter().enumerate() {
        let h = (base - topo) * pontos / 100;
        let x = 90 + i * 195;
        s.push_str(&format!(
            "  <rect x=\"{x}\" y=\"{}\" width=\"130\" height=\"{h}\" rx=\"12\" fill=\"{}\"/>\n",
            base - h,
            cores[i]
        ));
        s.push_str(&format!(
            "  <text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#f5f3ff\">{pontos}</text>\n",
            x + 65,
            base - h - 14
        ));
        s.push_str(&format!(
            "  <text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#ddd6fe\">{nome}</text>\n",
            x + 65,
            base + 30
        ));
        s.push_str(&format!(
            "  <text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"12.5\" fill=\"#8b7bb8\">{} falácia(s)</text>\n",
            x + 65,
            base + 52,
            falacias
        ));
    }
    s.push_str("</svg>\n");
    s
}
