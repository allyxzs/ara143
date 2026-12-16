//! CLI do ARA 143 Filosofia para Todos.
//!   bin/ara143 demo [--json]
//!   bin/ara143 analisar <argumento.json> [--json]
//!   bin/ara143 grafico [arquivo.svg]
//!   bin/ara143 serve [--porta 1430]
//!   bin/ara143 --version

use std::process::ExitCode;

use ara143::grafico::gerar_grafico;
use ara143::json::analisar_entrada;
use ara143::nucleo::{analisar, relatorio_demo, PORTA_PADRAO, VERSAO};
use ara143::web::{analise_json, demo_json, servir};

const AJUDA: &str = "ARA 143 · Filosofia para Todos
Grandes perguntas e argumentação clara, sem sair desta máquina.

Comandos:
  demo [--json]              demonstração determinística offline
  analisar <argumento.json>  premissas → conclusão, com falácias
                             {\"premissas\": [\"...\"], \"conclusao\": \"...\"}
  grafico [arquivo.svg]      pontuação de argumentos de exemplo
  serve [--porta 1430]       página + API em 127.0.0.1
  --version                  versão
";

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--version" | "-v" => {
            println!("ara143 {VERSAO}");
            Ok(())
        }
        "demo" => {
            if resto.iter().any(|a| a == "--json") {
                println!("{}", demo_json());
            } else {
                print!("{}", relatorio_demo());
            }
            Ok(())
        }
        "analisar" => {
            let arquivo = resto
                .iter()
                .find(|a| !a.starts_with("--"))
                .ok_or("uso: analisar <argumento.json>")?;
            let conteudo = std::fs::read_to_string(arquivo)
                .map_err(|e| format!("não consegui ler {arquivo}: {e}"))?;
            let (premissas, conclusao) = analisar_entrada(&conteudo)?;
            let a = analisar(premissas, conclusao)?;
            if resto.iter().any(|x| x == "--json") {
                println!("{}", analise_json(&a));
            } else {
                for (i, p) in a.premissas.iter().enumerate() {
                    println!("P{}: {}", i + 1, p);
                }
                println!("∴ {}", a.conclusao);
                println!("\nPontuação: {}/100 — {}", a.pontuacao, a.veredito);
                if a.falacias.is_empty() {
                    println!("Falácias detectadas: nenhuma");
                } else {
                    println!("Falácias detectadas:");
                    for f in &a.falacias {
                        println!("  • {} — {}", f.tipo, f.explicacao);
                        println!("    → {}", f.sugestao);
                    }
                }
                for o in &a.observacoes {
                    println!("  · {o}");
                }
            }
            Ok(())
        }
        "grafico" => {
            let svg = gerar_grafico();
            match resto.iter().find(|a| !a.starts_with("--")) {
                Some(destino) => std::fs::write(destino, svg)
                    .map_err(|e| format!("não consegui escrever {destino}: {e}")),
                None => {
                    print!("{svg}");
                    Ok(())
                }
            }
        }
        "serve" => {
            let porta = resto
                .iter()
                .position(|a| a == "--porta")
                .and_then(|i| resto.get(i + 1))
                .map(|v| v.parse::<u16>().map_err(|_| "porta inválida".to_string()))
                .transpose()?
                .unwrap_or(PORTA_PADRAO);
            servir(porta).map_err(|e| e.to_string())
        }
        "" => {
            print!("{AJUDA}");
            Ok(())
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
