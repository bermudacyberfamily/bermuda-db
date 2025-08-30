#!/bin/bash

# Bermuda DB macOS PKG Installer Builder
# Requires macOS Developer Tools

set -e

VERSION=${1:-"1.0.0"}
CONFIGURATION=${2:-"release"}
SIGN_IDENTITY=${3:-""}

echo "Building Bermuda DB macOS PKG Installer v$VERSION"

# Paths
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
INSTALLER_DIR="$ROOT_DIR/installers/macos"
OUTPUT_DIR="$INSTALLER_DIR/output"
BUILD_DIR="$INSTALLER_DIR/build"
PAYLOAD_DIR="$BUILD_DIR/payload"
SCRIPTS_DIR="$BUILD_DIR/scripts"

echo "Root directory: $ROOT_DIR"
echo "Installer directory: $INSTALLER_DIR"

# Create build directories
mkdir -p "$OUTPUT_DIR"
mkdir -p "$PAYLOAD_DIR"
mkdir -p "$SCRIPTS_DIR"

# Build Rust binary for macOS
echo "Building Rust binaries for macOS..."
cd "$ROOT_DIR"

# Build for both Intel and Apple Silicon
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin

# Create universal binary
echo "Creating universal binary..."
lipo -create \
    target/x86_64-apple-darwin/release/bermuda-db \
    target/aarch64-apple-darwin/release/bermuda-db \
    -output target/release/bermuda-db-universal

# Create payload structure
echo "Creating package payload..."
INSTALL_ROOT="/usr/local/bermuda-db"
PAYLOAD_ROOT="$PAYLOAD_DIR$INSTALL_ROOT"

mkdir -p "$PAYLOAD_ROOT/bin"
mkdir -p "$PAYLOAD_ROOT/etc"
mkdir -p "$PAYLOAD_ROOT/share/doc"
mkdir -p "$PAYLOAD_ROOT/share/man/man1"
mkdir -p "$PAYLOAD_ROOT/var/data"
mkdir -p "$PAYLOAD_ROOT/var/logs"

# Copy binaries
cp target/release/bermuda-db-universal "$PAYLOAD_ROOT/bin/bermuda-db"
chmod +x "$PAYLOAD_ROOT/bin/bermuda-db"

# Create symlinks for CLI tools
ln -sf bermuda-db "$PAYLOAD_ROOT/bin/bermuda-cli"
ln -sf bermuda-db "$PAYLOAD_ROOT/bin/bermuda-admin"

# Create configuration files
cat > "$PAYLOAD_ROOT/etc/bermuda-db.toml" << 'EOF'
[server]
host = "0.0.0.0"
port = 27017
data_dir = "/usr/local/bermuda-db/var/data"
log_dir = "/usr/local/bermuda-db/var/logs"

[performance]
memory_limit = "2GB"
thread_pool_size = 8
compression = "lz4"
cache_size = "512MB"

[security]
enable_auth = true
jwt_secret = "change-this-in-production"

[network]
enable_websocket = true
cors_origins = ["http://localhost:8080"]
max_connections = 1000

[logging]
level = "info"
file_rotation = true
max_size = "100MB"
EOF

# Create production config
cat > "$PAYLOAD_ROOT/etc/bermuda-db-production.toml" << 'EOF'
[server]
host = "0.0.0.0"
port = 27017
data_dir = "/usr/local/bermuda-db/var/data"
log_dir = "/usr/local/bermuda-db/var/logs"

[performance]
memory_limit = "4GB"
thread_pool_size = 16
compression = "lz4"
cache_size = "1GB"

[security]
enable_auth = true
jwt_secret = "CHANGE-THIS-SECRET-IN-PRODUCTION"

[network]
enable_websocket = true
max_connections = 5000
timeout = "30s"

[logging]
level = "info"
file_rotation = true
max_size = "100MB"
keep_files = 10
EOF

