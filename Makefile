# ARA 143 — Filosofia para Todos
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara143 demo

serve: build
	./bin/ara143 serve

grafico: build
	./bin/ara143 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara143 grafico /tmp/ara143-grafico-check.svg
	diff assets/grafico.svg /tmp/ara143-grafico-check.svg
	./bin/ara143 demo > /dev/null
	./bin/ara143 analisar exemplo/argumento.json > /dev/null

clean:
	cargo clean
