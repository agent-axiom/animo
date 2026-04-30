set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

test:
    cargo test --workspace

coverage:
    cargo llvm-cov --workspace --lcov --output-path lcov.info

run:
    ANIMO_CONFIG=config/animo.local.toml cargo run -p animo

docker:
    docker compose up --build

setup-models:
    ./scripts/fetch-models.sh

verify-models:
    ./scripts/verify-models.sh
