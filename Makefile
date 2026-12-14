# ARA 469 — Alicerce

.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara469 demo

serve: build
	./bin/ara469 serve

grafico: build
	./bin/ara469 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara469 grafico /tmp/grafico-469.svg
	diff assets/grafico.svg /tmp/grafico-469.svg

clean:
	cargo clean
