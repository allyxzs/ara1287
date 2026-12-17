.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1287 demo
serve: build
	./bin/ara1287 serve
grafico: build
	./bin/ara1287 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1287 grafico "$${TMPDIR:-/tmp}/ara1287-grafico-check.svg"
	diff assets/grafico.svg "$${TMPDIR:-/tmp}/ara1287-grafico-check.svg"
	./bin/ara1287 demo > /dev/null
	./bin/ara1287 panel exemplo/projetos.json > /dev/null
clean:
	cargo clean
