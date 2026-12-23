# Read the cargo-tarpaulin and cargo-deb versions from Cargo.lock, where they
# are dev-dependencies, so the tools in the image match the versions Dependabot
# tracks. Only the extracted versions reach the final stage, so a Cargo.lock
# change that leaves them alone keeps the cached tool-install layer.
FROM rust:slim AS tool-versions
COPY Cargo.lock scripts/ci-tool-versions.sh /tmp/
RUN sh /tmp/ci-tool-versions.sh /tmp/Cargo.lock > /tmp/tool-versions

FROM rust:slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    libapt-pkg-dev \
    libdbus-1-dev \
    pkg-config \
    git \
    curl \
    libssl-dev \
    zlib1g-dev \
    g++ \
    && rm -rf /var/lib/apt/lists/*

COPY --from=tool-versions /tmp/tool-versions /tmp/tool-versions

RUN rustup component add clippy rustfmt \
    && cargo install --locked $(cat /tmp/tool-versions) \
    && rm -rf /usr/local/cargo/registry /tmp/tool-versions

# Used by the shared rust-audit and rust-unused-deps workflows, which don't
# install them when a container image is set. Pinned here because the project
# has no dev-dependency on them, so Dependabot doesn't update these versions.
RUN cargo install --locked cargo-deny@0.22.3 cargo-machete@0.10.1 \
    && rm -rf /usr/local/cargo/registry

COPY --from=ghcr.io/casey/just:latest /just /usr/local/bin/
