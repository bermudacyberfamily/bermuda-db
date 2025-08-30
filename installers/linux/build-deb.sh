#!/bin/bash

# Bermuda DB Debian Package Builder
# Creates .deb packages for Ubuntu and Debian systems

set -e

VERSION=${1:-"1.0.0"}
ARCHITECTURE=${2:-"amd64"}
DISTRIBUTION=${3:-"ubuntu"}

echo "Building Bermuda DB DEB package v$VERSION for $ARCHITECTURE"

# Paths
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
INSTALLER_DIR="$ROOT_DIR/installers/linux"
OUTPUT_DIR="$INSTALLER_DIR/output"
BUILD_DIR="$INSTALLER_DIR/build-deb"
PACKAGE_NAME="bermuda-db"

echo "Root directory: $ROOT_DIR"
echo "Build directory: $BUILD_DIR"

# Create build directories
rm -rf "$BUILD_DIR"
mkdir -p "$OUTPUT_DIR"
mkdir -p "$BUILD_DIR/$PACKAGE_NAME"

# Build Rust binary
echo "Building Rust binary for Linux..."
cd "$ROOT_DIR"

if [ "$ARCHITECTURE" = "amd64" ]; then
    TARGET="x86_64-unknown-linux-gnu"
elif [ "$ARCHITECTURE" = "arm64" ]; then
    TARGET="aarch64-unknown-linux-gnu"
else
    echo "Unsupported architecture: $ARCHITECTURE"
    exit 1
fi

cargo build --release --target $TARGET

# Create Debian package structure
DEBIAN_DIR="$BUILD_DIR/$PACKAGE_NAME/DEBIAN"
mkdir -p "$DEBIAN_DIR"

# Create directory structure
PKG_ROOT="$BUILD_DIR/$PACKAGE_NAME"
mkdir -p "$PKG_ROOT/usr/bin"
mkdir -p "$PKG_ROOT/etc/bermuda-db"
mkdir -p "$PKG_ROOT/usr/lib/systemd/system"
mkdir -p "$PKG_ROOT/usr/share/doc/bermuda-db"
mkdir -p "$PKG_ROOT/usr/share/man/man1"
mkdir -p "$PKG_ROOT/var/lib/bermuda-db"
mkdir -p "$PKG_ROOT/var/log/bermuda-db"
mkdir -p "$PKG_ROOT/usr/share/applications"
mkdir -p "$PKG_ROOT/usr/share/pixmaps"

# Copy binary
cp "target/$TARGET/release/bermuda-db" "$PKG_ROOT/usr/bin/"
chmod +x "$PKG_ROOT/usr/bin/bermuda-db"

# Create CLI tool symlinks
ln -sf bermuda-db "$PKG_ROOT/usr/bin/bermuda-cli"
ln -sf bermuda-db "$PKG_ROOT/usr/bin/bermuda-admin"

# Create configuration file
cat > "$PKG_ROOT/etc/bermuda-db/bermuda-db.conf" << 'EOF'
[server]
host = "0.0.0.0"
port = 27017
data_dir = "/var/lib/bermuda-db"
log_dir = "/var/log/bermuda-db"

[performance]
memory_limit = "2GB"
thread_pool_size = 8
compression = "lz4"
cache_size = "512MB"

[security]
enable_auth = false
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

# Create systemd service file
cat > "$PKG_ROOT/usr/lib/systemd/system/bermuda-db.service" << 'EOF'
[Unit]
Description=Bermuda DB Server
Documentation=man:bermuda-db(1)
After=network.target
Wants=network.target

[Service]
Type=simple
User=bermuda-db
Group=bermuda-db
ExecStart=/usr/bin/bermuda-db --config /etc/bermuda-db/bermuda-db.conf --daemon
ExecReload=/bin/kill -HUP $MAINPID
Restart=always
RestartSec=5
StandardOutput=journal
StandardError=journal
SyslogIdentifier=bermuda-db
KillMode=mixed
TimeoutStopSec=30

# Security settings
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/bermuda-db /var/log/bermuda-db
ProtectKernelTunables=true
ProtectKernelModules=true
ProtectControlGroups=true

# Environment
Environment=BERMUDA_DB_HOME=/usr
Environment=BERMUDA_DB_DATA=/var/lib/bermuda-db

