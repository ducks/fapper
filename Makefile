ARM := --target thumbv7em-none-eabihf --features device --bin counter
SDK := target/api_symbols.csv
FW := 9e810dc399e027e48ce07751df72168abbb19065
SHA := 5c9505984a19be218c19400d43ab9c7056996d003e69809945d9db03e95c04bb

.PHONY: setup fmt lint test check build sim fap clean sdk
setup: sdk
	cargo fetch --locked

$(SDK):
	mkdir -p target
	curl -fsSL --retry 3 https://raw.githubusercontent.com/flipperdevices/flipperzero-firmware/$(FW)/targets/f7/api_symbols.csv -o $@.tmp
	echo "$(SHA)  $@.tmp" | sha256sum -c -
	mv $@.tmp $@

sdk: $(SDK)
	echo "$(SHA)  $(SDK)" | sha256sum -c -

fmt:
	cargo fmt --all

lint:
	cargo fmt --all -- --check
	cargo clippy --locked --all-targets --features hil -- -D warnings
	cargo clippy --locked --release $(ARM) -- -D warnings
	cargo clippy --locked --release $(ARM) --features metrics -- -D warnings
	cargo clippy --locked --release --target thumbv7em-none-eabihf --bin scoped --features scoped -- -D warnings

test:
	cargo test --locked --features hil
	cargo test --locked --lib --bin sim --features navigation

check: lint test fap
	python3 scripts/test_inspector.py
	cargo check --locked --release $(ARM)

build:
	cargo build --locked --release --bin sim

sim:
	cargo run --locked --bin sim -- $(ARGS)

fap: sdk
	cargo build --locked --release $(ARM)
	python3 scripts/check_fap.py target/thumbv7em-none-eabihf/release/counter $(SDK)
	cp target/thumbv7em-none-eabihf/release/counter target/fapper.fap

clean:
	cargo clean

.PHONY: probe
probe: sdk
	cargo build --locked --release $(ARM) --features native-probe --target-dir target/probe
	python3 scripts/check_fap.py target/probe/thumbv7em-none-eabihf/release/counter $(SDK)

.PHONY: hil device-info device-check install launch test-hardware benchmark-hardware
export DEVICE
export CYCLES
hil:
	cargo build --locked --features hil,navigation --bin hil

device-info device-check: hil
	timeout -k 2s 35s target/debug/hil $@

install launch test-hardware benchmark-hardware: hil fap
	timeout -k 2s 600s target/debug/hil $@

.PHONY: navigation viewport-comparison
navigation:
	cargo run --locked --features navigation --bin sim -- $(ARGS)

viewport-comparison: sdk
	cargo build --locked --release $(ARM) --features navigation --target-dir target/nav
	python3 scripts/check_fap.py target/nav/thumbv7em-none-eabihf/release/counter $(SDK)
	cargo build --locked --release --target thumbv7em-none-eabihf --features scoped --bin scoped --target-dir target/comparison
	python3 scripts/check_fap.py target/comparison/thumbv7em-none-eabihf/release/scoped $(SDK)

.PHONY: metrics
metrics: sdk
	cargo build --locked --release $(ARM) --features metrics --target-dir target/metrics
	python3 scripts/check_fap.py target/metrics/thumbv7em-none-eabihf/release/counter $(SDK)
	cp target/metrics/thumbv7em-none-eabihf/release/counter target/metrics.fap

.PHONY: parity-demo
parity-demo:
	FAPPER_SAVE_SYNTHETIC=1 cargo test --locked --features hil --bin hil

.PHONY: api73
api73:
	python3 scripts/api73/build.py
