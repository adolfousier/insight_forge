# Use the official Rust image as a base
FROM rustlang/rust:nightly AS builder

# Install system dependencies
RUN apt-get update && apt-get install -y \
    build-essential \
    clang \
    libclang-dev \
    tesseract-ocr \
    libtesseract-dev \
    libleptonica-dev \
    poppler-utils \
    libxi6 \
    libgconf-2-4 \
    libssl-dev \
    chromium-driver \
    libpq-dev \
    postgresql-client \
    && rm -rf /var/lib/apt/lists/*

# Set the working directory
WORKDIR /usr/server/server/app

# Copy the current directory contents into the container
COPY . .

# Set rustup default to nightly
RUN rustup default nightly

# Build the application in release mode
RUN cargo build --release

# Runtime stage
FROM rustlang/rust:nightly

RUN apt-get update && apt-get install -y \
    tesseract-ocr \
    libtesseract-dev \
    libleptonica-dev \
    poppler-utils \
    chromium-driver \
    libpq-dev \
    postgresql-client \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/server/server/app

# Copy built binary and assets from builder
COPY --from=builder /usr/server/server/app/target/release/insight_forge ./target/release/insight_forge
COPY --from=builder /usr/server/server/app/server ./server
COPY --from=builder /usr/server/server/app/server/log4rs.yaml ./server/log4rs.yaml
COPY --from=builder /usr/server/server/app/Cargo.toml ./Cargo.toml

# Create non-root user
RUN useradd -m -s /bin/bash appuser && \
    mkdir -p ./server/data/logs ./server/data/temp ./server/data/botstate && \
    chown -R appuser:appuser ./server/data

USER appuser

# Make port accessible
EXPOSE 11111

# Run the application
CMD ["./target/release/insight_forge"]
