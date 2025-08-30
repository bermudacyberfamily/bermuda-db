# Bermuda DB Production Docker Image
# Multi-stage build for optimized production container

# Build stage
FROM rust:1.75-alpine as builder

# Install build dependencies
RUN apk add --no-cache \
    musl-dev \
    openssl-dev \
    pkgconfig \
    git

# Create app directory
WORKDIR /app

# Copy source code
COPY . .

# Build the application with optimizations
RUN cargo build --release --target x86_64-unknown-linux-musl

# Runtime stage
FROM alpine:3.19

# Install runtime dependencies
RUN apk add --no-cache \
    ca-certificates \
    tzdata \
    tini

# Create non-root user
RUN addgroup -g 1000 bermuda && \
    adduser -D -s /bin/sh -u 1000 -G bermuda bermuda

# Create directories
RUN mkdir -p /app/bin \
             /app/config \
             /app/data \
             /app/logs \
             /app/assets \
    && chown -R bermuda:bermuda /app

# Copy binary from builder
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/bermuda-db /app/bin/
COPY --from=builder /app/assets/ /app/assets/

# Copy configuration template
COPY installers/docker/config/bermuda-db.toml /app/config/

# Create CLI tool symlinks
RUN ln -sf /app/bin/bermuda-db /app/bin/bermuda-cli && \
    ln -sf /app/bin/bermuda-db /app/bin/bermuda-admin

# Set permissions
RUN chmod +x /app/bin/bermuda-db && \
    chown -R bermuda:bermuda /app

# Switch to non-root user
USER bermuda

# Set working directory
WORKDIR /app

# Environment variables
ENV BERMUDA_DB_HOME=/app
ENV BERMUDA_DB_DATA=/app/data
ENV BERMUDA_DB_CONFIG=/app/config/bermuda-db.toml
ENV RUST_LOG=info
ENV PATH="/app/bin:$PATH"

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=60s --retries=3 \
    CMD bermuda-db --health-check || exit 1

# Expose ports
EXPOSE 27017 8080

# Volume for persistent data
VOLUME ["/app/data", "/app/logs"]

# Use tini as init system
ENTRYPOINT ["/sbin/tini", "--"]

# Default command
CMD ["bermuda-db", "--config", "/app/config/bermuda-db.toml", "--daemon"]