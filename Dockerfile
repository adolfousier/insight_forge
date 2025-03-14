# Use the official Rust image as a base image
FROM rustlang/rust:nightly

# Install system dependencies
RUN apt-get update && apt-get install -y \
    # Tesseract OCR and dependencies
    tesseract-ocr \
    libtesseract-dev \
    libleptonica-dev \
    # Poppler utilities
    poppler-utils \
    # Chromium and ChromeDriver
    chromium-driver \
    # System libraries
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

# Install dependencies and clean up
RUN apt-get clean && \
  apt-get autoclean && \
  apt-get autoremove

# Make ports accessible
EXPOSE 3000
EXPOSE 9515

# Use a shell script to start both chromedriver and the application
RUN echo '#!/bin/sh\nchromium-driver --port=9515 &\ncargo run --release' > start.sh && \
  chmod +x start.sh

CMD ["./start.sh"]