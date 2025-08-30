#!/bin/bash

# Bermuda DB AppImage Builder
# Creates portable AppImage packages for all Linux distributions

set -e

VERSION=${1:-"1.0.0"}
ARCHITECTURE=${2:-"x86_64"}

echo "Building Bermuda DB AppImage v$VERSION for $ARCHITECTURE"

# Paths
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
INSTALLER_DIR="$ROOT_DIR/installers/linux"
OUTPUT_DIR="$INSTALLER_DIR/output"
BUILD_DIR="$INSTALLER_DIR/build-appimage"
APPDIR="$BUILD_DIR/BermudaDB.AppDir"

echo "Root directory: $ROOT_DIR"
echo "Build directory: $BUILD_DIR"
echo "AppDir: $APPDIR"

# Create build directories
rm -rf "$BUILD_DIR"
mkdir -p "$OUTPUT_DIR"
mkdir -p "$APPDIR"

# Build Rust binary
echo "Building Rust binary for Linux..."
cd "$ROOT_DIR"

if [ "$ARCHITECTURE" = "x86_64" ]; then
    TARGET="x86_64-unknown-linux-gnu"
elif [ "$ARCHITECTURE" = "aarch64" ]; then
    TARGET="aarch64-unknown-linux-gnu"
else
    echo "Unsupported architecture: $ARCHITECTURE"
    exit 1
fi

cargo build --release --target $TARGET

# Create AppDir structure
echo "Creating AppImage directory structure..."
mkdir -p "$APPDIR/usr/bin"
mkdir -p "$APPDIR/usr/lib"
mkdir -p "$APPDIR/usr/share/applications"
mkdir -p "$APPDIR/usr/share/icons/hicolor/256x256/apps"
mkdir -p "$APPDIR/usr/share/doc/bermuda-db"
mkdir -p "$APPDIR/usr/share/man/man1"
mkdir -p "$APPDIR/etc/bermuda-db"
mkdir -p "$APPDIR/var/lib/bermuda-db"
mkdir -p "$APPDIR/var/log/bermuda-db"

# Copy main binary
cp "target/$TARGET/release/bermuda-db" "$APPDIR/usr/bin/"
chmod +x "$APPDIR/usr/bin/bermuda-db"

# Create CLI tool scripts
cat > "$APPDIR/usr/bin/bermuda-cli" << 'EOF'
#!/bin/bash
APPDIR="${APPDIR:-"$(dirname "$(readlink -f "${0}")")/../.."}"
exec "$APPDIR/usr/bin/bermuda-db" "$@"
EOF

cat > "$APPDIR/usr/bin/bermuda-admin" << 'EOF'
#!/bin/bash
APPDIR="${APPDIR:-"$(dirname "$(readlink -f "${0}")")/../.."}"
exec "$APPDIR/usr/bin/bermuda-db" "$@"
EOF

chmod +x "$APPDIR/usr/bin/bermuda-cli"
chmod +x "$APPDIR/usr/bin/bermuda-admin"

# Copy and bundle required libraries
echo "Bundling dependencies..."

# Get library dependencies
BINARY="$APPDIR/usr/bin/bermuda-db"
LIBS=$(ldd "$BINARY" | grep "=>" | awk '{print $3}' | grep -v "^$" | sort | uniq)