[Install]
WantedBy=multi-user.target
EOF

# Create man page
cat > "$PKG_ROOT/usr/share/man/man1/bermuda-db.1" << 'EOF'
.TH BERMUDA-DB 1 "2025" "Bermuda Family" "Bermuda DB Manual"
.SH NAME
bermuda-db \- High-performance document database server
.SH SYNOPSIS
.B bermuda-db
[\fIOPTION\fR]...
.SH DESCRIPTION
Bermuda DB is a revolutionary document database that surpasses MongoDB and traditional SQL databases with its custom BQL (Bermuda Query Language).

Features include:
- High-performance document storage with advanced indexing
- Custom BQL query language superior to SQL and MongoDB queries
- Multi-threaded architecture with async I/O
- Built-in compression and caching
- WebSocket support for real-time applications
- REST API for easy integration

.SH OPTIONS
.TP
\fB\-\-config\fR \fIFILE\fR
Configuration file path (default: /etc/bermuda-db/bermuda-db.conf)
.TP
\fB\-\-data\-dir\fR \fIDIR\fR
Data directory path (default: /var/lib/bermuda-db)
.TP
\fB\-\-port\fR \fIPORT\fR
Server port (default: 27017)
.TP
\fB\-\-memory\-limit\fR \fISIZE\fR
Memory limit (e.g., 2GB, 512MB)
.TP
\fB\-\-daemon\fR
Run as daemon (background process)
.TP
\fB\-\-help\fR
Show help message
.TP
\fB\-\-version\fR
Show version information

.SH FILES
.TP
\fI/etc/bermuda-db/bermuda-db.conf\fR
Main configuration file
.TP
\fI/var/lib/bermuda-db/\fR
Default data directory
.TP
\fI/var/log/bermuda-db/\fR
Default log directory
.TP
\fI/usr/lib/systemd/system/bermuda-db.service\fR
systemd service configuration

.SH EXAMPLES
.TP
Start the database server:
.B bermuda-db --config /etc/bermuda-db/bermuda-db.conf

.TP
Start with custom data directory:
.B bermuda-db --data-dir /custom/path

.TP
Using systemd:
.B systemctl start bermuda-db
.br
.B systemctl enable bermuda-db

.SH SEE ALSO
.BR bermuda-cli (1),
.BR bermuda-admin (1),
.BR systemctl (1)

.SH AUTHOR
Bermuda Family

.SH BUGS
Report bugs to: https://github.com/bermuda-family/bermuda-db/issues
EOF

# Create documentation
cat > "$PKG_ROOT/usr/share/doc/bermuda-db/README.Debian" << 'EOF'
Bermuda DB for Debian/Ubuntu
=============================

This package provides Bermuda DB, a high-performance document database with
its own query language (BQL).

Quick Start
-----------

1. Start the service:
   sudo systemctl start bermuda-db
   sudo systemctl enable bermuda-db

2. Connect using the CLI:
   bermuda-cli --host localhost --port 27017

3. Create your first collection:
   CREATE COLLECTION users;
   INSERT INTO users {name: "John Doe", age: 30};
   SELECT * FROM users;

Configuration
-------------

Configuration file: /etc/bermuda-db/bermuda-db.conf
Data directory: /var/lib/bermuda-db
Log directory: /var/log/bermuda-db

The service runs as user 'bermuda-db' for security.

Web Interface
-------------

When enabled, the web management interface is available at:
http://localhost:8080

Security Notes
--------------

- Authentication is disabled by default for development
- Change the JWT secret in production: /etc/bermuda-db/bermuda-db.conf
- Enable authentication for production use
- Consider firewall rules to restrict access

For more information, see the man page: man bermuda-db
EOF

# Copy logo if available
if [ -f "$ROOT_DIR/assets/bermuda-db-logo.png" ]; then
    cp "$ROOT_DIR/assets/bermuda-db-logo.png" "$PKG_ROOT/usr/share/pixmaps/bermuda-db.png"
fi

# Create desktop file
cat > "$PKG_ROOT/usr/share/applications/bermuda-db.desktop" << 'EOF'
[Desktop Entry]
Name=Bermuda DB
Comment=High-performance document database server
Exec=bermuda-db
Icon=bermuda-db
Terminal=true
Type=Application
Categories=Development;Database;
StartupNotify=false
EOF

