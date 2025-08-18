#!/bin/bash

# Development server script for local testing
# This script makes the server accessible on your local network

set -e

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

log() {
    echo -e "${GREEN}[$(date +'%H:%M:%S')] $1${NC}"
}

info() {
    echo -e "${BLUE}[$(date +'%H:%M:%S')] $1${NC}"
}

warn() {
    echo -e "${YELLOW}[$(date +'%H:%M:%S')] $1${NC}"
}

# Get local IP address
if [[ "$OSTYPE" == "darwin"* ]]; then
    # macOS
    LOCAL_IP=$(ifconfig | grep -E 'inet [0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}' | grep -E 'broadcast|inet 192\.168\.|inet 10\.' | head -1 | awk '{print $2}')
elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
    # Linux
    LOCAL_IP=$(hostname -I | awk '{print $1}')
else
    LOCAL_IP="localhost"
fi

# Set environment variables for development
export RUST_LOG=wordle_multiplayer=debug,tower_http=debug
export PORT=3000
export HOST=0.0.0.0

# Create .env file if it doesn't exist
if [ ! -f .env ]; then
    log "Creating .env file from .env.example..."
    cp .env.example .env
fi

log "🚀 Starting Wordle Multiplayer Server in development mode..."
info "🌐 Server will be accessible at:"
info "   Local:   http://localhost:3000"

if [ "$LOCAL_IP" != "localhost" ]; then
    info "   Network: http://$LOCAL_IP:3000"
    warn "⚠️  Note: Make sure your firewall allows incoming connections on port 3000"
    info "   On macOS: System Preferences > Security & Privacy > Firewall > Firewall Options"
    info "   On Linux: sudo ufw allow 3000"
fi

echo ""
info "📊 Endpoints available:"
info "   /        - Main application"
info "   /health  - Health check"  
info "   /stats   - Server statistics"
info "   /ws      - WebSocket connection"
echo ""

warn "Press Ctrl+C to stop the server"
echo ""

# Build and run the server
log "Building application..."
cargo build

log "Starting server..."
cargo run
