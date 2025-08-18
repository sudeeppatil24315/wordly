# 🎯 Multiplayer Wordle Server

A real-time multiplayer Wordle game server built with Rust, supporting multiple languages and competitive scoring.

## ✨ Features

- 🌍 **Multi-language support**: English & French dictionaries
- 📏 **Variable word lengths**: 4, 5, 6, and 7 letter words
- 🏆 **Competitive scoring**: Based on WordleCup.io scoring system
- ⚡ **Real-time gameplay**: WebSocket-powered multiplayer
- 🎮 **Customizable games**: Time limits, rounds, hints
- 🛡️ **Production ready**: Nginx config, systemd service, deployment scripts

## 🚀 Quick Deploy

### One-Click Deployment

[![Deploy on Railway](https://railway.app/button.svg)](https://railway.app/new/template/rust)

[![Deploy to Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy)

### Local Development

```bash
# Clone and setup
git clone https://github.com/TerminalGambit/wordle-multiplayer.git
cd wordle-multiplayer

# Start development server (accessible on local network)
./dev-server.sh
```

Your server will be available at:
- **Local**: http://localhost:3000
- **Network**: http://YOUR_LOCAL_IP:3000

### Testing WebSocket Connection

The server includes a built-in WebSocket tester at the main page. You can:
- Test echo messages
- Send custom messages  
- Monitor connection status

## 🌍 Deploy for Worldwide Access

### Option 1: Cloud Server (Recommended)

1. **Get a VPS**: DigitalOcean, Linode, Vultr (~$5/month)
2. **Get a domain**: Point DNS to your server IP
3. **Deploy**:

```bash
# On your server
cargo build --release
sudo ./deploy.sh
```

4. **Setup SSL**:

```bash
# Configure nginx and get SSL certificate
sudo cp nginx.conf /etc/nginx/sites-available/wordle-multiplayer
sudo ln -s /etc/nginx/sites-available/wordle-multiplayer /etc/nginx/sites-enabled/
sudo certbot --nginx -d yourdomain.com
```

### Option 2: Platform-as-a-Service

**Railway.app** or **Render.com** - Connect your GitHub repo and deploy with one click.

## 🎮 Game Configuration

The server supports extensive customization:

```bash
# Environment variables (.env)
PORT=3000
CORS_ALLOWED_ORIGINS=*
MAX_ROOMS=1000
CLEANUP_INTERVAL_HOURS=24

# Game settings
TIME_LIMIT_PER_ROUND=120  # seconds
NUMBER_OF_ROUNDS=5
WORD_LENGTH=4-7          # variable
LANGUAGE=English|French
HINTS_ENABLED=true
```

## 🏆 Scoring System

Based on WordleCup.io competitive rules:

- **Time score**: 40pts (Q1) → 30pts (Q2) → 20pts (Q3) → 10pts (Q4)
- **Tries score**: 60pts (1 try) → 50pts (2 tries) → ... → 10pts (6 tries)
- **Hint penalty**: -10pts per hint used
- **Minimum score**: 0 points

## 📊 API Endpoints

- `GET /` - Game interface with WebSocket tester
- `GET /health` - Server health check
- `GET /stats` - Game statistics
- `WebSocket /ws` - Real-time game connection

## 🛠️ Architecture

```
Frontend (Browser)
    ↓ WebSocket
Nginx (Reverse Proxy)
    ↓ HTTP/WebSocket
Rust Server (Axum)
    ├── Dictionary Manager (Multi-language)
    ├── Room Manager (Game logic)
    ├── WebSocket Handler (Real-time)
    └── Scoring Engine (WordleCup rules)
```

## 📈 Dictionary Stats

Current word collections:
- **English**: 4-letter (524), 5-letter (555), 6-letter (33), 7-letter (33)
- **French**: 4-letter (232), 5-letter (696), 6-letter (1373), 7-letter (366)

## 🔧 Development

```bash
# Build for development
cargo build

# Build for production
cargo build --release

# Run tests
cargo test

# Check for issues
cargo clippy
```

## 📋 File Structure

```
wordle-multiplayer/
├── src/
│   ├── game/           # Game logic & dictionary
│   ├── websocket/      # Real-time communication
│   ├── web/            # HTTP routes
│   └── main.rs         # Server entry point
├── words/              # Dictionary files
├── scripts/
│   ├── dev-server.sh   # Development server
│   └── deploy.sh       # Production deployment
├── nginx.conf          # Reverse proxy config
└── wordle-multiplayer.service  # Systemd service
```

## 🚨 Security Features

- CORS protection
- Rate limiting ready
- HTTPS enforcement
- Security headers
- Systemd sandboxing
- Firewall configuration

## 📞 Support & Monitoring

```bash
# Check server status
sudo systemctl status wordle-multiplayer

# View logs
sudo journalctl -u wordle-multiplayer -f

# Test connectivity  
curl -I https://yourdomain.com/health

# Monitor resources
htop
```

## 🎯 What's Next?

1. **Full game frontend** - Rich UI for gameplay
2. **Player profiles** - Stats and history tracking  
3. **Tournament mode** - Organized competitions
4. **More languages** - Expand dictionary support
5. **Mobile app** - Native mobile clients

## 📝 License

MIT License - Feel free to use this for your own Wordle servers!

---

**Ready to play?** Start with `./dev-server.sh` and begin your multiplayer Wordle journey! 🎮
