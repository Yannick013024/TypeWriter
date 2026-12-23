# Tasks for TypeWriter. Run `just` for the list.

export PATH := home_directory() / ".pub-cache/bin:" + home_directory() / ".cargo/bin:" + env("PATH")

pack_tests := "packs/typewriter-chicago/tests"

_default:
    @just --list --unsorted

# Install the tools and packages the project needs
setup:
    dart pub global activate fvm 4.3.3
    fvm install --skip-pub-get
    rustup toolchain install
    cargo install --locked cargo-nextest@0.9.154
    cargo install --locked cargo-expand@1.0.130
    cargo install --locked flutter_rust_bridge_codegen@2.13.0
    typst --version | grep --quiet "^typst 0.15.1" || cargo install --locked typst-cli@0.15.1
    cd core && cargo fetch --locked
    cd {{ pack_tests }} && cargo fetch --locked
    cd app && fvm flutter pub get --enforce-lockfile

# Regenerate the Rust-Dart bindings
gen:
    cd app && fvm exec flutter_rust_bridge_codegen generate
    cd core && cargo fmt

# Run the app on this computer
run:
    cd app && fvm flutter run -d {{ os() }}

# Run the Rust and Flutter tests
test: test-core test-app

test-core:
    cd core && cargo nextest run --locked

test-app:
    cd app && fvm flutter test

# Start the real app and test it
e2e:
    cd app && fvm flutter test integration_test -d {{ os() }}

# Test the TypeWriter Chicago pack with the Typst CLI
pack-test:
    cd {{ pack_tests }} && cargo nextest run --locked

# Check formatting, code, bindings and forbidden names
lint: check-names check-results
    cd core && cargo fmt --check
    cd core && cargo clippy --locked --all-targets -- -D warnings
    cd {{ pack_tests }} && cargo fmt --check
    cd {{ pack_tests }} && cargo clippy --locked --all-targets -- -D warnings
    cd app && fvm dart format --output none --set-exit-if-changed .
    cd app && fvm flutter analyze
    scripts/check-bindings.sh

check-names:
    scripts/tests/check-names.test.sh
    scripts/check-names.sh

check-results:
    scripts/tests/check-results.test.sh

# Run every check that this computer can run
ci: lint test pack-test e2e
