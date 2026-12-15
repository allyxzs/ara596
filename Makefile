# ARA 596 — Filosofia & Reflexão
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara596 demo

serve: build
	./bin/ara596 serve

grafico: build
	./bin/ara596 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara596 biblioteca exemplo/biblioteca.json --tema ética
	./bin/ara596 grafico /tmp/grafico-596.svg
	diff assets/grafico.svg /tmp/grafico-596.svg

clean:
	cargo clean
