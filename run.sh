#!/bin/bash

# Function to check if a command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check if Docker Daemon is running
if ! docker info >/dev/null 2>&1; then
    echo "Error: Docker Daemon is not running."
    echo "You can try fixing it with: sudo systemctl start docker"
    echo ""
    read -p "Would you like to run in DEMO MODE (no Docker required)? [Y/n] " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        echo "Launching ABYSS TERMINAL in DEMO MODE..."
        cargo run --release -p abyss-main -- --demo
        exit 0
    else
        exit 1
    fi
fi

# Start Infrastructure
echo "Starting Infrastructure..."
if command_exists docker && docker compose version >/dev/null 2>&1; then
    docker compose up -d
elif command_exists docker-compose; then
    docker-compose up -d
else
    echo "Error: Neither 'docker compose' nor 'docker-compose' found."
    echo "Please install Docker Compose to run the infrastructure."
    exit 1
fi

# Wait for services to be ready
echo "Waiting for services to initialize..."
sleep 5

# Run Terminal
echo "Launching ABYSS TERMINAL..."
cargo run --release -p abyss-main
