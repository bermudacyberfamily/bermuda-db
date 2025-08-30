#!/bin/bash

# Bermuda DB Master Installer Builder
# Builds all installer types for all platforms

set -e

VERSION=${1:-"1.0.0"}
SKIP_TESTS=${2:-"false"}

echo "Building ALL Bermuda DB installers v$VERSION"
echo "============================================"
echo ""

# Paths
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INSTALLERS_DIR="$ROOT_DIR/installers"
OUTPUT_ROOT="$ROOT_DIR/releases/v$VERSION"

echo "Root directory: $ROOT_DIR"
echo "Output directory: $OUTPUT_ROOT"

# Create release directory
mkdir -p "$OUTPUT_ROOT"

# Test core functionality first (if not skipped)
if [ "$SKIP_TESTS" != "true" ]; then
    echo ""
    echo "=== Running Tests ==="
    
    if command -v cargo &> /dev/null; then
        echo "Running Rust tests..."
        cd "$ROOT_DIR"
        cargo test || {
            echo "Error: Tests failed. Fix tests before building installers."
            exit 1
        }
        echo "✓ All tests passed"
    else
        echo "Warning: Cargo not found, skipping tests"
    fi
fi

echo ""
echo "=== Building Core Binaries ==="

# Build core Rust binaries first
cd "$ROOT_DIR"
if command -v cargo &> /dev/null; then
    echo "Building release binaries..."
    cargo build --release
    echo "✓ Core binaries built"
else
    echo "Error: Cargo/Rust not installed"
    exit 1
fi

# Track build results
declare -A BUILD_RESULTS

