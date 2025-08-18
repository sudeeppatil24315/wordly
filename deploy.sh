#!/bin/bash

set -e

# Configuration
PROJECT_NAME="wordle-multiplayer"
DEPLOY_DIR="/opt/$PROJECT_NAME"
SERVICE_NAME="$PROJECT_NAME.service"
BACKUP_DIR="/opt/backups/$PROJECT_NAME"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

log() {
    echo -e "${GREEN}[$(date +'%Y-%m-%d %H:%M:%S')] $1${NC}"
}

warn() {
    echo -e "${YELLOW}[$(date +'%Y-%m-%d %H:%M:%S')] WARNING: $1${NC}"
}

error() {
    echo -e "${RED}[$(date +'%Y-%m-%d %H:%M:%S')] ERROR: $1${NC}"
    exit 1
}

# Check if running as root
if [[ $EUID -ne 0 ]]; then
   error "This script must be run as root"
fi

# Check if the service exists and stop it
if systemctl is-active --quiet $SERVICE_NAME; then
    log "Stopping $SERVICE_NAME..."
    systemctl stop $SERVICE_NAME
fi

# Create backup if current deployment exists
if [ -d "$DEPLOY_DIR" ]; then
    log "Creating backup..."
    mkdir -p $BACKUP_DIR
    cp -r $DEPLOY_DIR "$BACKUP_DIR/backup-$(date +%Y%m%d-%H%M%S)"
    
    # Keep only the last 5 backups
    ls -t $BACKUP_DIR | tail -n +6 | xargs -r -I {} rm -rf "$BACKUP_DIR/{}"
fi

# Create deployment directory
log "Creating deployment directory..."
mkdir -p $DEPLOY_DIR
mkdir -p $DEPLOY_DIR/logs

# Copy files (assuming we're running from the project directory)
log "Copying application files..."
cp target/release/$PROJECT_NAME $DEPLOY_DIR/
cp -r words $DEPLOY_DIR/
cp .env.production $DEPLOY_DIR/
cp $SERVICE_NAME /etc/systemd/system/

# Set proper permissions
log "Setting permissions..."
chown -R www-data:www-data $DEPLOY_DIR
chmod +x $DEPLOY_DIR/$PROJECT_NAME
chmod 600 $DEPLOY_DIR/.env.production

# Reload systemd and start the service
log "Starting service..."
systemctl daemon-reload
systemctl enable $SERVICE_NAME
systemctl start $SERVICE_NAME

# Wait a moment and check service status
sleep 2
if systemctl is-active --quiet $SERVICE_NAME; then
    log "✅ Deployment successful! Service is running."
    
    # Show service status
    systemctl status $SERVICE_NAME --no-pager
else
    error "❌ Service failed to start. Check logs with: journalctl -u $SERVICE_NAME"
fi

log "🚀 Deployment complete!"
log "📊 Check status: systemctl status $SERVICE_NAME"
log "📋 View logs: journalctl -u $SERVICE_NAME -f"
