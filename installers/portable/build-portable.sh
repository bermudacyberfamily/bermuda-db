#!/bin/bash

# Bermuda DB Portable Executables Builder
# Creates portable binaries for all major platforms

set -e

VERSION=${1:-"1.0.0"}
BUILD_TYPE=${2:-"release"}

echo "Building Bermuda DB portable executables v$VERSION"

# Paths
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PORTABLE_DIR="$ROOT_DIR/installers/portable"
OUTPUT_DIR="$PORTABLE_DIR/output"

echo "Root directory: $ROOT_DIR"
echo "Portable directory: $PORTABLE_DIR"

# Create output directory
rm -rf "$OUTPUT_DIR"
mkdir -p "$OUTPUT_DIR"

cd "$ROOT_DIR"

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "Error: Rust/Cargo is not installed"
    exit 1
fi

# Install cross-compilation targets
echo "Installing cross-compilation targets..."
TARGETS=(
    "x86_64-unknown-linux-gnu"
    "aarch64-unknown-linux-gnu"
    "x86_64-unknown-linux-musl"
    "aarch64-unknown-linux-musl"
    "x86_64-pc-windows-gnu"
    "x86_64-apple-darwin"
    "aarch64-apple-darwin"
    "x86_64-unknown-freebsd"
    "aarch64-unknown-freebsd"
)

for target in "${TARGETS[@]}"; do
    echo "Installing target: $target"
    rustup target add "$target" || echo "Warning: Failed to add target $target"
done

# Install cross compilation tool if not available
if ! command -v cross &> /dev/null; then
    echo "Installing cross compilation tool..."
    cargo install cross --git https://github.com/cross-rs/cross || true
fi

# Build function
build_target() {
    local target=$1
    local target_dir=$2
    local exe_suffix=$3
    
    echo ""
    echo "Building for target: $target"
    echo "Output directory: $target_dir"
    
    mkdir -p "$target_dir"
    
    # Try cross first, then fallback to cargo
    if command -v cross &> /dev/null && [ "$target" != "x86_64-unknown-linux-gnu" ]; then
        cross build --$BUILD_TYPE --target "$target" || cargo build --$BUILD_TYPE --target "$target" || {
            echo "Warning: Failed to build for $target"
            return 1
        }
    else
        cargo build --$BUILD_TYPE --target "$target" || {
            echo "Warning: Failed to build for $target"
            return 1
        }
    fi
    
    # Copy binary
    local binary_path="target/$target/$BUILD_TYPE/bermuda-db$exe_suffix"
    if [ -f "$binary_path" ]; then
        cp "$binary_path" "$target_dir/"
        echo "✓ Binary built: $target_dir/bermuda-db$exe_suffix"
    else
        echo "✗ Binary not found: $binary_path"
        return 1
    fi
    
    # Create CLI tool symlinks/copies
    if [ "$exe_suffix" = ".exe" ]; then
        cp "$target_dir/bermuda-db.exe" "$target_dir/bermuda-cli.exe"
        cp "$target_dir/bermuda-db.exe" "$target_dir/bermuda-admin.exe"
    else
        ln -sf bermuda-db "$target_dir/bermuda-cli"
        ln -sf bermuda-db "$target_dir/bermuda-admin"
    fi
    
    return 0
}

echo ""
echo "=== Building Portable Executables ==="

# Linux x86_64 (GNU)
if build_target "x86_64-unknown-linux-gnu" "$OUTPUT_DIR/linux-x86_64-gnu" ""; then
    echo "✓ Linux x86_64 (GNU) build successful"
else
    echo "✗ Linux x86_64 (GNU) build failed"
fi

# Linux x86_64 (musl - static)
if build_target "x86_64-unknown-linux-musl" "$OUTPUT_DIR/linux-x86_64-musl" ""; then
    echo "✓ Linux x86_64 (musl/static) build successful"
else
    echo "✗ Linux x86_64 (musl/static) build failed"
fi

# Linux ARM64 (GNU)
if build_target "aarch64-unknown-linux-gnu" "$OUTPUT_DIR/linux-aarch64-gnu" ""; then
    echo "✓ Linux ARM64 (GNU) build successful"
else
    echo "✗ Linux ARM64 (GNU) build failed"
fi