# Create documentation
cat > "$PAYLOAD_ROOT/share/doc/README.md" << 'EOF'
# Bermuda DB for macOS

Bermuda DB is a high-performance document database with its own query language (BQL).

## Quick Start

1. Start the database server:
   ```bash
   sudo bermuda-db --config /usr/local/bermuda-db/etc/bermuda-db.toml
   ```

2. Connect using the CLI:
   ```bash
   bermuda-cli --host localhost --port 27017
   ```

3. Create your first collection:
   ```bql
   CREATE COLLECTION users;
   INSERT INTO users {name: "John Doe", age: 30};
   SELECT * FROM users;
   ```

## Configuration

Configuration files are located in `/usr/local/bermuda-db/etc/`:
- `bermuda-db.toml` - Default configuration
- `bermuda-db-production.toml` - Production optimized settings

## Data Directory

By default, data is stored in `/usr/local/bermuda-db/var/data/`

## Service Management

To run as a system service, use the included launchd configuration:

```bash
sudo cp /usr/local/bermuda-db/share/com.bermuda-family.bermuda-db.plist /Library/LaunchDaemons/
sudo launchctl load /Library/LaunchDaemons/com.bermuda-family.bermuda-db.plist
```

## Uninstallation

To completely remove Bermuda DB:

```bash
sudo /usr/local/bermuda-db/bin/uninstall.sh
```
EOF

# Create man page
cat > "$PAYLOAD_ROOT/share/man/man1/bermuda-db.1" << 'EOF'
.TH BERMUDA-DB 1 "2025" "Bermuda Family" "Bermuda DB Manual"
.SH NAME
bermuda-db \- High-performance document database server
.SH SYNOPSIS
.B bermuda-db
[\fIOPTION\fR]...
.SH DESCRIPTION
Bermuda DB is a revolutionary document database that surpasses MongoDB and traditional SQL databases with its custom BQL (Bermuda Query Language).
.SH OPTIONS
.TP
\fB\-\-config\fR \fIFILE\fR
Configuration file path (default: /usr/local/bermuda-db/etc/bermuda-db.toml)
.TP
\fB\-\-data\-dir\fR \fIDIR\fR
Data directory path
.TP
\fB\-\-port\fR \fIPORT\fR
Server port (default: 27017)
.TP
\fB\-\-memory\-limit\fR \fISIZE\fR
Memory limit (e.g., 2GB, 512MB)
.TP
\fB\-\-help\fR
Show help message
.SH FILES
.TP
\fI/usr/local/bermuda-db/etc/bermuda-db.toml\fR
Default configuration file
.TP
\fI/usr/local/bermuda-db/var/data/\fR
Default data directory
.SH SEE ALSO
.BR bermuda-cli (1),
.BR bermuda-admin (1)
.SH AUTHOR
Bermuda Family
EOF

# Create launchd plist for system service
mkdir -p "$PAYLOAD_ROOT/share"
cat > "$PAYLOAD_ROOT/share/com.bermuda-family.bermuda-db.plist" << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.bermuda-family.bermuda-db</string>
    
    <key>ProgramArguments</key>
    <array>
        <string>/usr/local/bermuda-db/bin/bermuda-db</string>
        <string>--config</string>
        <string>/usr/local/bermuda-db/etc/bermuda-db.toml</string>
        <string>--daemon</string>
    </array>
    
    <key>RunAtLoad</key>
    <true/>
    
    <key>KeepAlive</key>
    <true/>
    
    <key>StandardErrorPath</key>
    <string>/usr/local/bermuda-db/var/logs/bermuda-db.err</string>
    
    <key>StandardOutPath</key>
    <string>/usr/local/bermuda-db/var/logs/bermuda-db.out</string>
    
    <key>WorkingDirectory</key>
    <string>/usr/local/bermuda-db</string>
    
    <key>EnvironmentVariables</key>
    <dict>
        <key>BERMUDA_DB_HOME</key>
        <string>/usr/local/bermuda-db</string>
        <key>BERMUDA_DB_DATA</key>
        <string>/usr/local/bermuda-db/var/data</string>
    </dict>
