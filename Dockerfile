FROM rust:1.88-bookworm AS builder

WORKDIR /app
COPY . .

ARG CARGO_FEATURES=""
RUN if [ -n "$CARGO_FEATURES" ]; then \
      cargo build --release --locked --features "$CARGO_FEATURES"; \
    else \
      cargo build --release --locked; \
    fi

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/animo /usr/local/bin/animo

ENV ANIMO_SERVER_HOST=0.0.0.0
ENV ANIMO_SERVER_PORT=8080
ENV ANIMO_CONFIG=/etc/animo/animo.toml

EXPOSE 8080
CMD ["animo"]