# Linux ARM64 (musl - static)
if build_target "aarch64-unknown-linux-musl" "$OUTPUT_DIR/linux-aarch64-musl" ""; then
    echo "✓ Linux ARM64 (musl/static) build successful"
else
    echo "✗ Linux ARM64 (musl/static) build failed"
fi

# Windows x86_64
if build_target "x86_64-pc-windows-gnu" "$OUTPUT_DIR/windows-x86_64" ".exe"; then
    echo "✓ Windows x86_64 build successful"
else
    echo "✗ Windows x86_64 build failed"
fi

# macOS x86_64 (Intel)
if build_target "x86_64-apple-darwin" "$OUTPUT_DIR/macos-x86_64" ""; then
    echo "✓ macOS x86_64 (Intel) build successful"
else
    echo "✗ macOS x86_64 (Intel) build failed"
fi

# macOS ARM64 (Apple Silicon)
if build_target "aarch64-apple-darwin" "$OUTPUT_DIR/macos-aarch64" ""; then
    echo "✓ macOS ARM64 (Apple Silicon) build successful"
else
    echo "✗ macOS ARM64 (Apple Silicon) build failed"
fi

# FreeBSD x86_64
if build_target "x86_64-unknown-freebsd" "$OUTPUT_DIR/freebsd-x86_64" ""; then
    echo "✓ FreeBSD x86_64 build successful"
else
    echo "✗ FreeBSD x86_64 build failed"
fi

# FreeBSD ARM64
if build_target "aarch64-unknown-freebsd" "$OUTPUT_DIR/freebsd-aarch64" ""; then
    echo "✓ FreeBSD ARM64 build successful"
else
    echo "✗ FreeBSD ARM64 build failed"
fi

echo ""
echo "=== Creating Portable Packages ==="

