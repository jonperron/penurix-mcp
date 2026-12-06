# Stdio MCP server image. Run with `docker run -i --rm penurix-mcp`.

FROM rust:1.94-slim AS builder
WORKDIR /build

# Compile dependencies against a stub main first, so editing src/ does not
# rebuild every dependency.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src \
    && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src

COPY src ./src
# The stub main is newer than the real one after COPY; force a rebuild.
RUN touch src/main.rs && cargo build --release --locked

FROM debian:trixie-slim
# reqwest's rustls verifier uses the system trust store.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --no-create-home penurix

COPY --from=builder /build/target/release/penurix-mcp /usr/local/bin/penurix-mcp

USER penurix
ENTRYPOINT ["/usr/local/bin/penurix-mcp"]
