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
    ca-certificates \
    fonts-liberation \
    libappindicator3-1 \
    libasound2 \
    libatk-bridge2.0-0 \
    libatk1.0-0 \
    libc6 \
    libcairo2 \
    libcups2 \
    libdbus-1-3 \
    libexpat1 \
    libfontconfig1 \
    libgbm1 \
    libgcc1 \
    libglib2.0-0 \
    libgtk-3-0 \
    libnspr4 \
    libnss3 \
    libpango-1.0-0 \
    libpangocairo-1.0-0 \
    libstdc++6 \
    libx11-6 \
    libx11-xcb1 \
    libxcb1 \
    libxcomposite1 \
    libxcursor1 \
    libxdamage1 \
    libxext6 \
    libxfixes3 \
    libxrandr2 \
    libxrender1 \
    libxss1 \
    libxtst6 \
    lsb-release \
    wget \
    xdg-utils \
    chromium-browser \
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
