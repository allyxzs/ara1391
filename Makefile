.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1391 demo
serve: build
	./bin/ara1391 serve
grafico: build
	./bin/ara1391 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	trap 'rm -f .grafico-check.svg' EXIT; ./bin/ara1391 grafico .grafico-check.svg && diff assets/grafico.svg .grafico-check.svg
	./bin/ara1391 demo > /dev/null
	./bin/ara1391 guide exemplo/cenarios.json > /dev/null
clean:
	cargo clean
