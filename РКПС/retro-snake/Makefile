CARGO ?= cargo
PYTHON ?= python3
NODE ?= node

.PHONY: test mac web web-test serve android

test:
	$(CARGO) test --locked

mac:
	$(CARGO) run --locked --release --bin snake

web:
	$(CARGO) build --locked --release --lib --target wasm32-unknown-unknown
	cp target/wasm32-unknown-unknown/release/retro_snake.wasm web/retro_snake.wasm

web-test: web
	$(NODE) web/smoke.mjs

serve: web
	$(PYTHON) -m http.server 8000 --bind 127.0.0.1 --directory web

android:
	sh scripts/build-android.sh
