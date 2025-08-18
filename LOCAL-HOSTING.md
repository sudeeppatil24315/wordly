# 🏠 Local Hosting Guide - Leverage Your Mac's Power!

Your Mac has incredible processing power - let's use it to host your multiplayer Wordle server and make it accessible worldwide!

## 🚀 **Quick Start (2 Commands)**

```bash
# 1. Start your local server with nginx
./start-local-server.sh

# 2. In another terminal, expose it worldwide
./expose-worldwide.sh
```

**Result**: Your Wordle server running on your Mac, accessible globally via a secure HTTPS URL!

---

## 🏗️ **What This Setup Gives You**

### **🔥 Performance Benefits**
- **Full CPU/GPU power** of your Mac
- **No artificial limits** like cloud free tiers
- **Local storage** - blazing fast dictionary lookups
- **No latency** to cloud databases
- **Scales with your hardware**

### **💰 Cost Benefits**
- **$0/month** hosting costs
- **No cloud bills** or usage limits
- **Your hardware, your control**

### **🛡️ Security & Control**
- **You own the data** - no third-party data centers
- **Custom configurations** without platform restrictions
- **Full access to logs** and metrics

---

## 🛠️ **Architecture**

```
Internet Users
    ↓ HTTPS (via ngrok tunnel)
Your Mac (localhost)
    ↓ nginx (port 8080) → Rust Server (port 3000)
    ├── WebSocket handling
    ├── Static file serving
    ├── Gzip compression
    └── Health monitoring
```

---

## 📋 **Setup Details**

### **What `start-local-server.sh` Does:**
1. **Builds** your Rust application (`cargo build --release`)
2. **Configures nginx** as a reverse proxy
3. **Starts both services** with proper environment variables
4. **Provides URLs** for local and network access
5. **Monitors health** and handles cleanup

### **What `expose-worldwide.sh` Does:**
1. **Creates secure tunnel** via ngrok
2. **Provides HTTPS URL** automatically
3. **Tests connectivity** globally
4. **Shows performance metrics**

---

## 🌐 **Access Your Server**

Once running, you'll have multiple access points:

### **Local Access**
- **Main URL**: http://localhost:8080
- **Health**: http://localhost:8080/health
- **Stats**: http://localhost:8080/stats
- **WebSocket**: ws://localhost:8080/ws

### **Network Access** (same WiFi)
- **Main URL**: http://YOUR_LOCAL_IP:8080
- Perfect for testing with friends nearby

### **Worldwide Access** (via ngrok)
- **Global HTTPS URL**: https://abc123.ngrok.app
- **Anyone, anywhere** can access your server
- **Automatic SSL certificate**

---

## ⚙️ **Configuration Options**

### **Environment Variables** (in start-local-server.sh)
```bash
PORT=3000                    # Internal Rust server port
HOST=127.0.0.1              # Bind to localhost only
ENVIRONMENT=production       # Production mode
MAX_ROOMS=1000              # Concurrent game rooms
CLEANUP_INTERVAL_HOURS=24    # Game cleanup frequency
```

### **Nginx Configuration** (nginx-local.conf)
- **WebSocket support** for real-time gaming
- **Gzip compression** for faster loading
- **Health check routing**
- **Proxy headers** for proper client IP detection

---

## 📊 **Monitoring Your Server**

### **System Resources**
```bash
# Monitor CPU/Memory usage
top -pid $(pgrep wordle-multiplayer)

# Check nginx status
brew services list | grep nginx

# View server logs
tail -f wordle-server.log

# Network connections
netstat -an | grep :3000
```

### **Application Metrics**
```bash
# Health check
curl http://localhost:8080/health

# Server statistics
curl http://localhost:8080/stats

# Test WebSocket connection
wscat -c ws://localhost:8080/ws
```

---

## 🔧 **Advanced Configuration**

### **Custom Domain** (Optional)
If you have a domain and want permanent access:

1. **Set up dynamic DNS** (No-IP, DuckDNS)
2. **Configure port forwarding** on your router
3. **Update nginx config** with your domain
4. **Get SSL certificate** with Let's Encrypt

### **Performance Tuning**
```bash
# Increase file limits (if needed)
ulimit -n 4096

# Monitor performance
cargo install flamegraph
sudo flamegraph -- ./target/release/wordle-multiplayer

# Profile memory usage
sudo vmmap $(pgrep wordle-multiplayer)
```

### **Firewall Configuration**
```bash
# Allow nginx port (if needed)
sudo pfctl -e
sudo pfctl -f /etc/pf.conf
```

---

## 🚨 **Troubleshooting**

### **Server Won't Start**
```bash
# Check port availability
lsof -i :3000
lsof -i :8080

# Test nginx config
nginx -t -c /opt/homebrew/etc/nginx/nginx.conf

# View detailed logs
tail -f /opt/homebrew/var/log/nginx/error.log
```

### **Can't Access Worldwide**
```bash
# Check ngrok status
ngrok status

# Test local server first
curl http://localhost:8080/health

# Check firewall/network
ping google.com
```

### **Performance Issues**
```bash
# Monitor system resources
htop
iostat 1

# Check Rust server performance
cargo install hyperfine
hyperfine 'curl http://localhost:8080/health'
```

---

## 💡 **Tips & Best Practices**

### **🔋 Power Management**
- **Keep your Mac plugged in** during hosting
- **Disable sleep** for uninterrupted service:
  ```bash
  sudo pmset -c sleep 0
  sudo pmset -c displaysleep 10
  ```

### **🌐 Network Optimization**
- **Use Ethernet** connection for best stability
- **QoS settings** on router to prioritize your Mac
- **Monitor bandwidth** usage

### **📱 Mobile Friendly**
- Server works perfectly on **mobile browsers**
- **PWA ready** - can be "installed" as an app
- **Touch controls** work with WebSocket games

---

## 🎯 **Production Tips**

### **For Serious Hosting**
1. **Static IP** from your ISP
2. **Business internet** for better uptime
3. **UPS backup power** for your Mac
4. **Monitoring alerts** (can set up with scripts)
5. **Automated backups** of game data

### **Scaling Options**
- **Multiple game instances** on different ports
- **Load balancing** with nginx
- **Database integration** for persistent data

---

## 🎮 **Ready to Host?**

Your Mac is now a powerful game server! Here's your launch sequence:

```bash
# Terminal 1: Start local server
./start-local-server.sh

# Terminal 2: Go worldwide
./expose-worldwide.sh

# 🎉 Share the ngrok URL with players worldwide!
```

**Your Wordle multiplayer server is now running on your hardware, under your control, accessible globally!** 🚀

---

## 📞 **Support Commands**

```bash
# Stop everything cleanly
pkill wordle-multiplayer
brew services stop nginx
pkill ngrok

# Restart everything
./start-local-server.sh
```

**Game on! Your Mac is now a global multiplayer Wordle server!** 🎯🌍