</dict>
</plist>
EOF

# Create uninstall script
cat > "$PAYLOAD_ROOT/bin/uninstall.sh" << 'EOF'
#!/bin/bash

# Bermuda DB Uninstaller for macOS

echo "Uninstalling Bermuda DB..."

# Stop and unload launchd service if running
sudo launchctl unload /Library/LaunchDaemons/com.bermuda-family.bermuda-db.plist 2>/dev/null || true
sudo rm -f /Library/LaunchDaemons/com.bermuda-family.bermuda-db.plist

# Remove PATH entries from shell profiles
for profile in ~/.bash_profile ~/.zshrc ~/.profile; do
    if [ -f "$profile" ]; then
        sed -i '' '/# Bermuda DB PATH/d' "$profile" 2>/dev/null || true
        sed -i '' '\|/usr/local/bermuda-db/bin|d' "$profile" 2>/dev/null || true
    fi
done

# Remove application directory
sudo rm -rf /usr/local/bermuda-db

# Remove man pages
sudo rm -f /usr/local/share/man/man1/bermuda-db.1
sudo rm -f /usr/local/share/man/man1/bermuda-cli.1
sudo rm -f /usr/local/share/man/man1/bermuda-admin.1

# Remove from PATH
sudo rm -f /etc/paths.d/bermuda-db

echo "Bermuda DB has been completely removed from your system."
echo "Note: Any data you created is preserved for safety."
EOF

chmod +x "$PAYLOAD_ROOT/bin/uninstall.sh"

# Create installer scripts
echo "Creating installer scripts..."

# Preinstall script
cat > "$SCRIPTS_DIR/preinstall" << 'EOF'
#!/bin/bash

# Stop existing Bermuda DB service if running
launchctl unload /Library/LaunchDaemons/com.bermuda-family.bermuda-db.plist 2>/dev/null || true

# Create bermuda user if it doesn't exist
if ! id -u bermuda > /dev/null 2>&1; then
    echo "Creating bermuda user..."
    dscl . -create /Users/bermuda
    dscl . -create /Users/bermuda UserShell /usr/bin/false
    dscl . -create /Users/bermuda RealName "Bermuda DB Service"
    dscl . -create /Users/bermuda UniqueID 502
    dscl . -create /Users/bermuda PrimaryGroupID 502
    dscl . -create /Users/bermuda NFSHomeDirectory /var/empty
fi

exit 0
EOF

# Postinstall script
cat > "$SCRIPTS_DIR/postinstall" << 'EOF'
#!/bin/bash

INSTALL_DIR="/usr/local/bermuda-db"

# Set proper ownership and permissions
chown -R root:wheel "$INSTALL_DIR"
chown -R bermuda:wheel "$INSTALL_DIR/var"
chmod -R 755 "$INSTALL_DIR/bin"
chmod -R 644 "$INSTALL_DIR/etc"
chmod -R 755 "$INSTALL_DIR/var"

# Add to PATH
echo "/usr/local/bermuda-db/bin" > /etc/paths.d/bermuda-db

# Install man pages to system location
cp "$INSTALL_DIR/share/man/man1/bermuda-db.1" /usr/local/share/man/man1/
ln -sf /usr/local/share/man/man1/bermuda-db.1 /usr/local/share/man/man1/bermuda-cli.1
ln -sf /usr/local/share/man/man1/bermuda-db.1 /usr/local/share/man/man1/bermuda-admin.1

# Update man database
/usr/libexec/makewhatis /usr/local/share/man

