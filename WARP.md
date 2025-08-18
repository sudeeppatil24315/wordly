# WARP.md

This file provides guidance to WARP (warp.dev) when working with code in this repository.

## Development Commands

### Building & Running
```bash
# Development server with local network access
./dev-server.sh

# Build for development
cargo build

# Build for production
cargo build --release

# Run with custom logging
RUST_LOG=wordle_multiplayer=debug,tower_http=debug cargo run

# Run tests
cargo test

# Code quality checks
cargo clippy
cargo fmt --check
```

### Local Testing
```bash
# Start development server (accessible on local network)
./dev-server.sh

# Test WebSocket connection with wscat (install: npm i -g wscat)
wscat -c ws://localhost:3000/ws

# Health check
curl http://localhost:3000/health

# View server stats
curl http://localhost:3000/stats
```

### Production Deployment
```bash
# Build release binary first
cargo build --release

# Deploy to production server (requires root)
sudo ./deploy.sh

# Check service status
sudo systemctl status wordle-multiplayer

# View logs
sudo journalctl -u wordle-multiplayer -f
```

## Architecture Overview

### Core Components
- **Game Engine** (`src/game/`): Core Wordle logic, scoring system, and game state management
- **WebSocket Handler** (`src/websocket/`): Real-time multiplayer communication 
- **Web Routes** (`src/web/`): HTTP endpoints for health checks and stats
- **Dictionary Manager** (`src/game/dictionary.rs`): Multi-language word validation and selection

### Key Modules
- **Room Manager** (`src/game/room.rs`): Manages game rooms, player joining/leaving, concurrent games
- **Game Logic** (`src/game/logic.rs`): Wordle scoring rules based on WordleCup.io system
- **Message System** (`src/websocket/messages.rs`): Structured client-server communication protocol
- **Type Definitions** (`src/game/types.rs`): Core data structures for players, games, and scoring

### Scoring System
Based on WordleCup.io competitive rules:
- **Time Score**: 40pts (Q1) → 30pts (Q2) → 20pts (Q3) → 10pts (Q4) of round duration
- **Tries Score**: 60pts (1 try) → 50pts (2 tries) → ... → 10pts (6 tries)  
- **Hint Penalty**: -10pts per hint used
- **Minimum**: 0 points

### Language & Dictionary Support
- **English**: 4-7 letter words with answer/guess validation
- **French**: 4-7 letter words with comprehensive dictionary
- Files in `words/` directory with format-specific validation

### WebSocket Message Protocol
- **Client Messages**: `JoinRoom`, `StartGame`, `MakeGuess`, `LeaveRoom`, `GetGameState`, `Ping`
- **Server Messages**: `RoomJoined`, `GameUpdate`, `PlayerGuess`, `GameStarted`, `GameFinished`, `Error`
- All messages are JSON with `type` and `data` fields for structured communication

## Environment Configuration

### Development (.env)
```bash
PORT=3000
RUST_LOG=wordle_multiplayer=debug
CORS_ALLOWED_ORIGINS=*
MAX_ROOMS=1000
CLEANUP_INTERVAL_HOURS=24
```

### Production (.env.production)
```bash
PORT=3000
CORS_ALLOWED_ORIGINS=https://yourdomain.com
ALLOWED_HOSTS=yourdomain.com,www.yourdomain.com
```

## Key File Locations

### Configuration Files
- `nginx.conf`: Reverse proxy configuration with WebSocket support
- `wordle-multiplayer.service`: Systemd service definition
- `.env.example`: Template for environment variables

### Dictionary Files
- `words/answers.txt`: English 5-letter answer words
- `words/valid_guesses.txt`: English valid guess words
- `words/french/`: French dictionaries by word length (4-7 letters)

### Scripts
- `dev-server.sh`: Development server with network access
- `deploy.sh`: Production deployment with backup and service management

## Testing Strategy

### Unit Tests
- Core game logic in `src/game/logic.rs`
- Wordle checking algorithm with edge cases
- Scoring system validation
- Dictionary loading and validation

### Integration Testing
- WebSocket connection handling
- Room creation and management
- Player state synchronization
- Multi-round game flow

### Manual Testing
- Use built-in WebSocket tester at root URL (`/`)
- Test multiplayer scenarios with multiple browser tabs
- Verify scoring across different time brackets
- Test dictionary validation for both languages

## Common Development Patterns

### Adding New Game Features
1. Update types in `src/game/types.rs` for data structures
2. Extend game logic in `src/game/logic.rs` 
3. Add message types in `src/websocket/messages.rs`
4. Update WebSocket handler routing
5. Add corresponding unit tests

### Dictionary Management
- Words are loaded at startup and cached in memory
- Validation checks both format and dictionary presence
- Language-specific word lists support variable lengths (4-7 letters)
- New languages require dictionary files in `words/{language}/` directory

### WebSocket Connection Lifecycle
1. Client connects to `/ws` endpoint
2. Server assigns UUID and establishes connection
3. Client sends `JoinRoom` message to enter game
4. Server broadcasts player updates to room
5. Game proceeds through guess/response cycles
6. Connection cleanup on disconnect or game completion

## Performance Considerations

### Memory Management
- Games auto-cleanup after 24 hours (configurable)
- Player connections tracked with UUIDs
- Dictionary loaded once at startup
- Room states maintained in memory with RwLock for concurrency

### Concurrency
- Async/await throughout with Tokio runtime
- WebSocket connections handled concurrently
- Room access protected with Arc<RwLock<>> for thread safety
- Cleanup tasks run on background interval timer

### Network Optimization
- WebSocket for real-time communication
- JSON message format with structured types
- Nginx reverse proxy for production load handling
- CORS configured for cross-origin access
