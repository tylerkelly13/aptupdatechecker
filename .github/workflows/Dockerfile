# Read the cargo-tarpaulin and cargo-deb versions from Cargo.lock, where they
# are dev-dependencies, so the tools in the image match the versions Dependabot
# tracks. Only the extracted versions reach the final stage, so a Cargo.lock
# change that leaves them alone keeps the cached tool-install layer.
FROM rust:slim AS tool-versions
COPY Cargo.lock /tmp/Cargo.lock
RUN for crate in cargo-tarpaulin cargo-deb; do \
        version=$(awk -v name="name = \"$crate\"" \
            '$0 == name { getline; gsub(/version = |"/, ""); print; exit }' /tmp/Cargo.lock); \
        if [ -z "$version" ]; then echo "$crate not found in Cargo.lock" >&2; exit 1; fi; \
        echo "$crate@$version"; \
    done > /tmp/tool-versions

FROM rust:slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    libapt-pkg-dev \
    libdbus-1-dev \
    pkg-config \
    curl \
    libssl-dev \
    zlib1g-dev \
    g++ \
    && rm -rf /var/lib/apt/lists/*

COPY --from=tool-versions /tmp/tool-versions /tmp/tool-versions

RUN rustup component add clippy rustfmt \
    && cargo install --locked $(cat /tmp/tool-versions) \
    && rm -rf /usr/local/cargo/registry /tmp/tool-versions

COPY --from=ghcr.io/casey/just:latest /just /usr/local/bin/
