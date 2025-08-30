#!/bin/bash

# Master Linux Package Builder for Bermuda DB
# Builds all Linux package formats (DEB, RPM, AppImage)

set -e

VERSION=${1:-"1.0.0"}
ARCHITECTURES=${2:-"x86_64 aarch64"}

echo "Building all Linux packages for Bermuda DB v$VERSION"
echo "Architectures: $ARCHITECTURES"

# Paths
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUTPUT_DIR="$SCRIPT_DIR/output"

# Create output directory
mkdir -p "$OUTPUT_DIR"

echo "=== Starting Linux package build process ==="

# Build for each architecture
for ARCH in $ARCHITECTURES; do
    echo ""
    echo "Building packages for architecture: $ARCH"
    echo "======================================="
    
    # Convert architecture names for different package systems
    if [ "$ARCH" = "x86_64" ]; then
        DEB_ARCH="amd64"
        RPM_ARCH="x86_64"
        APPIMAGE_ARCH="x86_64"
    elif [ "$ARCH" = "aarch64" ]; then
        DEB_ARCH="arm64"
        RPM_ARCH="aarch64"
        APPIMAGE_ARCH="aarch64"
    else
        echo "Unsupported architecture: $ARCH"
        continue
    fi
    
    # Build DEB package
    echo ""
    echo "--- Building DEB package for $ARCH ---"
    if bash "$SCRIPT_DIR/build-deb.sh" "$VERSION" "$DEB_ARCH"; then
        echo "✓ DEB package build successful"
    else
        echo "✗ DEB package build failed"
    fi
    
    # Build RPM packages for different distributions
    echo ""
    echo "--- Building RPM packages for $ARCH ---"
    
    # RHEL/CentOS 8
    if bash "$SCRIPT_DIR/build-rpm.sh" "$VERSION" "1" "$RPM_ARCH" "el8"; then
        echo "✓ RPM package (EL8) build successful"
    else
        echo "✗ RPM package (EL8) build failed"
    fi
    
    # Fedora
    if bash "$SCRIPT_DIR/build-rpm.sh" "$VERSION" "1" "$RPM_ARCH" "fc38"; then
        echo "✓ RPM package (Fedora) build successful"
    else
        echo "✗ RPM package (Fedora) build failed"
    fi
    
    # Build AppImage
    echo ""
    echo "--- Building AppImage for $ARCH ---"
    if bash "$SCRIPT_DIR/build-appimage.sh" "$VERSION" "$APPIMAGE_ARCH"; then
        echo "✓ AppImage build successful"
    else
        echo "✗ AppImage build failed"
    fi
done

# Create checksums
echo ""
echo "=== Creating checksums ==="
cd "$OUTPUT_DIR"

# Generate SHA256 checksums for all packages
find . -name "*.deb" -o -name "*.rpm" -o -name "*.AppImage" | sort | xargs sha256sum > checksums.sha256

echo "Checksums created: checksums.sha256"

# Create comprehensive package information
cat > package-summary.txt << EOF
Bermuda DB Linux Package Build Summary
=======================================

Version: $VERSION
Build Date: $(date)
Architectures: $ARCHITECTURES

Package Files Generated:
$(find . -name "*.deb" -o -name "*.rpm" -o -name "*.AppImage" | sort | while read file; do
    echo "  $file ($(du -h "$file" | cut -f1))"
done)

Installation Instructions:
==========================

Debian/Ubuntu (.deb):
  sudo dpkg -i bermuda-db_${VERSION}_amd64.deb
  sudo apt-get install -f

RHEL/CentOS/Fedora (.rpm):
  sudo rpm -ivh bermuda-db-${VERSION}-1.el8.x86_64.rpm
  # or
  sudo yum install bermuda-db-${VERSION}-1.el8.x86_64.rpm
  sudo dnf install bermuda-db-${VERSION}-1.fc38.x86_64.rpm

AppImage (Portable):
  chmod +x BermudaDB-${VERSION}-x86_64.AppImage
  ./BermudaDB-${VERSION}-x86_64.AppImage

Service Management (DEB/RPM):
  sudo systemctl start bermuda-db
  sudo systemctl enable bermuda-db
  sudo systemctl status bermuda-db

Configuration Files:
- DEB/RPM: /etc/bermuda-db/bermuda-db.conf
- AppImage: ~/.config/bermuda-db/bermuda-db.conf

Data Directories:
- DEB/RPM: /var/lib/bermuda-db
- AppImage: ~/.local/share/bermuda-db

Log Directories:
- DEB/RPM: /var/log/bermuda-db
- AppImage: ~/.local/share/bermuda-db/logs

Web Interface: http://localhost:8080 (when enabled)

Support:
========
- Documentation: man bermuda-db
- Issues: https://github.com/bermuda-family/bermuda-db/issues
- Web: https://bermuda-db.com

EOF

echo "Package summary created: package-summary.txt"

# Display build results
echo ""
echo "=== Linux Package Build Complete ==="
echo ""
echo "Generated packages in $OUTPUT_DIR:"
find "$OUTPUT_DIR" -name "*.deb" -o -name "*.rpm" -o -name "*.AppImage" | sort | while read file; do
    echo "  $(basename "$file") ($(du -h "$file" | cut -f1))"
done
echo ""
echo "Total packages: $(find "$OUTPUT_DIR" -name "*.deb" -o -name "*.rpm" -o -name "*.AppImage" | wc -l)"
echo "Total size: $(du -sh "$OUTPUT_DIR" | cut -f1)"
echo ""
echo "Checksums and summary available in $OUTPUT_DIR"