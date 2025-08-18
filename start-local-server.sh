#!/bin/bash

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
RED='\033[0;31m'
NC='\033[0m' # No Color

log() {
    echo -e "${GREEN}[$(date +'%H:%M:%S')] $1${NC}"
}

warn() {
    echo -e "${YELLOW}[$(date +'%H:%M:%S')] WARNING: $1${NC}"
}

error() {
    echo -e "${RED}[$(date +'%H:%M:%S')] ERROR: $1${NC}"
}

info() {
    echo -e "${BLUE}[$(date +'%H:%M:%S')] $1${NC}"
}

# Get local IP address
if [[ "$OSTYPE" == "darwin"* ]]; then
    # macOS
    LOCAL_IP=$(ifconfig | grep -E 'inet [0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}' | grep -E 'broadcast|inet 192\.168\.|inet 10\.' | head -1 | awk '{print $2}')
else
    LOCAL_IP=$(hostname -I | awk '{print $1}')
fi

# Build the application
log "🔨 Building Wordle Multiplayer Server..."
if ! cargo build --release; then
    error "Failed to build the application"
    exit 1
fi

# Copy nginx config
log "⚙️ Setting up nginx configuration..."
cp nginx-local.conf /opt/homebrew/etc/nginx/servers/wordle.conf

# Test nginx config
if ! nginx -t -c /opt/homebrew/etc/nginx/nginx.conf; then
    error "Nginx configuration test failed"
    exit 1
fi

# Start nginx
log "🌐 Starting nginx..."
brew services restart nginx

# Start the Rust server in the background
log "🚀 Starting Wordle Multiplayer Server..."
export PORT=3000
export HOST=127.0.0.1
export ENVIRONMENT=production
export RUST_LOG=wordle_multiplayer=info,tower_http=warn
export CORS_ALLOWED_ORIGINS="http://localhost:8080,http://$LOCAL_IP:8080"
export MAX_ROOMS=1000
export CLEANUP_INTERVAL_HOURS=24

# Start the server
./target/release/wordle-multiplayer &
SERVER_PID=$!

# Wait a moment for the server to start
sleep 3

# Check if server started successfully
if ! curl -s http://localhost:3000/health > /dev/null; then
    error "Server failed to start properly"
    kill $SERVER_PID 2>/dev/null
    exit 1
fi

log "✅ Wordle Multiplayer Server is running!"
info ""
info "🌐 Server URLs:"
info "   Local:        http://localhost:8080"
info "   Local (alt):  http://127.0.0.1:8080"
if [ "$LOCAL_IP" != "localhost" ]; then
    info "   Network:      http://$LOCAL_IP:8080"
    info ""
    warn "🔥 NETWORK ACCESS: Your server is accessible from other devices!"
    info "   Share this URL: http://$LOCAL_IP:8080"
fi

info ""
info "📊 Server Status:"
info "   Rust Server:  http://localhost:3000 (internal)"
info "   Nginx Proxy:  http://localhost:8080 (public)"
info "   Health Check: http://localhost:8080/health"
info "   Server Stats: http://localhost:8080/stats"
info "   WebSocket:    ws://localhost:8080/ws"
info ""
info "🎮 Ready for multiplayer Wordle games!"
info ""
warn "Press Ctrl+C to stop the server"

# Keep the script running and handle cleanup
cleanup() {
    log "🛑 Shutting down server..."
    kill $SERVER_PID 2>/dev/null
    brew services stop nginx
    log "✅ Server stopped"
    exit 0
}

trap cleanup SIGINT SIGTERM

# Wait for the server process
wait $SERVER_PID
