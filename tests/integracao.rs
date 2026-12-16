use ara143::grafico::gerar_grafico;
use ara143::json::{analisar_entrada, extrair_array_strings, extrair_string};
use ara143::nucleo::{
    analisar, argumento_bom, argumento_fraco, normalizar, perguntas_por_area,
    relatorio_demo, PERGUNTAS,
};
use ara143::web::{demo_json, perguntas_json, PAGINA};

fn v(itens: &[&str]) -> Vec<String> {
    itens.iter().map(|s| s.to_string()).collect()
}

#[test]
fn atlas_tem_seis_perguntas_com_gancho() {
    assert_eq!(PERGUNTAS.len(), 6);
    assert!(PERGUNTAS.iter().all(|p| !p.gancho.is_empty()));
    assert_eq!(perguntas_por_area("ética").len(), 1);
    assert_eq!(perguntas_por_area("astrologia").len(), 0);
}

#[test]
fn normalizar_remove_acentos() {
    assert_eq!(normalizar("Hipócrita ÇÃ"), "hipocrita ca");
}

#[test]
fn argumento_bom_pontua_alto_sem_falacias() {
    let (p, c) = argumento_bom();
    let a = analisar(p, c).unwrap();
    assert!(a.falacias.is_empty());
    assert_eq!(a.pontuacao, 100);
}

#[test]
fn argumento_fraco_acumula_falacias() {
    let (p, c) = argumento_fraco();
    let a = analisar(p, c).unwrap();
    let tipos: Vec<&str> = a.falacias.iter().map(|f| f.tipo).collect();
    assert!(tipos.contains(&"Ad hominem"), "{tipos:?}");
    assert!(tipos.contains(&"Falso dilema"), "{tipos:?}");
    assert!(a.pontuacao < 60);
}

#[test]
fn detecta_circular_e_popularidade() {
    let circular = analisar(
        v(&["Este livro é verdadeiro porque tudo que ele diz é verdade"]),
        "Este livro é verdadeiro".to_string(),
    )
    .unwrap();
    assert!(circular.falacias.iter().any(|f| f.tipo == "Argumento circular"));

    let maioria = analisar(
        v(&["A maioria acredita que funciona", "Há relatos de vizinhos"]),
        "Logo, funciona".to_string(),
    )
    .unwrap();
    assert!(maioria.falacias.iter().any(|f| f.tipo == "Apelo à popularidade"));
}

#[test]
fn detecta_autoridade_espantalho_e_causa_falsa() {
    let a = analisar(
        v(&[
            "Um cientista famoso disse que é assim",
            "Então você acha que devemos abolir tudo",
            "Depois que isso aconteceu, a cidade piorou",
        ]),
        "Portanto, tenho razão".to_string(),
    )
    .unwrap();
    let tipos: Vec<&str> = a.falacias.iter().map(|f| f.tipo).collect();
    assert!(tipos.contains(&"Apelo à autoridade"), "{tipos:?}");
    assert!(tipos.contains(&"Espantalho"), "{tipos:?}");
    assert!(tipos.contains(&"Causa falsa"), "{tipos:?}");
}

#[test]
fn rejeita_argumento_vazio() {
    assert!(analisar(vec![], "Logo, sim".to_string()).is_err());
    assert!(analisar(v(&["Uma premissa"]), "  ".to_string()).is_err());
}

#[test]
fn json_extrai_premissas_e_conclusao() {
    let entrada = r#"{"premissas": ["P1 com \"aspas\"", "P2"], "conclusao": "Logo, C"}"#;
    let (premissas, conclusao) = analisar_entrada(entrada).unwrap();
    assert_eq!(premissas, vec!["P1 com \"aspas\"", "P2"]);
    assert_eq!(conclusao, "Logo, C");
    assert_eq!(extrair_string(r#"{"a": "b"}"#, "a").unwrap(), "b");
    assert!(extrair_array_strings("{}", "premissas").is_none());
    assert!(analisar_entrada("{}").is_err());
}

#[test]
fn demo_e_grafico_sao_deterministicos() {
    assert_eq!(relatorio_demo(), relatorio_demo());
    assert_eq!(demo_json(), demo_json());
    assert_eq!(gerar_grafico(), gerar_grafico());
    assert!(gerar_grafico().contains("<svg"));
    assert!(perguntas_json().contains("O que é justiça?"));
}

#[test]
fn pagina_traz_pergunta_heroi_e_montador() {
    assert!(PAGINA.contains("Filosofia para Todos"));
    assert!(PAGINA.contains("Monte seu argumento"));
    assert!(PAGINA.contains("h-pergunta"));
}

#[test]
fn servidor_responde_health_demo_post_e_pagina() {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::process::{Child, Command};
    use std::time::Duration;

    struct Guarda(Child);
    impl Drop for Guarda {
        fn drop(&mut self) {
            let _ = self.0.kill();
        }
    }

    let porta = 14399;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara143"))
        .args(["serve", "--porta", &porta.to_string()])
        .spawn()
        .expect("subir servidor");
    let _guarda = Guarda(filho);

    let pedir = |requisicao: &str| -> String {
        for _ in 0..50 {
            if let Ok(mut s) = TcpStream::connect(("127.0.0.1", porta)) {
                s.write_all(requisicao.as_bytes()).unwrap();
                let mut resposta = String::new();
                s.read_to_string(&mut resposta).unwrap();
                return resposta;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("servidor não respondeu");
    };

    let health = pedir("GET /api/health HTTP/1.1\r\nhost: local\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara143\""), "{health}");
    assert!(health.contains("\"porta\":1430"), "{health}");

    let demo = pedir("GET /api/demo HTTP/1.1\r\nhost: local\r\n\r\n");
    assert!(demo.contains("argumento_fraco"), "{demo}");

    let corpo = r#"{"premissas":["A maioria acredita que funciona","Há relatos"],"conclusao":"Logo, funciona bem"}"#;
    let post = pedir(&format!(
        "POST /api/analisar HTTP/1.1\r\nhost: local\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    ));
    assert!(post.contains("Apelo à popularidade"), "{post}");

    let pagina = pedir("GET / HTTP/1.1\r\nhost: local\r\n\r\n");
    assert!(pagina.contains("Filosofia para Todos"), "página sem título");
}
