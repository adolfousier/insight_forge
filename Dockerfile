# Use the official Rust image as a base image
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
    chromium-driver \
    libxi6 \
    libgconf-2-4 \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Set the working directory
WORKDIR /usr/src/app

# Copy the current directory contents into the container at /usr/src/app
COPY . .

# Set rustup default to nightly
RUN rustup default nightly

# Create necessary directories and set permissions
RUN mkdir -p data/logs data/botstate && \
  chmod -R 777 data

# Build the application
RUN cargo build --release

# Make ports accessible
EXPOSE 3000
EXPOSE 9515

# Use a script to start both chromedriver and your application
RUN echo '#!/bin/sh\nchromium-driver --port=9515 &\nRUST_BACKTRACE=1 cargo run --release' > start.sh && \
  chmod +x start.sh

CMD ["./start.sh"]