# Create portable packages for each platform
create_portable_package() {
    local platform=$1
    local binary_dir="$OUTPUT_DIR/$platform"
    local package_dir="$OUTPUT_DIR/BermudaDB-$VERSION-$platform"
    
    if [ ! -d "$binary_dir" ]; then
        echo "Warning: Binary directory not found for $platform"
        return 1
    fi
    
    echo "Creating package for $platform..."
    
    # Create package directory
    mkdir -p "$package_dir/bin"
    mkdir -p "$package_dir/config"
    mkdir -p "$package_dir/data"
    mkdir -p "$package_dir/logs"
    mkdir -p "$package_dir/docs"
    
    # Copy binaries
    cp "$binary_dir"/* "$package_dir/bin/"
    
    # Copy configuration
    cat > "$package_dir/config/bermuda-db.toml" << 'EOF'
[server]
host = "127.0.0.1"
port = 27017
data_dir = "./data"
log_dir = "./logs"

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
cors_origins = ["http://localhost:8080"]
max_connections = 500

[logging]
level = "info"
file_rotation = true
max_size = "100MB"
EOF
    
    # Copy assets if available
    if [ -d "$ROOT_DIR/assets" ]; then
        cp -r "$ROOT_DIR/assets" "$package_dir/"
    fi
    
    # Create startup scripts
    if [[ "$platform" == windows* ]]; then
        # Windows batch file
        cat > "$package_dir/start.bat" << 'EOF'
@echo off
echo Starting Bermuda DB...
cd /d "%~dp0"
bin\bermuda-db.exe --config config\bermuda-db.toml
pause
EOF
        
        cat > "$package_dir/start-background.bat" << 'EOF'
@echo off
echo Starting Bermuda DB in background...
cd /d "%~dp0"
start /B bin\bermuda-db.exe --config config\bermuda-db.toml
echo Bermuda DB started. Check logs directory for output.
pause
EOF
    else
        # Unix shell script
        cat > "$package_dir/start.sh" << 'EOF'
#!/bin/bash
echo "Starting Bermuda DB..."
cd "$(dirname "$0")"
./bin/bermuda-db --config config/bermuda-db.toml
EOF
        
        cat > "$package_dir/start-background.sh" << 'EOF'
#!/bin/bash
echo "Starting Bermuda DB in background..."
cd "$(dirname "$0")"
nohup ./bin/bermuda-db --config config/bermuda-db.toml > logs/bermuda-db.out 2>&1 &
echo "Bermuda DB started. Check logs/bermuda-db.out for output."
echo "PID: $!"
echo "$!" > bermuda-db.pid
EOF
        
        chmod +x "$package_dir/start.sh"
        chmod +x "$package_dir/start-background.sh"
    fi
    
    # Create README
    cat > "$package_dir/README.txt" << EOF
Bermuda DB Portable v$VERSION
============================

This is a portable version of Bermuda DB that runs without installation.

Quick Start:
-----------

1. Run the database:
   Windows: Double-click start.bat
   Linux/macOS: ./start.sh

2. Connect to the database:
   Host: localhost
   Port: 27017

3. Web interface:
   http://localhost:8080

4. CLI tools:
   ./bin/bermuda-cli --host localhost --port 27017

Configuration:
--------------
Edit config/bermuda-db.toml to customize settings.

Data Storage:
-------------
Database files are stored in the data/ directory.
Logs are stored in the logs/ directory.

BQL Examples:
-------------
CREATE COLLECTION users;
INSERT INTO users {name: "John", age: 30};
SELECT * FROM users;

For more information, visit: https://bermuda-db.com
EOF
    
    # Create archive
    cd "$OUTPUT_DIR"
    if command -v tar &> /dev/null; then
        tar -czf "BermudaDB-$VERSION-$platform.tar.gz" "BermudaDB-$VERSION-$platform"
        echo "✓ Created: BermudaDB-$VERSION-$platform.tar.gz"
    fi
    
    if command -v zip &> /dev/null; then
        zip -r "BermudaDB-$VERSION-$platform.zip" "BermudaDB-$VERSION-$platform" > /dev/null
        echo "✓ Created: BermudaDB-$VERSION-$platform.zip"
    fi
    
    cd "$ROOT_DIR"
    return 0
}

# Create packages for all successful builds
for dir in "$OUTPUT_DIR"/*; do
    if [ -d "$dir" ] && [[ "$(basename "$dir")" != "BermudaDB-"* ]]; then
        platform=$(basename "$dir")
        create_portable_package "$platform"
    fi
done

echo ""
echo "=== Creating Universal Installer ==="

# Create a universal installer script
cat > "$OUTPUT_DIR/install.sh" << 'EOF'
#!/bin/bash

# Bermuda DB Universal Installer
# Automatically detects platform and installs appropriate binary

set -e

VERSION="VERSION_PLACEHOLDER"
BASE_URL="https://releases.bermuda-db.com/v$VERSION"

# Detect platform
detect_platform() {
    local os=$(uname -s | tr '[:upper:]' '[:lower:]')
    local arch=$(uname -m)
    
    case "$os" in
        linux*)
            case "$arch" in
                x86_64|amd64) echo "linux-x86_64-musl" ;;
                aarch64|arm64) echo "linux-aarch64-musl" ;;
                *) echo "unsupported" ;;
            esac
            ;;
        darwin*)
            case "$arch" in
                x86_64) echo "macos-x86_64" ;;
                arm64) echo "macos-aarch64" ;;
                *) echo "unsupported" ;;
            esac
            ;;
        freebsd*)
            case "$arch" in
                x86_64|amd64) echo "freebsd-x86_64" ;;
                aarch64|arm64) echo "freebsd-aarch64" ;;
                *) echo "unsupported" ;;
            esac
            ;;
        *) echo "unsupported" ;;
    esac
}

# Main installation
main() {
    echo "Bermuda DB Universal Installer v$VERSION"
    echo "========================================"
    echo ""
    
    PLATFORM=$(detect_platform)
    if [ "$PLATFORM" = "unsupported" ]; then
        echo "Error: Unsupported platform $(uname -s)/$(uname -m)"
        echo "Please download manually from: https://bermuda-db.com/downloads"
        exit 1
    fi
    
    echo "Detected platform: $PLATFORM"
    
    INSTALL_DIR=${BERMUDA_INSTALL_DIR:-"/usr/local/bermuda-db"}
    DOWNLOAD_URL="$BASE_URL/BermudaDB-$VERSION-$PLATFORM.tar.gz"
    
    echo "Installing to: $INSTALL_DIR"
    echo "Download URL: $DOWNLOAD_URL"
    echo ""
    
    # Check if we need sudo
    if [ ! -w "$(dirname "$INSTALL_DIR")" ]; then
        echo "Administrator privileges required for installation."
        SUDO="sudo"
    else
        SUDO=""
    fi
    
    # Create install directory
    $SUDO mkdir -p "$INSTALL_DIR"
    
    # Download and extract
    echo "Downloading Bermuda DB..."
    if command -v curl &> /dev/null; then
        curl -L "$DOWNLOAD_URL" | $SUDO tar -xz -C "$INSTALL_DIR" --strip-components=1
    elif command -v wget &> /dev/null; then
        wget -O- "$DOWNLOAD_URL" | $SUDO tar -xz -C "$INSTALL_DIR" --strip-components=1
    else
        echo "Error: curl or wget required for installation"
        exit 1
    fi
    
    # Make binaries executable
    $SUDO chmod +x "$INSTALL_DIR/bin"/*
    
    # Add to PATH
    if [ -d "/etc/profile.d" ]; then
        echo 'export PATH="/usr/local/bermuda-db/bin:$PATH"' | $SUDO tee /etc/profile.d/bermuda-db.sh
    fi
    
    # Create systemd service (Linux only)
    if [ "$(uname -s)" = "Linux" ] && [ -d "/etc/systemd/system" ]; then
        $SUDO tee /etc/systemd/system/bermuda-db.service > /dev/null << SERVICE_EOF
[Unit]
Description=Bermuda DB Server
After=network.target

[Service]
Type=simple
User=bermuda-db
Group=bermuda-db
ExecStart=$INSTALL_DIR/bin/bermuda-db --config $INSTALL_DIR/config/bermuda-db.toml
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
SERVICE_EOF
        
        echo "Created systemd service: bermuda-db.service"
    fi
    
    echo ""
    echo "Installation completed successfully!"
    echo ""
    echo "To start Bermuda DB:"
    echo "  $INSTALL_DIR/start.sh"
    echo ""
    echo "To connect:"
    echo "  $INSTALL_DIR/bin/bermuda-cli --host localhost --port 27017"
    echo ""
    echo "Web interface:"
    echo "  http://localhost:8080"
    echo ""
    echo "Configuration:"
    echo "  $INSTALL_DIR/config/bermuda-db.toml"
}

main "$@"
EOF

# Replace version placeholder
sed -i "s/VERSION_PLACEHOLDER/$VERSION/g" "$OUTPUT_DIR/install.sh"
chmod +x "$OUTPUT_DIR/install.sh"

echo ""
echo "=== Build Summary ==="

# Create build summary
cat > "$OUTPUT_DIR/build-summary.txt" << EOF
Bermuda DB Portable Build Summary
=================================

Version: $VERSION
Build Type: $BUILD_TYPE
Build Date: $(date)

Generated Files:
EOF

find "$OUTPUT_DIR" -type f \( -name "*.tar.gz" -o -name "*.zip" \) | sort | while read file; do
    echo "  $(basename "$file") ($(du -h "$file" | cut -f1))" >> "$OUTPUT_DIR/build-summary.txt"
done

cat >> "$OUTPUT_DIR/build-summary.txt" << EOF

Installation:
=============

Universal Installer:
  curl -sSL https://install.bermuda-db.com | bash
  # or
  wget -qO- https://install.bermuda-db.com | bash

Manual Installation:
  1. Download appropriate package for your platform
  2. Extract to desired location
  3. Run start.sh (Unix) or start.bat (Windows)

Platform Support:
=================

Linux:
  - x86_64 (Intel/AMD 64-bit)
  - aarch64 (ARM 64-bit)
  - Static musl builds available (no dependencies)

macOS:
  - x86_64 (Intel Macs)
  - aarch64 (Apple Silicon Macs)

Windows:
  - x86_64 (64-bit Windows)

FreeBSD:
  - x86_64 (Intel/AMD 64-bit)
  - aarch64 (ARM 64-bit)

Total Packages: $(find "$OUTPUT_DIR" -name "*.tar.gz" -o -name "*.zip" | wc -l)
Total Size: $(du -sh "$OUTPUT_DIR" | cut -f1)
EOF

echo "Created build summary: $OUTPUT_DIR/build-summary.txt"

# Display final results
echo ""
echo "Portable executables built successfully!"
echo ""
echo "Available packages:"
find "$OUTPUT_DIR" -name "*.tar.gz" -o -name "*.zip" | sort | while read file; do
    echo "  $(basename "$file") ($(du -h "$file" | cut -f1))"
done

echo ""
echo "Universal installer: $OUTPUT_DIR/install.sh"
echo "Build summary: $OUTPUT_DIR/build-summary.txt"