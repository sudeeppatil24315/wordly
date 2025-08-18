# Multiplayer Wordle Server - Deployment Guide

This guide covers how to deploy your Multiplayer Wordle server to make it accessible worldwide.

## 🚀 Quick Local Network Testing

To test your server on your local network:

```bash
./dev-server.sh
```

This will start the server accessible to other devices on your local network.

## 🌍 Production Deployment Options

### Option 1: VPS/Cloud Server (Recommended)

**Step 1: Get a Server**
- Rent a VPS from providers like:
  - DigitalOcean (~$5/month)
  - Linode (~$5/month)  
  - Vultr (~$2.50/month)
  - AWS EC2 (Free tier available)
  - Google Cloud Platform (Free tier available)

**Step 2: Domain Setup**
1. Buy a domain from Namecheap, GoDaddy, or Cloudflare
2. Point your domain's DNS A record to your server's IP address

**Step 3: Server Setup**
```bash
# On Ubuntu/Debian server
sudo apt update
sudo apt install nginx certbot python3-certbot-nginx curl build-essential

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

**Step 4: Deploy the Application**
```bash
# Build for production
cargo build --release

# Copy files and run deployment script
sudo ./deploy.sh
```

**Step 5: Setup SSL with Let's Encrypt**
```bash
# Update nginx.conf with your domain
sudo cp nginx.conf /etc/nginx/sites-available/wordle-multiplayer
sudo ln -s /etc/nginx/sites-available/wordle-multiplayer /etc/nginx/sites-enabled/
sudo nginx -t
sudo systemctl reload nginx

# Get SSL certificate
sudo certbot --nginx -d your-domain.com -d www.your-domain.com
```

### Option 2: Home Server with Dynamic DNS

**Requirements:**
- Router with port forwarding capability
- Dynamic DNS service (No-IP, DuckDNS, etc.)

**Setup:**
1. Configure port forwarding on your router (port 80, 443, 3000)
2. Set up dynamic DNS to handle changing IP addresses
3. Use the production deployment scripts
4. Consider using Cloudflare for additional security

### Option 3: Platform-as-a-Service (Easiest)

**Railway.app:**
```bash
# Install Railway CLI
npm install -g @railway/cli

# Deploy
railway login
railway init
railway up
```

**Render.com:**
1. Connect your GitHub repository
2. Select "Web Service"
3. Build command: `cargo build --release`
4. Start command: `./target/release/wordle-multiplayer`

## 🔧 Configuration

### Environment Variables

Copy `.env.example` to `.env.production` and update:

```bash
# Required for production
PORT=3000
CORS_ALLOWED_ORIGINS=https://your-domain.com,https://www.your-domain.com
ALLOWED_HOSTS=your-domain.com,www.your-domain.com
```

### Firewall Setup

**Ubuntu/Debian:**
```bash
sudo ufw allow ssh
sudo ufw allow http
sudo ufw allow https  
sudo ufw enable
```

**CentOS/RHEL:**
```bash
sudo firewall-cmd --permanent --add-service=http
sudo firewall-cmd --permanent --add-service=https
sudo firewall-cmd --reload
```

## 📊 Monitoring

### Check Service Status
```bash
sudo systemctl status wordle-multiplayer
```

### View Logs
```bash
sudo journalctl -u wordle-multiplayer -f
```

### Health Check
```bash
curl https://your-domain.com/health
```

## 🔒 Security Considerations

1. **Use HTTPS Only** - Configured in nginx.conf
2. **Rate Limiting** - Consider adding rate limiting
3. **Firewall** - Only open necessary ports
4. **Updates** - Keep system and dependencies updated
5. **Backups** - Automated by deployment script

## 🌐 Making It Accessible Worldwide

Once deployed with a domain and SSL:

1. **Share your URL**: `https://your-domain.com`
2. **Test from different locations** using tools like:
   - [WhatsMyDNS.net](https://whatsmydns.net)
   - [GTmetrix](https://gtmetrix.com) for performance
3. **Monitor uptime** with services like:
   - UptimeRobot (free)
   - Pingdom
   - StatusCake

## 🚨 Troubleshooting

### Server won't start
```bash
# Check logs
sudo journalctl -u wordle-multiplayer --no-pager

# Test configuration
./target/release/wordle-multiplayer --help
```

### WebSocket connections fail
- Check nginx WebSocket configuration
- Verify CORS settings
- Test with: `wscat -c wss://your-domain.com/ws`

### High resource usage
- Monitor with `htop`
- Adjust `MAX_ROOMS` in environment
- Consider adding rate limiting

## 💡 Next Steps

1. Set up monitoring and alerts
2. Configure automated backups
3. Add a CDN (Cloudflare) for better performance
4. Implement proper logging and analytics
5. Set up CI/CD for automatic deployments

## 📞 Support

- Check server logs: `journalctl -u wordle-multiplayer -f`
- Monitor resource usage: `htop` or `top`
- Test connectivity: `curl -I https://your-domain.com/health`

Your Multiplayer Wordle server is now ready for worldwide access! 🎯
