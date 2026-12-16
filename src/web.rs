//! Página e servidor HTTP local do ARA 143 (TcpListener, std apenas).
//! Visual: preto minimalista, grade sutil, pílulas com brilho roxo e
//! a pergunta-herói enorme; montar o argumento é a interação central.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::json::{analisar_entrada, aspas};
use crate::nucleo::{analisar, argumento_bom, argumento_fraco, Analise, PERGUNTAS, PORTA_PADRAO};

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 143 · Filosofia para Todos</title>
<style>
  * { box-sizing: border-box; margin: 0; }
  body { font-family: system-ui, sans-serif; color: #f5f3ff; min-height: 100vh;
    padding: 30px clamp(16px, 5vw, 64px) 56px;
    background:
      radial-gradient(800px 420px at 85% -10%, rgba(139,92,246,.28) 0%, transparent 60%),
      linear-gradient(rgba(167,139,250,.055) 1px, transparent 1px),
      linear-gradient(90deg, rgba(167,139,250,.055) 1px, transparent 1px),
      #07070b;
    background-size: auto, 44px 44px, 44px 44px, auto; }
  header { display: flex; justify-content: space-between; align-items: center;
    flex-wrap: wrap; gap: 14px; }
  .marca { display: flex; gap: 14px; align-items: center; }
  .num { font-size: 40px; font-weight: 800; color: #a78bfa;
    text-shadow: 0 0 26px rgba(167,139,250,.7); }
  h1 { font-size: 22px; letter-spacing: .3px; }
  .sub { color: #9d8fc7; font-size: 13.5px; }
  .pilulas { display: flex; gap: 8px; flex-wrap: wrap; }
  .pilula { border: 1px solid rgba(167,139,250,.45); background: rgba(24,18,40,.65);
    color: #ddd6fe; padding: 8px 16px; border-radius: 999px; cursor: pointer; font-size: 13px; }
  .pilula.ativa { background: #8b5cf6; color: #fff; font-weight: 700;
    box-shadow: 0 0 22px rgba(139,92,246,.85); }
  .heroi { padding: clamp(36px, 7vh, 76px) 0 30px; max-width: 980px; }
  .heroi .area { color: #a78bfa; letter-spacing: 3px; text-transform: uppercase;
    font-size: 13px; margin-bottom: 16px; }
  .heroi .pergunta { font-family: Georgia, serif; font-weight: 700;
    font-size: clamp(42px, 7.5vw, 88px); line-height: 1.06; }
  .heroi .gancho { margin-top: 22px; color: #c4b5fd; font-size: 18px; line-height: 1.6;
    max-width: 720px; }
  .heroi .pensadores { margin-top: 12px; color: #7c6fa8; font-size: 14px; }
  .grade { display: grid; grid-template-columns: 1.15fr 1fr; gap: 20px; margin-top: 14px; }
  @media (max-width: 900px) { .grade { grid-template-columns: 1fr; } }
  .vidro { background: linear-gradient(160deg, rgba(38,28,64,.55), rgba(12,10,22,.7));
    border: 1px solid rgba(167,139,250,.28); border-radius: 24px; padding: 24px;
    backdrop-filter: blur(14px); box-shadow: 0 18px 40px rgba(0,0,0,.45); }
  .vidro h2 { font-size: 15px; letter-spacing: 2px; text-transform: uppercase;
    color: #a78bfa; margin-bottom: 14px; }
  label { display: block; font-size: 13px; color: #9d8fc7; margin: 14px 0 6px; }
  textarea, input[type=text] { width: 100%; padding: 12px 14px; border-radius: 14px;
    border: 1px solid rgba(167,139,250,.35); background: rgba(7,7,11,.75);
    color: #f5f3ff; font: inherit; font-size: 15px; line-height: 1.55; }
  textarea { min-height: 104px; resize: vertical; }
  .seta { text-align: center; color: #8b5cf6; font-size: 26px; margin: 10px 0 0;
    text-shadow: 0 0 16px rgba(139,92,246,.8); }
  button.acao { margin-top: 18px; background: #8b5cf6; color: #fff; border: 0;
    padding: 13px 26px; border-radius: 999px; font-weight: 700; cursor: pointer;
    font-size: 15px; box-shadow: 0 0 22px rgba(139,92,246,.6); }
  .pontos { font-size: 76px; font-weight: 800; line-height: 1; }
  .veredito { color: #c4b5fd; font-size: 17px; margin: 8px 0 18px; }
  .falacia { border: 1px solid rgba(239,68,68,.45); background: rgba(60,12,16,.4);
    border-radius: 16px; padding: 14px 16px; margin-bottom: 12px; }
  .falacia b { color: #fca5a5; }
  .falacia p { color: #e7e2fb; font-size: 14.5px; line-height: 1.55; margin-top: 5px; }
  .falacia .trecho { color: #9d8fc7; font-style: italic; }
  .ok { border-color: rgba(52,211,153,.45); background: rgba(6,40,30,.4); }
  .ok b { color: #6ee7b7; }
  .obs { color: #9d8fc7; font-size: 14px; line-height: 1.6; margin-top: 10px; }
  footer { margin-top: 30px; color: #5d5185; font-size: 13px; }
</style>
</head>
<body>
<header>
  <div class="marca"><div class="num">143</div>
    <div><h1>Filosofia para Todos</h1>
    <div class="sub">Grandes perguntas e argumentação clara</div></div>
  </div>
  <nav class="pilulas" id="areas"></nav>
</header>

<section class="heroi">
  <div class="area" id="h-area">—</div>
  <div class="pergunta" id="h-pergunta">…</div>
  <p class="gancho" id="h-gancho"></p>
  <p class="pensadores" id="h-pensadores"></p>
</section>

<div class="grade">
  <section class="vidro">
    <h2>Monte seu argumento</h2>
    <label>Premissas (uma por linha)</label>
    <textarea id="in-premissas">Livros baratos espalham ideias porque mais gente consegue lê-los
A imprensa de tipos móveis barateou os livros na Europa do século XV</textarea>
    <div class="seta">↓ portanto ↓</div>
    <label>Conclusão</label>
    <input type="text" id="in-conclusao" value="Portanto, a imprensa ajudou a espalhar ideias na Europa">
    <button class="acao" id="btn-analisar">Analisar argumento</button>
  </section>
  <section class="vidro" id="resultado">
    <h2>Análise</h2>
    <div class="pontos" id="r-pontos">—</div>
    <div class="veredito" id="r-veredito">Monte um argumento e clique em analisar.</div>
    <div id="r-falacias"></div>
    <div class="obs" id="r-obs"></div>
  </section>
</div>
<footer>ARA 143 · roda só em 127.0.0.1:1430 · o detector aponta suspeitas de falácia para revisar — quem julga é você.</footer>

<script>
let perguntas = [];
const $ = (id) => document.getElementById(id);

function mostrar(p) {
  $("h-area").textContent = p.area;
  $("h-pergunta").textContent = p.texto;
  $("h-gancho").textContent = p.gancho;
  $("h-pensadores").textContent = "Quem pensou nisso: " + p.pensadores;
}

async function analisar() {
  const premissas = $("in-premissas").value.split("\n").map(s => s.trim()).filter(Boolean);
  const conclusao = $("in-conclusao").value.trim();
  const r = await fetch("/api/analisar", { method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ premissas, conclusao }) });
  const d = await r.json();
  if (d.erro) { $("r-veredito").textContent = d.erro; return; }
  $("r-pontos").textContent = d.pontuacao;
  $("r-pontos").style.color = d.pontuacao >= 85 ? "#a78bfa"
    : d.pontuacao >= 60 ? "#fbbf24" : "#f87171";
  $("r-veredito").textContent = d.veredito + " · " + d.falacias.length + " falácia(s) detectada(s)";
  $("r-falacias").innerHTML = d.falacias.length
    ? d.falacias.map(f => '<div class="falacia"><b>' + f.tipo + '</b>' +
        '<p class="trecho">“' + f.trecho + '”</p><p>' + f.explicacao +
        '</p><p>→ ' + f.sugestao + "</p></div>").join("")
    : '<div class="falacia ok"><b>Nenhuma falácia conhecida</b>' +
      "<p>Os padrões não acharam nada — a revisão final continua sendo sua.</p></div>";
  $("r-obs").innerHTML = d.observacoes.map(o => "• " + o).join("<br>");
}

async function iniciar() {
  const d = await (await fetch("/api/perguntas")).json();
  perguntas = d.perguntas;
  $("areas").innerHTML = perguntas.map((p, i) =>
    '<button class="pilula' + (i === 0 ? " ativa" : "") + '" data-i="' + i + '">' +
    p.area + "</button>").join("");
  document.querySelectorAll(".pilula").forEach(b => b.onclick = () => {
    document.querySelectorAll(".pilula").forEach(x => x.classList.remove("ativa"));
    b.classList.add("ativa");
    mostrar(perguntas[Number(b.dataset.i)]);
  });
  mostrar(perguntas[0]);
  $("btn-analisar").onclick = analisar;
  analisar();
}
iniciar();
</script>
</body>
</html>
"##;

pub fn analise_json(a: &Analise) -> String {
    let premissas = a
        .premissas
        .iter()
        .map(|p| aspas(p))
        .collect::<Vec<_>>()
        .join(",");
    let falacias = a
        .falacias
        .iter()
        .map(|f| {
            format!(
                "{{\"tipo\":{},\"trecho\":{},\"explicacao\":{},\"sugestao\":{}}}",
                aspas(f.tipo),
                aspas(&f.trecho),
                aspas(f.explicacao),
                aspas(f.sugestao)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let observacoes = a
        .observacoes
        .iter()
        .map(|o| aspas(o))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"premissas\":[{}],\"conclusao\":{},\"falacias\":[{}],\"pontuacao\":{},\"veredito\":{},\"observacoes\":[{}]}}",
        premissas,
        aspas(&a.conclusao),
        falacias,
        a.pontuacao,
        aspas(a.veredito),
        observacoes
    )
}

pub fn demo_json() -> String {
    let (p1, c1) = argumento_bom();
    let bom = analisar(p1, c1).unwrap();
    let (p2, c2) = argumento_fraco();
    let fraco = analisar(p2, c2).unwrap();
    format!(
        "{{\"agente\":\"ara143\",\"titulo\":\"Filosofia para Todos — demonstração\",\"data_referencia\":\"2026-12-16\",\"perguntas\":{},\"argumento_bom\":{},\"argumento_fraco\":{}}}",
        PERGUNTAS.len(),
        analise_json(&bom),
        analise_json(&fraco)
    )
}

pub fn perguntas_json() -> String {
    let itens = PERGUNTAS
        .iter()
        .map(|p| {
            format!(
                "{{\"texto\":{},\"area\":{},\"pensadores\":{},\"gancho\":{}}}",
                aspas(p.texto),
                aspas(p.area),
                aspas(p.pensadores),
                aspas(p.gancho)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("{{\"perguntas\":[{}]}}", itens)
}

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\ncontent-type: {tipo}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn atender(mut stream: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 4096];
    // lê cabeçalhos e corpo conforme content-length
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buffer.extend_from_slice(&pedaco[..n]);
                let texto = String::from_utf8_lossy(&buffer);
                if let Some(fim) = texto.find("\r\n\r\n") {
                    if tamanho_corpo == 0 {
                        for linha in texto[..fim].lines() {
                            let minuscula = linha.to_lowercase();
                            if let Some(v) = minuscula.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                    if buffer.len() >= fim + 4 + tamanho_corpo {
                        break;
                    }
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buffer).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/");

    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara143\",\"porta\":{PORTA_PADRAO}}}\n"),
        ),
        ("GET", "/api/demo") => responder(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &demo_json(),
        ),
        ("GET", "/api/perguntas") => responder(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &perguntas_json(),
        ),
        ("POST", "/api/analisar") => {
            let resultado = analisar_entrada(corpo)
                .and_then(|(premissas, conclusao)| analisar(premissas, conclusao));
            match resultado {
                Ok(a) => responder(
                    &mut stream,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &analise_json(&a),
                ),
                Err(e) => responder(
                    &mut stream,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", aspas(&e)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 143 Filosofia para Todos em http://127.0.0.1:{porta}/ (só local)");
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atender(stream));
        }
    }
    Ok(())
}
