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

info() {
    echo -e "${BLUE}[$(date +'%H:%M:%S')] $1${NC}"
}

error() {
    echo -e "${RED}[$(date +'%H:%M:%S')] ERROR: $1${NC}"
}

echo ""
log "🌍 EXPOSING WORDLE SERVER TO THE WORLD!"
echo ""

# Check if local server is running
if ! curl -s http://localhost:8080/health > /dev/null; then
    error "Local server is not running!"
    info "Please run './start-local-server.sh' first"
    exit 1
fi

log "✅ Local server is running"

# Check if ngrok is configured
if ! ngrok config check > /dev/null 2>&1; then
    warn "⚠️  ngrok needs to be configured"
    info ""
    info "📝 To set up ngrok (FREE):"
    info "   1. Go to https://ngrok.com/signup"
    info "   2. Sign up for a free account"
    info "   3. Copy your authtoken"
    info "   4. Run: ngrok config add-authtoken YOUR_TOKEN"
    info ""
    info "Or continue without auth (limited to 2 hours sessions)"
    read -p "Continue anyway? (y/N): " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        exit 1
    fi
fi

log "🚀 Starting ngrok tunnel..."
info ""
info "🔗 Creating secure tunnel to your local server..."

# Start ngrok in the background and capture output
ngrok http 8080 --log=stdout > ngrok.log 2>&1 &
NGROK_PID=$!

# Wait a moment for ngrok to start
sleep 4

# Extract the public URL from ngrok
PUBLIC_URL=""
ATTEMPTS=0
while [ $ATTEMPTS -lt 10 ]; do
    if [ -f ngrok.log ]; then
        PUBLIC_URL=$(grep -o 'https://[^[:space:]]*\.ngrok\.app' ngrok.log | head -1)
        if [ ! -z "$PUBLIC_URL" ]; then
            break
        fi
    fi
    sleep 1
    ATTEMPTS=$((ATTEMPTS + 1))
done

if [ -z "$PUBLIC_URL" ]; then
    error "Failed to get ngrok public URL"
    kill $NGROK_PID 2>/dev/null
    cat ngrok.log
    exit 1
fi

# Success!
log "🎉 YOUR WORDLE SERVER IS NOW WORLDWIDE!"
echo ""
info "🌍 GLOBAL URL: $PUBLIC_URL"
echo ""
info "🎮 Share this URL with anyone, anywhere in the world!"
info "   - Players can connect from any device with a web browser"
info "   - WebSocket gaming: ${PUBLIC_URL/https/wss}/ws"
info "   - Health check: $PUBLIC_URL/health"
info "   - Server stats: $PUBLIC_URL/stats"
echo ""
log "📊 Local Dashboard:"
info "   Local access:     http://localhost:8080"
info "   Nginx status:     brew services list | grep nginx"
info "   Rust server logs: tail -f wordle-server.log"
echo ""
warn "🔒 SECURITY NOTES:"
info "   - ngrok provides HTTPS automatically"
info "   - Free tier: 2-hour sessions, then reconnect"
info "   - For permanent: upgrade ngrok or use cloud hosting"
echo ""
log "💡 PERFORMANCE:"
info "   - Your Mac handles all the processing power!"
info "   - ngrok just tunnels traffic to your local server"
info "   - Scales with your machine's capabilities"
echo ""

# Test the public URL
if curl -s "$PUBLIC_URL/health" > /dev/null; then
    log "✅ Public URL is working!"
else
    warn "⚠️  Public URL might need a moment to be ready"
fi

echo ""
warn "Press Ctrl+C to stop the worldwide tunnel"
echo ""

# Cleanup function
cleanup() {
    log "🛑 Stopping worldwide tunnel..."
    kill $NGROK_PID 2>/dev/null
    rm -f ngrok.log
    log "✅ Tunnel stopped. Server still running locally."
    exit 0
}

trap cleanup SIGINT SIGTERM

# Keep the script running
wait $NGROK_PID
