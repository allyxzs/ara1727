.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1727 demo
serve: build
	./bin/ara1727 serve
grafico: build
	./bin/ara1727 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1727 grafico /tmp/ara1727-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1727-grafico-check.svg
	./bin/ara1727 demo > /dev/null
	./bin/ara1727 rotate exemplo/rotacao.json > /dev/null
clean:
	cargo clean