# Create control file
INSTALLED_SIZE=$(du -sk "$PKG_ROOT" | cut -f1)

cat > "$DEBIAN_DIR/control" << EOF
Package: $PACKAGE_NAME
Version: $VERSION
Section: database
Priority: optional
Architecture: $ARCHITECTURE
Depends: libc6 (>= 2.17), libssl3 | libssl1.1, adduser
Recommends: logrotate
Suggests: nginx, apache2
Maintainer: Bermuda Family <dev@bermuda-family.com>
Installed-Size: $INSTALLED_SIZE
Homepage: https://github.com/bermuda-family/bermuda-db
Description: High-performance document database with BQL
 Bermuda DB is a revolutionary document database that surpasses MongoDB
 and traditional SQL databases. It features:
 .
  * Custom BQL (Bermuda Query Language) superior to SQL and MongoDB queries
  * High-performance document storage with advanced indexing
  * Multi-threaded architecture with async I/O
  * Built-in compression (LZ4) and intelligent caching
  * WebSocket support for real-time applications
  * Comprehensive REST API for easy integration
  * Professional web management interface
 .
 Perfect for modern applications requiring high performance, flexibility,
 and advanced querying capabilities.
EOF

# Create preinst script
cat > "$DEBIAN_DIR/preinst" << 'EOF'
#!/bin/bash
set -e

# Create bermuda-db user and group
if ! getent group bermuda-db >/dev/null; then
    addgroup --system bermuda-db
fi

if ! getent passwd bermuda-db >/dev/null; then
    adduser --system --group bermuda-db \
            --home /var/lib/bermuda-db \
            --shell /bin/false \
            --gecos "Bermuda DB Server" \
            bermuda-db
fi

# Stop service if upgrading
if [ "$1" = "upgrade" ]; then
    if systemctl is-active --quiet bermuda-db; then
        systemctl stop bermuda-db
    fi
fi

exit 0
EOF

# Create postinst script
cat > "$DEBIAN_DIR/postinst" << 'EOF'
#!/bin/bash
set -e

# Set proper ownership and permissions
chown -R bermuda-db:bermuda-db /var/lib/bermuda-db
chown -R bermuda-db:bermuda-db /var/log/bermuda-db
chmod 750 /var/lib/bermuda-db
chmod 750 /var/log/bermuda-db

# Set config file permissions
chown root:bermuda-db /etc/bermuda-db/bermuda-db.conf
chmod 640 /etc/bermuda-db/bermuda-db.conf

# Reload systemd and start service
systemctl daemon-reload

if [ "$1" = "configure" ]; then
    echo "Bermuda DB installation completed successfully!"
    echo ""
    echo "To start the service:"
    echo "  sudo systemctl start bermuda-db"
    echo "  sudo systemctl enable bermuda-db"
    echo ""
    echo "To connect with CLI:"
    echo "  bermuda-cli --host localhost --port 27017"
    echo ""
    echo "Configuration: /etc/bermuda-db/bermuda-db.conf"
    echo "Data directory: /var/lib/bermuda-db"
    echo "Log directory: /var/log/bermuda-db"
    echo ""
    echo "Web interface will be available at http://localhost:8080"
fi

exit 0
EOF

# Create prerm script
cat > "$DEBIAN_DIR/prerm" << 'EOF'
#!/bin/bash
set -e

if [ "$1" = "remove" ]; then
    # Stop and disable service
    if systemctl is-active --quiet bermuda-db; then
        systemctl stop bermuda-db
    fi
    
    if systemctl is-enabled --quiet bermuda-db; then
        systemctl disable bermuda-db
    fi
fi

exit 0
EOF

# Create postrm script
cat > "$DEBIAN_DIR/postrm" << 'EOF'
#!/bin/bash
set -e

if [ "$1" = "purge" ]; then
    # Remove user and group
    if getent passwd bermuda-db >/dev/null; then
        deluser bermuda-db
    fi
    
    if getent group bermuda-db >/dev/null; then
        delgroup bermuda-db
    fi
    
    # Remove data directory (ask user first)
    if [ -d /var/lib/bermuda-db ]; then
        echo "Data directory /var/lib/bermuda-db still exists."
        echo "Remove it manually if you want to delete all data:"
        echo "  sudo rm -rf /var/lib/bermuda-db"
    fi
    
    # Remove log directory
    rm -rf /var/log/bermuda-db
