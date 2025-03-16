# Use the official Rust image as a base
FROM rustlang/rust:nightly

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
    # Chrome dependencies
    chromium \
    chromium-driver \
    && rm -rf /var/lib/apt/lists/*

# Set the working directory
WORKDIR /usr/server/server/app

# Copy the current directory contents into the container
COPY . .

# Set rustup default to nightly
RUN rustup default nightly

# Build the application in release mode
RUN cargo build --release

# Create necessary directories
RUN mkdir -p ./server/data/logs ./server/data/botstate && \
  chmod -R 777 ./server/data

# Make ports accessible
EXPOSE 11111

# Run the application
CMD ["cargo", "run", "--release"]
