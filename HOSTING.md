# 🌍 Worldwide Hosting Guide

This guide will help you deploy your Wordle Multiplayer server to be accessible from anywhere in the world.

## 🚀 Quick Deploy Options (Recommended)

### Option 1: Railway.app (Easiest - 5 minutes)

Railway offers the simplest deployment with automatic HTTPS and global CDN.

**Steps:**
1. **Push to GitHub** (if you haven't already):
   ```bash
   git init
   git add .
   git commit -m "Initial commit"
   git branch -M main
   git remote add origin https://github.com/your-username/wordle-multiplayer.git
   git push -u origin main
   ```

2. **Deploy to Railway**:
   - Go to [railway.app](https://railway.app)
   - Click "Start a New Project"
   - Choose "Deploy from GitHub repo"
   - Select your wordle-multiplayer repository
   - Railway will automatically detect it's a Rust project and deploy it

3. **Configure Environment Variables** in Railway dashboard:
   - `PORT`: `3000`
   - `ENVIRONMENT`: `production`
   - `RUST_LOG`: `wordle_multiplayer=info,tower_http=warn`
   - `MAX_ROOMS`: `5000`
   - `CLEANUP_INTERVAL_HOURS`: `12`

4. **Get Your URL**: Railway will give you a URL like `https://your-app.railway.app`

**Cost**: $5/month after free tier

---

### Option 2: Render.com (Also Easy)

**Steps:**
1. **Push to GitHub** (same as above)

2. **Deploy to Render**:
   - Go to [render.com](https://render.com)
   - Click "New +" → "Web Service"
   - Connect your GitHub repo
   - Use these settings:
     - **Build Command**: `cargo build --release`
     - **Start Command**: `./target/release/wordle-multiplayer`

3. **Environment Variables**:
   - `PORT`: `10000` (Render requirement)
   - `HOST`: `0.0.0.0`
   - `ENVIRONMENT`: `production`
   - `RUST_LOG`: `wordle_multiplayer=info`

4. **Get Your URL**: Render provides `https://your-app.onrender.com`

**Cost**: Free tier available, $7/month for production

---

### Option 3: DigitalOcean App Platform

**Steps:**
1. **Push to GitHub**

2. **Deploy to DigitalOcean**:
   - Go to [cloud.digitalocean.com](https://cloud.digitalocean.com)
   - Apps → Create App
   - Connect GitHub repository
   - DigitalOcean will auto-detect the Rust app

3. **Environment Variables**:
   - Same as Railway option

**Cost**: $5/month

---

## 🐳 Docker Deployment (Any Platform)

If you want more control, use Docker with any cloud provider:

### Build and Test Locally
```bash
# Build the Docker image
docker build -t wordle-multiplayer .

# Test locally
docker run -p 3000:3000 wordle-multiplayer

# Or use docker-compose
docker-compose up
```

### Deploy to Cloud Providers

**Google Cloud Run**:
```bash
gcloud run deploy wordle-multiplayer --source . --platform managed --region us-central1 --allow-unauthenticated
```

**AWS App Runner**: Push to ECR and deploy through App Runner console

**Azure Container Instances**: Use Azure CLI or portal

---

## ⚙️ Environment Configuration

### Required Environment Variables
```bash
PORT=3000                    # Port to run on
HOST=0.0.0.0                # Allow external connections
ENVIRONMENT=production       # Production mode
RUST_LOG=wordle_multiplayer=info  # Logging level
```

### Optional Environment Variables
```bash
MAX_ROOMS=5000              # Maximum concurrent rooms
CLEANUP_INTERVAL_HOURS=12   # How often to clean up old games
CORS_ALLOWED_ORIGINS=*      # Or specific domains for security
```

### Platform-Specific Settings

**Railway**: Automatically sets `RAILWAY_STATIC_URL` - use in CORS
**Render**: Must use port `10000`
**Heroku**: Must read `PORT` from environment
**Vercel**: Not ideal for WebSocket servers (use others)

---

## 🔒 Security Configuration

### Production Environment File
Update your `.env.production`:
```bash
PORT=3000
HOST=0.0.0.0
ENVIRONMENT=production
RUST_LOG=wordle_multiplayer=info,tower_http=warn
CORS_ALLOWED_ORIGINS=https://your-domain.com
MAX_ROOMS=5000
CLEANUP_INTERVAL_HOURS=12
ALLOWED_HOSTS=your-domain.com
```

### Custom Domain Setup (Optional)
1. **Buy a domain** from Namecheap, GoDaddy, or Cloudflare
2. **Point DNS** to your hosting provider:
   - Railway: Add CNAME to your Railway app URL
   - Render: Add custom domain in dashboard
   - DigitalOcean: Use their DNS management

3. **SSL is automatic** on all these platforms

---

## 🧪 Testing Your Deployment

### Basic Health Check
```bash
curl https://your-app.railway.app/health
```

### WebSocket Test
```bash
# Install wscat if you haven't
npm install -g wscat

# Test WebSocket connection
wscat -c wss://your-app.railway.app/ws
```

### Load Testing (Optional)
```bash
# Install Artillery for load testing
npm install -g artillery

# Create artillery-config.yml
echo "
config:
  target: 'https://your-app.railway.app'
  phases:
    - duration: 60
      arrivalRate: 10
scenarios:
  - name: Health Check
    requests:
      - get:
          url: '/health'
" > artillery-config.yml

artillery run artillery-config.yml
```

---

## 📊 Monitoring & Maintenance

### View Logs
- **Railway**: Built-in logs in dashboard
- **Render**: Logs tab in service dashboard
- **DigitalOcean**: App logs in console

### Performance Monitoring
```bash
# Check server stats
curl https://your-app.railway.app/stats

# Monitor response time
curl -w "@curl-format.txt" -s -o /dev/null https://your-app.railway.app/health
```

### Auto-Scaling
Most platforms auto-scale based on CPU/memory:
- **Railway**: Automatic
- **Render**: Automatic on paid plans
- **DigitalOcean**: Configure in app settings

---

## 🚨 Troubleshooting

### Common Issues

**WebSocket connections fail**:
- Ensure your platform supports WebSocket upgrades
- Check CORS configuration
- Verify the `/ws` endpoint is accessible

**App crashes on startup**:
- Check environment variables are set correctly
- Verify the `words/` directory is included in deployment
- Check logs for specific error messages

**Slow response times**:
- Consider upgrading to a higher-tier plan
- Add a CDN like Cloudflare
- Optimize your Rust code (check with `cargo flamegraph`)

### Platform-Specific Issues

**Railway**:
- Make sure `railway.toml` is in your root directory
- Check the build logs if deployment fails

**Render**:
- Port must be `10000` (not `3000`)
- Free tier may sleep after inactivity

**Docker**:
- Ensure all files are copied in Dockerfile
- Check that health check endpoint works

---

## 💡 Next Steps

1. **Custom Domain**: Point your own domain to the hosting service
2. **Database**: Add PostgreSQL for persistent user data
3. **Monitoring**: Set up uptime monitoring (UptimeRobot, Pingdom)
4. **CDN**: Add Cloudflare for global performance
5. **Analytics**: Track usage with simple metrics

---

## 🎯 Recommended Workflow

1. **Start with Railway** - quickest to get online
2. **Test thoroughly** - verify all features work
3. **Add custom domain** if needed
4. **Set up monitoring** for production use
5. **Scale up** as your user base grows

Your multiplayer Wordle server will be accessible worldwide within minutes! 🌍🎮
