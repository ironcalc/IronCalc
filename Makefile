.PHONY: lint
lint:
	cargo fmt -- --check
	@v=$$(cargo pkgid -p ironcalc | sed 's/.*[#@]//'); \
	grep -qF 'ironcalc = { git = "https://github.com/ironcalc/IronCalc", tag = "v'"$$v"'" }' README.md || \
	{ echo "README.md: ironcalc dependency example must use tag v$$v"; exit 1; }
	@v=$$(cargo pkgid -p ironcalc | sed 's/.*[#@]//'); \
	bad=$$(grep -n 'path = .*version = ' base/Cargo.toml xlsx/Cargo.toml bindings/*/Cargo.toml | grep -vF 'version = "'"$$v"'"'); \
	[ -z "$$bad" ] || { echo "Dependencies between IronCalc crates must use version \"$$v\":"; echo "$$bad"; exit 1; }
	cargo clippy --all-targets --all-features -- -W clippy::unwrap_used -W clippy::expect_used -W clippy::panic -D warnings
	cd webapp/IronCalc/ && npm install && npm run check
	cd webapp/app.ironcalc.com/frontend/ && npm install && npm run check
	cd webapp/embed.ironcalc.com/ && npm install && npm run check
	cd docs/docs.ironcalc.com/ && npm install && npm run build

.PHONY: format
format:
	cargo fmt

.PHONY: test-language-bin
test-language-bin:
	cd generate_language && cargo build -q && cargo run -q
	diff generate_language/language.bin base/src/language/language.bin
	rm generate_language/language.bin
	@echo "language.bin is up to date"

.PHONY: test-rust
test-rust:
	cargo test
	make remove-artifacts

.PHONY: test-js
test-js:
	# The nodejs test builds live in their own out-dirs, so the second `make`
	# only rebuilds the web pkgs when sources changed (hash-stamp skip).
	cd bindings/wasm/ && make tests && make
	# Type checks need the built wasm pkg (and the built workbook for the apps),
	# so they live here rather than in `lint`.
	cd webapp/IronCalc/ && npm install && npm run typecheck && npm run test && npm run build
	cd webapp/app.ironcalc.com/frontend/ && npm install && npm run typecheck
	cd webapp/embed.ironcalc.com/ && npm install && npm run typecheck

.PHONY: test-nodejs
test-nodejs:
	cd bindings/nodejs/ && pnpm install && pnpm run build && pnpm run test

.PHONY: test-python
test-python:
	cd bindings/python && ./run_tests.sh && ./run_examples.sh

.PHONY: tests
tests: lint test-rust test-js test-python test-nodejs test-language-bin

.PHONY: remove-artifacts
remove-artifacts:
	rm -f xlsx/hello-calc.xlsx
	rm -f xlsx/hello-styles.xlsx
	rm -f xlsx/widths-and-heights.xlsx

.PHONY: clean
clean: remove-artifacts
	cargo clean
	rm -r -f base/target
	rm -r -f xlsx/target
	rm -r -f bindings/python/target
	rm -r -f bindings/wasm/targets
	rm -f cargo-test-*
	rm -f base/cargo-test-*
	rm -f xlsx/cargo-test-*

.PHONY: coverage
coverage:
	CARGO_INCREMENTAL=0 RUSTFLAGS='-C instrument-coverage' LLVM_PROFILE_FILE='cargo-test-%p-%m.profraw' cargo test
	grcov . --binary-path ./target/debug/deps/ -s . -t html --branch --ignore-not-existing --ignore '../*' --ignore "/*" -o target/coverage/html

.PHONY: docs
docs:
	cargo doc --no-deps -p ironcalc -p ironcalc_base
