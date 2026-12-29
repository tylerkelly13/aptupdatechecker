# List available commands
default:
    @just --list

# Run all CI checks (check + clippy + fmt + test)
ci:
    cargo check
    cargo clippy -- -D warnings
    cargo fmt -- --check
    cargo test

# Run compiler checks without building
check:
    cargo check

# Run clippy linter with warnings as errors
clippy:
    cargo clippy -- -D warnings

# Format all code
fmt:
    cargo fmt

# Check code formatting without modifying files
fmt-check:
    cargo fmt -- --check

# Run all tests
test:
    cargo test

# Run tests with output visible
test-verbose:
    cargo test -- --nocapture

# Run tests with code coverage
coverage:
    cargo tarpaulin --engine llvm --out html --output-dir target/tarpaulin

# Build release binary
build:
    cargo build --release

# Install binary locally to ~/.cargo/bin
install:
    cargo install --path .

# Clean build artifacts
clean:
    cargo clean

# Vendor dependencies for Debian packaging
vendor-deps:
    cargo vendor --versioned-dirs

# Build Debian package
deb:
    cargo deb

# Bump version (major, minor, or patch) and push branch for PR
bump TYPE:
    ./scripts/bump-version.sh {{TYPE}}

audit:
    cargo deny check