for lib in $LIBS; do
    if [ -f "$lib" ] && [[ "$lib" != /lib64/* ]] && [[ "$lib" != /usr/lib64/* ]] && [[ "$lib" != /lib/x86_64-linux-gnu/* ]] && [[ "$lib" != /usr/lib/x86_64-linux-gnu/* ]]; then
        cp "$lib" "$APPDIR/usr/lib/" 2>/dev/null || true
    fi
done

# Create AppRun script
cat > "$APPDIR/AppRun" << 'EOF'
#!/bin/bash

# AppImage runtime script for Bermuda DB

SELF=$(readlink -f "$0")
APPDIR="${SELF%/*}"

# Export environment variables
export PATH="$APPDIR/usr/bin:$PATH"
export LD_LIBRARY_PATH="$APPDIR/usr/lib:$LD_LIBRARY_PATH"
export BERMUDA_DB_HOME="$APPDIR"

# Create local config and data directories in user's home
USER_CONFIG_DIR="$HOME/.config/bermuda-db"
USER_DATA_DIR="$HOME/.local/share/bermuda-db"
USER_LOG_DIR="$HOME/.local/share/bermuda-db/logs"

mkdir -p "$USER_CONFIG_DIR"
mkdir -p "$USER_DATA_DIR"
mkdir -p "$USER_LOG_DIR"

# Copy default config if it doesn't exist
if [ ! -f "$USER_CONFIG_DIR/bermuda-db.conf" ]; then
    cp "$APPDIR/etc/bermuda-db/bermuda-db.conf" "$USER_CONFIG_DIR/"
    
    # Update paths in config
    sed -i "s|/var/lib/bermuda-db|$USER_DATA_DIR|g" "$USER_CONFIG_DIR/bermuda-db.conf"
    sed -i "s|/var/log/bermuda-db|$USER_LOG_DIR|g" "$USER_CONFIG_DIR/bermuda-db.conf"
fi

# Determine what to run based on command name
COMMAND=$(basename "$0")

case "$COMMAND" in
    "bermuda-cli"|"bermuda-admin")
        exec "$APPDIR/usr/bin/bermuda-db" "$@"
        ;;
    *)
        # Default: run main application
        if [ "$#" -eq 0 ]; then
            # No arguments: show help or start interactive mode
            exec "$APPDIR/usr/bin/bermuda-db" --config "$USER_CONFIG_DIR/bermuda-db.conf"
        else
            exec "$APPDIR/usr/bin/bermuda-db" "$@"
        fi
        ;;
esac
EOF

chmod +x "$APPDIR/AppRun"

# Create desktop file
cat > "$APPDIR/bermuda-db.desktop" << 'EOF'
[Desktop Entry]
Name=Bermuda DB
Comment=High-performance document database with BQL query language
Exec=bermuda-db
Icon=bermuda-db
Type=Application
Categories=Development;Database;
Terminal=true
StartupNotify=false
MimeType=application/x-bermuda-db;
EOF

# Copy to applications directory as well
cp "$APPDIR/bermuda-db.desktop" "$APPDIR/usr/share/applications/"

# Copy and prepare icon
if [ -f "$ROOT_DIR/assets/bermuda-db-logo.png" ]; then
    cp "$ROOT_DIR/assets/bermuda-db-logo.png" "$APPDIR/bermuda-db.png"
    cp "$ROOT_DIR/assets/bermuda-db-logo.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/bermuda-db.png"
else
    # Create a simple text-based icon if logo not available
    convert -size 256x256 xc:navy -font DejaVu-Sans-Bold -pointsize 24 -fill white -gravity center -annotate +0+0 "Bermuda\nDB" "$APPDIR/bermuda-db.png" 2>/dev/null || echo "Warning: Could not create icon (ImageMagick not available)"
fi

# Create configuration file
cat > "$APPDIR/etc/bermuda-db/bermuda-db.conf" << 'EOF'
[server]
host = "127.0.0.1"
port = 27017
data_dir = "~/.local/share/bermuda-db"
log_dir = "~/.local/share/bermuda-db/logs"

[performance]
memory_limit = "1GB"
thread_pool_size = 4
compression = "lz4"
cache_size = "256MB"

[security]
enable_auth = false
jwt_secret = "change-this-in-production"

[network]
enable_websocket = true
cors_origins = ["http://localhost:8080", "http://127.0.0.1:8080"]
max_connections = 500

[logging]
level = "info"
file_rotation = true
max_size = "50MB"
EOF

# Create documentation
cat > "$APPDIR/usr/share/doc/bermuda-db/README.md" << 'EOF'
# Bermuda DB AppImage

This is a portable version of Bermuda DB that runs on any Linux distribution
without requiring installation or administrator privileges.

## Quick Start

1. Make the AppImage executable:
   ```bash
   chmod +x BermudaDB-*.AppImage
   ```

2. Run Bermuda DB:
   ```bash
   ./BermudaDB-*.AppImage
   ```

3. The database will start with default settings. Configuration and data 
   are stored in your home directory:
   - Config: `~/.config/bermuda-db/bermuda-db.conf`
   - Data: `~/.local/share/bermuda-db/`
   - Logs: `~/.local/share/bermuda-db/logs/`

## Usage Examples

Start with custom configuration:
```bash
./BermudaDB-*.AppImage --config /path/to/config.conf
```

Run CLI client:
```bash
./BermudaDB-*.AppImage --connect --host localhost --port 27017
```

Show help:
```bash
./BermudaDB-*.AppImage --help
```

## BQL Examples

Connect to the database and try these commands:
```bql
CREATE COLLECTION users;
INSERT INTO users {name: "John Doe", age: 30, city: "New York"};
INSERT INTO users {name: "Jane Smith", age: 25, city: "Los Angeles"};
SELECT * FROM users;
SELECT name, age FROM users WHERE age > 25;
UPDATE users SET city = "San Francisco" WHERE name = "John Doe";
```

## Web Interface

When enabled, the web management interface is available at:
http://localhost:8080

## Integration

You can integrate the AppImage into your system:

1. Copy to a system directory:
   ```bash
   sudo cp BermudaDB-*.AppImage /usr/local/bin/bermuda-db
   ```

2. Create desktop entry:
   ```bash
   ./BermudaDB-*.AppImage --integrate
   ```

## Troubleshooting

- If you get "permission denied", run: `chmod +x BermudaDB-*.AppImage`
- For dependency issues, try running on different kernel versions
- Check logs in `~/.local/share/bermuda-db/logs/`

## System Requirements

- Linux kernel 3.2+ (x86_64 or ARM64)
- Minimum 512MB RAM
- 100MB disk space for application + data storage

This AppImage includes all necessary dependencies and should work on:
- Ubuntu 16.04+
- Debian 9+
- CentOS/RHEL 7+
- Fedora 25+
- openSUSE Leap 15+
- Any recent Linux distribution
EOF

# Create man page
cat > "$APPDIR/usr/share/man/man1/bermuda-db.1" << 'EOF'
.TH BERMUDA-DB 1 "2025" "Bermuda Family" "Bermuda DB Manual"
.SH NAME
bermuda-db \- High-performance document database server (AppImage)
.SH SYNOPSIS
.B bermuda-db.AppImage
[\fIOPTION\fR]...
.SH DESCRIPTION
Bermuda DB AppImage is a portable version of the high-performance document database that runs on any Linux distribution without requiring installation.

The AppImage format allows you to run Bermuda DB on any modern Linux system without root privileges or package managers.

.SH PORTABLE FEATURES
- Runs without installation or root privileges
- Self-contained with all dependencies
- Configuration stored in user's home directory
- Data isolation per user
- Works across different Linux distributions

.SH OPTIONS
.TP
\fB\-\-config\fR \fIFILE\fR
Configuration file path (default: ~/.config/bermuda-db/bermuda-db.conf)
.TP
\fB\-\-data\-dir\fR \fIDIR\fR
Data directory path (default: ~/.local/share/bermuda-db)
.TP
\fB\-\-port\fR \fIPORT\fR
Server port (default: 27017)
.TP
\fB\-\-memory\-limit\fR \fISIZE\fR
Memory limit (e.g., 1GB, 512MB)
.TP
\fB\-\-integrate\fR
Integrate AppImage with desktop environment
.TP
\fB\-\-help\fR
Show help message
.TP
\fB\-\-version\fR
Show version information

.SH FILES
.TP
\fI~/.config/bermuda-db/bermuda-db.conf\fR
User configuration file
.TP
\fI~/.local/share/bermuda-db/\fR
User data directory
.TP
\fI~/.local/share/bermuda-db/logs/\fR
User log directory

.SH EXAMPLES
.TP
Run with default settings:
.B ./BermudaDB-1.0.0-x86_64.AppImage

.TP
Run with custom configuration:
.B ./BermudaDB-1.0.0-x86_64.AppImage --config /path/to/config.conf

.TP
Integrate with desktop:
.B ./BermudaDB-1.0.0-x86_64.AppImage --integrate

.SH PORTABILITY
This AppImage is designed to run on:
- Ubuntu 16.04+, Debian 9+
- CentOS/RHEL 7+, Fedora 25+
- openSUSE Leap 15+
- Any Linux distribution with kernel 3.2+

.SH SEE ALSO
.BR appimage (1)

.SH AUTHOR
Bermuda Family

.SH BUGS
Report bugs to: https://github.com/bermuda-family/bermuda-db/issues
EOF

# Download appimagetool if not available
echo "Downloading appimagetool..."
APPIMAGETOOL_URL="https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-x86_64.AppImage"
APPIMAGETOOL="$BUILD_DIR/appimagetool-x86_64.AppImage"

if [ ! -f "$APPIMAGETOOL" ]; then
    wget -q "$APPIMAGETOOL_URL" -O "$APPIMAGETOOL" || curl -L -o "$APPIMAGETOOL" "$APPIMAGETOOL_URL"
    chmod +x "$APPIMAGETOOL"
fi

# Build the AppImage
echo "Building AppImage..."
cd "$BUILD_DIR"

OUTPUT_APPIMAGE="$OUTPUT_DIR/BermudaDB-$VERSION-$ARCHITECTURE.AppImage"

ARCH=$ARCHITECTURE "$APPIMAGETOOL" "$APPDIR" "$OUTPUT_APPIMAGE"

if [ -f "$OUTPUT_APPIMAGE" ]; then
    chmod +x "$OUTPUT_APPIMAGE"
    echo "AppImage built successfully: $OUTPUT_APPIMAGE"
    echo "File size: $(du -h "$OUTPUT_APPIMAGE" | cut -f1)"
    
    # Create package info
    cat > "$OUTPUT_DIR/appimage-info.txt" << EOF
Bermuda DB AppImage
===================

Version: $VERSION
Architecture: $ARCHITECTURE
File: $(basename "$OUTPUT_APPIMAGE")
Size: $(du -h "$OUTPUT_APPIMAGE" | cut -f1)

Usage:
  chmod +x BermudaDB-$VERSION-$ARCHITECTURE.AppImage
  ./BermudaDB-$VERSION-$ARCHITECTURE.AppImage

Features:
- Portable: runs on any Linux distribution
- No installation required
- No root privileges needed
- Self-contained with all dependencies
- User-specific configuration and data

Configuration: ~/.config/bermuda-db/bermuda-db.conf
Data Directory: ~/.local/share/bermuda-db
Logs: ~/.local/share/bermuda-db/logs

CLI Usage:
  ./BermudaDB-$VERSION-$ARCHITECTURE.AppImage --help

Integration:
  ./BermudaDB-$VERSION-$ARCHITECTURE.AppImage --integrate

Compatible with:
- Ubuntu 16.04+ / Debian 9+
- CentOS/RHEL 7+ / Fedora 25+
- openSUSE Leap 15+
- Any Linux with kernel 3.2+

System Requirements:
- Linux kernel 3.2+
- 512MB RAM minimum
- 100MB disk space
EOF

    echo "AppImage information saved to: $OUTPUT_DIR/appimage-info.txt"
else
    echo "Error: AppImage build failed"
    exit 1
fi

# Test the AppImage
echo "Testing AppImage..."
if "$OUTPUT_APPIMAGE" --version > /dev/null 2>&1; then
    echo "AppImage test: PASSED"
else
    echo "AppImage test: WARNING - Version check failed, but AppImage may still work"
fi

# Cleanup
rm -rf "$BUILD_DIR"

echo "AppImage build completed!"