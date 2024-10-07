# Use the official Rust image as a base image
FROM rustlang/rust:nightly

# Install system dependencies
RUN apt-get update && apt-get install -y \
    tesseract-ocr \
    libtesseract-dev \
    libleptonica-dev \
    poppler-utils \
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

# Install any needed packages and build with the additional config
RUN cargo build --release

# Make port accessible to the world outside this container
EXPOSE 3000

# Run the binary program produced by cargo build
CMD ["cargo", "run", "--release"]

