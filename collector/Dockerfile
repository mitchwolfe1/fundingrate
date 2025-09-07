# Build stage
FROM rust:1.89-bookworm AS builder

WORKDIR /app

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY common common
COPY exchanges exchanges
COPY storage storage
COPY src src
COPY migrations migrations

# Build in release mode
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install required runtime dependencies
RUN apt-get update && apt-get install -y \
    libssl3 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/funding-collector /usr/local/bin/funding-collector

# Copy migrations
COPY --from=builder /app/migrations /app/migrations

# Create non-root user
RUN useradd -m -u 1000 collector && chown -R collector:collector /app
USER collector

# Set environment variables
ENV RUST_LOG=info
ENV DATABASE_URL=postgresql://postgres:postgres123@timescaledb:5432/funding_arbitrage

# Default command
CMD ["funding-collector", "run", "--interval", "60"]