# Function to run build and track results
run_build() {
    local name=$1
    local command=$2
    local output_source=$3
    local output_dest="$OUTPUT_ROOT/$4"
    
    echo ""
    echo "=== $name ==="
    
    if eval "$command"; then
        BUILD_RESULTS["$name"]="SUCCESS"
        echo "✓ $name completed successfully"
        
        # Copy outputs if specified
        if [ -n "$output_source" ] && [ -d "$output_source" ]; then
            mkdir -p "$(dirname "$output_dest")"
            cp -r "$output_source"/* "$output_dest/" 2>/dev/null || true
            echo "✓ Files copied to $output_dest"
        fi
    else
        BUILD_RESULTS["$name"]="FAILED"
        echo "✗ $name failed"
    fi
}

# Build Windows MSI Installer
if command -v powershell &> /dev/null || [ -f "/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe" ]; then
    run_build "Windows MSI Installer" \
        "cd '$INSTALLERS_DIR/windows' && powershell -ExecutionPolicy Bypass -File build-msi.ps1 $VERSION" \
        "$INSTALLERS_DIR/windows/output" \
        "windows"
else
    echo "Skipping Windows MSI (PowerShell not available)"
    BUILD_RESULTS["Windows MSI Installer"]="SKIPPED"
fi

# Build macOS PKG Installer
if [[ "$OSTYPE" == "darwin"* ]]; then
    run_build "macOS PKG Installer" \
        "cd '$INSTALLERS_DIR/macos' && ./build-pkg.sh $VERSION" \
        "$INSTALLERS_DIR/macos/output" \
        "macos"
    
    run_build "Homebrew Formula" \
        "cp '$INSTALLERS_DIR/macos/bermuda-db.rb' '$OUTPUT_ROOT/homebrew/'" \
        "" \
        ""
else
    echo "Skipping macOS PKG (not running on macOS)"
    BUILD_RESULTS["macOS PKG Installer"]="SKIPPED"
    BUILD_RESULTS["Homebrew Formula"]="SKIPPED"
fi

# Build Linux Packages
if command -v dpkg-deb &> /dev/null || command -v rpmbuild &> /dev/null; then
    run_build "Linux Packages (DEB/RPM/AppImage)" \
        "cd '$INSTALLERS_DIR/linux' && ./build-all-linux.sh $VERSION" \
        "$INSTALLERS_DIR/linux/output" \
        "linux"
else
    echo "Note: Some Linux package tools not available, building what we can..."
    run_build "Linux Packages (Available Tools)" \
        "cd '$INSTALLERS_DIR/linux' && ./build-all-linux.sh $VERSION" \
        "$INSTALLERS_DIR/linux/output" \
        "linux"
fi

# Build Docker Images
if command -v docker &> /dev/null; then
    run_build "Docker Images" \
        "cd '$INSTALLERS_DIR/docker' && ./build.sh $VERSION bermuda-family" \
        "" \
        ""
else
    echo "Skipping Docker (Docker not available)"
    BUILD_RESULTS["Docker Images"]="SKIPPED"
fi

# Build Portable Executables
run_build "Portable Executables" \
    "cd '$INSTALLERS_DIR/portable' && ./build-portable.sh $VERSION" \
    "$INSTALLERS_DIR/portable/output" \
    "portable"

echo ""
echo "=== Creating Release Archive ==="

# Create comprehensive release archive
cd "$ROOT_DIR"

# Copy documentation
mkdir -p "$OUTPUT_ROOT/docs"
[ -f "README.md" ] && cp "README.md" "$OUTPUT_ROOT/docs/"
[ -f "LICENSE" ] && cp "LICENSE" "$OUTPUT_ROOT/docs/"
[ -f "CHANGELOG.md" ] && cp "CHANGELOG.md" "$OUTPUT_ROOT/docs/"

# Copy assets
if [ -d "assets" ]; then
    cp -r "assets" "$OUTPUT_ROOT/"
fi

# Create release notes
cat > "$OUTPUT_ROOT/RELEASE_NOTES.md" << EOF
# Bermuda DB v$VERSION Release

## Overview

Bermuda DB is a revolutionary document database that surpasses MongoDB and traditional SQL databases with its custom BQL (Bermuda Query Language).

## Features

- **Custom BQL**: Superior query language combining the best of SQL and NoSQL
- **High Performance**: Multi-threaded architecture with async I/O
- **Advanced Indexing**: B-Tree, Hash, and full-text search indexes
- **Built-in Compression**: LZ4 compression for efficient storage
- **Real-time WebSocket**: Live query subscriptions and updates
- **Professional Web UI**: Complete management interface
- **Cross-platform**: Windows, macOS, Linux, FreeBSD, Docker

## Installation Options

### Quick Install (Universal)
\`\`\`bash
curl -sSL https://install.bermuda-db.com | bash
\`\`\`

### Platform-specific Installers

#### Windows
- **MSI Installer**: \`BermudaDB-$VERSION-x64.msi\`
  - Full Windows integration with service management
  - Start Menu shortcuts and desktop integration
  - Automatic PATH setup

#### macOS  
- **PKG Installer**: \`BermudaDB-$VERSION-universal.pkg\`
  - Universal binary (Intel + Apple Silicon)
  - System service integration with launchd
- **Homebrew**: \`brew install bermuda-db\`

#### Linux
- **DEB Package**: \`bermuda-db_${VERSION}_amd64.deb\` (Ubuntu/Debian)
- **RPM Package**: \`bermuda-db-${VERSION}-1.x86_64.rpm\` (RHEL/CentOS/Fedora)
- **AppImage**: \`BermudaDB-${VERSION}-x86_64.AppImage\` (Universal Linux)

#### Docker
- **Production**: \`docker pull bermuda-family/bermuda-db:$VERSION\`
- **Development**: \`docker pull bermuda-family/bermuda-db:$VERSION-dev\`
- **Kubernetes**: Complete K8s manifests included

#### Portable Executables
- Windows: \`BermudaDB-$VERSION-windows-x86_64.zip\`
- macOS Intel: \`BermudaDB-$VERSION-macos-x86_64.tar.gz\`
- macOS Apple Silicon: \`BermudaDB-$VERSION-macos-aarch64.tar.gz\`
- Linux x86_64: \`BermudaDB-$VERSION-linux-x86_64-musl.tar.gz\`
- Linux ARM64: \`BermudaDB-$VERSION-linux-aarch64-musl.tar.gz\`
- FreeBSD: \`BermudaDB-$VERSION-freebsd-x86_64.tar.gz\`

## Quick Start

1. **Install** using any method above
2. **Start** the database:
   \`\`\`bash
   bermuda-db
   \`\`\`
3. **Connect** with CLI:
   \`\`\`bash
   bermuda-cli --host localhost --port 27017
   \`\`\`
4. **Create** your first collection:
   \`\`\`bql
   CREATE COLLECTION users;
   INSERT INTO users {name: "John Doe", age: 30, city: "New York"};
   SELECT * FROM users WHERE age > 25;
   \`\`\`

## Web Interface

Access the management interface at: http://localhost:8080

Features:
- Real-time database monitoring
- Interactive BQL query console
- Collection and document management
- Performance metrics and charts
- User authentication and authorization

## Configuration

Default configuration locations:
- **Windows**: \`C:\\Program Files\\Bermuda DB\\config\\bermuda-db.toml\`
- **macOS**: \`/usr/local/bermuda-db/etc/bermuda-db.toml\`
- **Linux**: \`/etc/bermuda-db/bermuda-db.conf\`
- **Portable**: \`./config/bermuda-db.toml\`

## Service Management

### Windows
\`\`\`cmd
net start BermudaDB
net stop BermudaDB
\`\`\`

### macOS
\`\`\`bash
sudo launchctl load /Library/LaunchDaemons/com.bermuda-family.bermuda-db.plist
sudo launchctl unload /Library/LaunchDaemons/com.bermuda-family.bermuda-db.plist
\`\`\`

### Linux (systemd)
\`\`\`bash
sudo systemctl start bermuda-db
sudo systemctl enable bermuda-db
sudo systemctl status bermuda-db
\`\`\`

## Support

- **Documentation**: https://bermuda-db.com/docs
- **GitHub Issues**: https://github.com/bermuda-family/bermuda-db/issues
- **Community**: https://discord.gg/bermuda-db

## License

Apache License 2.0

---

Built with ❤️ by the Bermuda Family
EOF

# Create checksums
echo "Creating checksums..."
cd "$OUTPUT_ROOT"
find . -type f \( -name "*.msi" -o -name "*.pkg" -o -name "*.deb" -o -name "*.rpm" -o -name "*.AppImage" -o -name "*.tar.gz" -o -name "*.zip" \) -exec sha256sum {} \; | sort > checksums.sha256

echo "✓ Checksums created"

# Create build report
echo ""
echo "=== Build Report ==="

cat > "$OUTPUT_ROOT/BUILD_REPORT.md" << EOF
# Bermuda DB v$VERSION Build Report

**Build Date**: $(date)
**Build System**: $(uname -s) $(uname -m)
**Rust Version**: $(rustc --version 2>/dev/null || echo "Not available")

## Build Results

EOF

for build_name in "${!BUILD_RESULTS[@]}"; do
    result="${BUILD_RESULTS[$build_name]}"
    case "$result" in
        "SUCCESS") echo "✅ **$build_name**: SUCCESS" >> "$OUTPUT_ROOT/BUILD_REPORT.md" ;;
        "FAILED") echo "❌ **$build_name**: FAILED" >> "$OUTPUT_ROOT/BUILD_REPORT.md" ;;
        "SKIPPED") echo "⏭️ **$build_name**: SKIPPED" >> "$OUTPUT_ROOT/BUILD_REPORT.md" ;;
    esac
done

cat >> "$OUTPUT_ROOT/BUILD_REPORT.md" << EOF

## Generated Files

EOF

find "$OUTPUT_ROOT" -type f \( -name "*.msi" -o -name "*.pkg" -o -name "*.deb" -o -name "*.rpm" -o -name "*.AppImage" -o -name "*.tar.gz" -o -name "*.zip" \) | sort | while read file; do
    echo "- \`$(basename "$file")\` ($(du -h "$file" | cut -f1))" >> "$OUTPUT_ROOT/BUILD_REPORT.md"
done

echo "" >> "$OUTPUT_ROOT/BUILD_REPORT.md"
echo "**Total Files**: $(find "$OUTPUT_ROOT" -type f \( -name "*.msi" -o -name "*.pkg" -o -name "*.deb" -o -name "*.rpm" -o -name "*.AppImage" -o -name "*.tar.gz" -o -name "*.zip" \) | wc -l)" >> "$OUTPUT_ROOT/BUILD_REPORT.md"
echo "**Total Size**: $(du -sh "$OUTPUT_ROOT" | cut -f1)" >> "$OUTPUT_ROOT/BUILD_REPORT.md"

# Display summary
echo ""
echo "==============================================="
echo "🎉 Bermuda DB v$VERSION Build Complete!"
echo "==============================================="
echo ""
echo "📁 Release directory: $OUTPUT_ROOT"
echo ""
echo "📊 Build Results:"
for build_name in "${!BUILD_RESULTS[@]}"; do
    result="${BUILD_RESULTS[$build_name]}"
    case "$result" in
        "SUCCESS") echo "  ✅ $build_name" ;;
        "FAILED") echo "  ❌ $build_name" ;;
        "SKIPPED") echo "  ⏭️ $build_name" ;;
    esac
done

echo ""
echo "📦 Generated packages:"
find "$OUTPUT_ROOT" -type f \( -name "*.msi" -o -name "*.pkg" -o -name "*.deb" -o -name "*.rpm" -o -name "*.AppImage" -o -name "*.tar.gz" -o -name "*.zip" \) | sort | while read file; do
    echo "  $(basename "$file") ($(du -h "$file" | cut -f1))"
done

echo ""
echo "📋 Next steps:"
echo "  1. Test installers on target platforms"
echo "  2. Update release notes if needed"
echo "  3. Create GitHub release with assets"
echo "  4. Update website download links"
echo "  5. Announce the release!"

echo ""
echo "🔗 Release files ready at: $OUTPUT_ROOT"