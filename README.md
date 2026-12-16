<p align="center"><img src="assets/demo.gif" alt="ARA 143 Filosofia para Todos em ação: a pergunta-herói trocando entre áreas" width="820"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 143" width="110"></p>

<h1 align="center">ARA 143 · Filosofia para Todos</h1>

<p align="center"><b>Grandes perguntas e argumentação clara.</b><br>
Seis perguntas que movem a filosofia — e um montador de argumentos que
aponta falácias nas suas premissas antes de você publicar o textão.
Tudo offline, na sua máquina.</p>

<p align="center"><img src="assets/print.png" alt="Print da página preta minimalista com a pergunta-herói e brilho roxo" width="820"></p>

## O que ele faz

- **Seis grandes perguntas** em seis áreas (Ética, Metafísica,
  Epistemologia, Existencialismo, Filosofia da mente e Filosofia
  política), cada uma com um gancho e quem já pensou nisso.
- **Montador de argumentos**: escreva premissas (uma por linha) e a
  conclusão; o analisador devolve pontuação 0–100, veredito e
  observações de estrutura.
- **Detector de falácias** por padrões de linguagem: ad hominem,
  apelo à autoridade, apelo à popularidade, falso dilema,
  generalização apressada, espantalho, causa falsa e argumento
  circular — cada uma com explicação e sugestão de revisão.
- **CLI + API JSON** locais, sem conta, sem nuvem, sem telemetria.

> O detector aponta **suspeitas** para você revisar; ele não decreta
> quem tem razão. Filosofia continua sendo trabalho seu.

## Demonstração

Saída real de `./bin/ara143 demo` (determinística, offline):

```text
ARA 143 · Filosofia para Todos — demonstração (2026-12-16)
6 grandes perguntas em 6 áreas

  [Ética] O que é justiça?
  [Metafísica] Temos livre-arbítrio?
  [Epistemologia] O que posso saber de verdade?
  [Existencialismo] A vida tem um sentido dado ou a gente inventa?
  [Filosofia da mente] O que é a mente?
  [Filosofia política] Como devemos viver juntos?

Argumento bem construído: 100 pontos — argumento bem construído
Argumento fraco: 46 pontos — argumento frágil (3 falácias: Ad hominem, Apelo à popularidade, Falso dilema)
```

E de `./bin/ara143 analisar exemplo/argumento.json`:

```text
P1: Todo mundo sabe que esse político é um idiota
P2: Ou você está comigo ou está contra o país
∴ Logo, meu candidato é a única opção

Pontuação: 46/100 — argumento frágil
Falácias detectadas:
  • Ad hominem — Ataca a pessoa em vez de responder ao argumento dela.
    → Troque o ataque por uma resposta à ideia: onde ela falha?
  • Apelo à popularidade — Muita gente acreditar não torna uma ideia verdadeira.
    → Mostre por que a ideia se sustenta, independentemente de quantos a seguem.
  • Falso dilema — Reduz o debate a duas opções quando há alternativas no meio.
    → Liste uma terceira possibilidade e veja se o argumento sobrevive.
```

<p align="center"><img src="assets/grafico.svg" alt="Pontuação de argumentos de exemplo, gerada pelo próprio código" width="820"></p>

## Como rodar

Requer Rust (cargo). Zero crates externas.

```sh
./bin/ara143 demo                            # demonstração
./bin/ara143 analisar exemplo/argumento.json # analisa um argumento
./bin/ara143 grafico assets/grafico.svg      # regenera o gráfico
./bin/ara143 serve                           # http://127.0.0.1:1430/
make check                                   # testes + gráfico byte a byte
```

A entrada é `{"premissas": ["...", "..."], "conclusao": "..."}`.

## API local (127.0.0.1:1430)

| Rota | Descrição |
| --- | --- |
| `GET /` | página da pergunta-herói e do montador |
| `GET /api/health` | `{"ok":true,"agente":"ara143","porta":1430}` |
| `GET /api/demo` | demonstração em JSON |
| `GET /api/perguntas` | as seis grandes perguntas |
| `POST /api/analisar` | análise de `{premissas, conclusao}` |

## Testes

```sh
cargo test   # 11 testes: núcleo, falácias, JSON, gráfico e servidor ao vivo
```

## Privacidade

Servidor só em `127.0.0.1`, sem rede externa, sem CDN, sem telemetria.
Nenhum dado sai desta máquina.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