fi

systemctl daemon-reload

exit 0
EOF

# Make scripts executable
chmod +x "$DEBIAN_DIR/preinst"
chmod +x "$DEBIAN_DIR/postinst"
chmod +x "$DEBIAN_DIR/prerm"
chmod +x "$DEBIAN_DIR/postrm"

# Compress man page
gzip -9 "$PKG_ROOT/usr/share/man/man1/bermuda-db.1"

# Create changelog
mkdir -p "$PKG_ROOT/usr/share/doc/bermuda-db"
cat > "$PKG_ROOT/usr/share/doc/bermuda-db/changelog.Debian" << EOF
bermuda-db ($VERSION) unstable; urgency=medium

  * Initial release of Bermuda DB
  * High-performance document database with BQL support
  * SystemD integration with proper security settings
  * Web management interface
  * Comprehensive CLI tools

 -- Bermuda Family <dev@bermuda-family.com>  $(date -R)
EOF

gzip -9 "$PKG_ROOT/usr/share/doc/bermuda-db/changelog.Debian"

# Create copyright file
cat > "$PKG_ROOT/usr/share/doc/bermuda-db/copyright" << 'EOF'
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: bermuda-db
Upstream-Contact: Bermuda Family <dev@bermuda-family.com>
Source: https://github.com/bermuda-family/bermuda-db

Files: *
Copyright: 2025 Bermuda Family
License: Apache-2.0

License: Apache-2.0
 Licensed under the Apache License, Version 2.0 (the "License");
 you may not use this file except in compliance with the License.
 You may obtain a copy of the License at
 .
 http://www.apache.org/licenses/LICENSE-2.0
 .
 Unless required by applicable law or agreed to in writing, software
 distributed under the License is distributed on an "AS IS" BASIS,
 WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 See the License for the specific language governing permissions and
 limitations under the License.
 .
 On Debian systems, the complete text of the Apache version 2.0 license
 can be found in "/usr/share/common-licenses/Apache-2.0".
EOF

# Build the package
echo "Building DEB package..."
cd "$BUILD_DIR"
dpkg-deb --build --root-owner-group "$PACKAGE_NAME"

# Move to output directory
OUTPUT_DEB="$OUTPUT_DIR/bermuda-db_${VERSION}_${ARCHITECTURE}.deb"
mv "$PACKAGE_NAME.deb" "$OUTPUT_DEB"

echo "DEB package built successfully: $OUTPUT_DEB"
echo "Package size: $(du -h "$OUTPUT_DEB" | cut -f1)"

# Create package info
cat > "$OUTPUT_DIR/deb-package-info.txt" << EOF
Bermuda DB Debian Package
=========================

Version: $VERSION
Architecture: $ARCHITECTURE
File: $(basename "$OUTPUT_DEB")
Size: $(du -h "$OUTPUT_DEB" | cut -f1)

Installation:
  sudo dpkg -i bermuda-db_${VERSION}_${ARCHITECTURE}.deb
  sudo apt-get install -f  # Fix dependencies if needed

Or add to repository and install:
  sudo apt update
  sudo apt install bermuda-db

Service Management:
  sudo systemctl start bermuda-db
  sudo systemctl enable bermuda-db
  sudo systemctl status bermuda-db

Configuration: /etc/bermuda-db/bermuda-db.conf
Data Directory: /var/lib/bermuda-db
Logs: /var/log/bermuda-db and journalctl -u bermuda-db

CLI Usage:
  bermuda-cli --host localhost --port 27017

Web Interface: http://localhost:8080 (when enabled)

Package includes:
- Main binary: /usr/bin/bermuda-db
- CLI tools: /usr/bin/bermuda-cli, /usr/bin/bermuda-admin
- SystemD service: bermuda-db.service
- Man pages: man bermuda-db
- Desktop integration
EOF

echo "Package information saved to: $OUTPUT_DIR/deb-package-info.txt"

# Cleanup
rm -rf "$BUILD_DIR"

echo "Debian package build completed!"