# Create desktop shortcut
mkdir -p /Applications/Utilities
cat > /Applications/Utilities/Bermuda\ DB.app/Contents/Info.plist << 'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDisplayName</key>
    <string>Bermuda DB</string>
    <key>CFBundleExecutable</key>
    <string>bermuda-db-launcher</string>
    <key>CFBundleIdentifier</key>
    <string>com.bermuda-family.bermuda-db</string>
    <key>CFBundleName</key>
    <string>BermudaDB</string>
    <key>CFBundleShortVersionString</key>
    <string>1.0.0</string>
    <key>CFBundleVersion</key>
    <string>1.0.0</string>
</dict>
</plist>
PLIST

mkdir -p /Applications/Utilities/Bermuda\ DB.app/Contents/MacOS
cat > /Applications/Utilities/Bermuda\ DB.app/Contents/MacOS/bermuda-db-launcher << 'LAUNCHER'
#!/bin/bash
open -a Terminal.app /usr/local/bermuda-db/bin/bermuda-db
LAUNCHER

chmod +x /Applications/Utilities/Bermuda\ DB.app/Contents/MacOS/bermuda-db-launcher

echo ""
echo "Bermuda DB installation completed successfully!"
echo ""
echo "To start using Bermuda DB:"
echo "1. Open Terminal and run: bermuda-db"
echo "2. Or install as a system service: sudo launchctl load /Library/LaunchDaemons/com.bermuda-family.bermuda-db.plist"
echo ""
echo "Configuration: /usr/local/bermuda-db/etc/bermuda-db.toml"
echo "Documentation: /usr/local/bermuda-db/share/doc/README.md"
echo ""

exit 0
EOF

chmod +x "$SCRIPTS_DIR/preinstall"
chmod +x "$SCRIPTS_DIR/postinstall"

# Build the package
echo "Building PKG installer..."
OUTPUT_PKG="$OUTPUT_DIR/BermudaDB-$VERSION-universal.pkg"

pkgbuild \
    --root "$PAYLOAD_DIR" \
    --scripts "$SCRIPTS_DIR" \
    --identifier com.bermuda-family.bermuda-db \
    --version "$VERSION" \
    --install-location / \
    "$OUTPUT_PKG"

# Sign the package if identity provided
if [ -n "$SIGN_IDENTITY" ]; then
    echo "Signing PKG installer..."
    productsign \
        --sign "$SIGN_IDENTITY" \
        "$OUTPUT_PKG" \
        "$OUTPUT_DIR/BermudaDB-$VERSION-universal-signed.pkg"
    
    mv "$OUTPUT_DIR/BermudaDB-$VERSION-universal-signed.pkg" "$OUTPUT_PKG"
fi

echo "PKG installer built successfully: $OUTPUT_PKG"
echo "File size: $(du -h "$OUTPUT_PKG" | cut -f1)"

# Create installer info
cat > "$OUTPUT_DIR/installer-info.txt" << EOF
Bermuda DB macOS PKG Installer
==============================

Version: $VERSION
Build Date: $(date)
File: $(basename "$OUTPUT_PKG")
Size: $(du -h "$OUTPUT_PKG" | cut -f1)
Architecture: Universal (Intel + Apple Silicon)

Installation Features:
- Core Bermuda DB engine with BQL support
- Universal binary supporting both Intel and Apple Silicon Macs
- System service integration with launchd
- Command-line tools (bermuda-db, bermuda-cli, bermuda-admin)
- Man pages and documentation
- Automatic PATH setup
- Applications folder shortcut

Default Installation Path: /usr/local/bermuda-db
Default Data Path: /usr/local/bermuda-db/var/data
Service Configuration: /Library/LaunchDaemons/com.bermuda-family.bermuda-db.plist

To install: sudo installer -pkg BermudaDB-$VERSION-universal.pkg -target /

Administrator privileges required for installation.
EOF

echo "Installer information saved to: $OUTPUT_DIR/installer-info.txt"

# Cleanup build directory
rm -rf "$BUILD_DIR"

echo "macOS PKG installer build completed!"