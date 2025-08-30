#!/bin/bash

# Bermuda DB RPM Package Builder
# Creates .rpm packages for RHEL, CentOS, Fedora, and SUSE systems

set -e

VERSION=${1:-"1.0.0"}
RELEASE=${2:-"1"}
ARCHITECTURE=${3:-"x86_64"}
DISTRIBUTION=${4:-"el8"}

echo "Building Bermuda DB RPM package v$VERSION-$RELEASE for $ARCHITECTURE ($DISTRIBUTION)"

# Paths
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
INSTALLER_DIR="$ROOT_DIR/installers/linux"
OUTPUT_DIR="$INSTALLER_DIR/output"
RPM_BUILD_DIR="$INSTALLER_DIR/rpmbuild"

echo "Root directory: $ROOT_DIR"
echo "RPM build directory: $RPM_BUILD_DIR"

# Create RPM build directories
rm -rf "$RPM_BUILD_DIR"
mkdir -p "$OUTPUT_DIR"
mkdir -p "$RPM_BUILD_DIR"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}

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

# Create source tarball
echo "Creating source tarball..."
TARBALL_NAME="bermuda-db-$VERSION"
TARBALL_DIR="$RPM_BUILD_DIR/SOURCES"
mkdir -p "$TARBALL_DIR/$TARBALL_NAME"

# Copy necessary files
cp "target/$TARGET/release/bermuda-db" "$TARBALL_DIR/$TARBALL_NAME/"
if [ -f "$ROOT_DIR/assets/bermuda-db-logo.png" ]; then
    mkdir -p "$TARBALL_DIR/$TARBALL_NAME/assets"
    cp "$ROOT_DIR/assets/bermuda-db-logo.png" "$TARBALL_DIR/$TARBALL_NAME/assets/"
fi

# Create documentation
mkdir -p "$TARBALL_DIR/$TARBALL_NAME/docs"
cat > "$TARBALL_DIR/$TARBALL_NAME/docs/README.md" << 'EOF'
# Bermuda DB

High-performance document database with BQL (Bermuda Query Language).

## Features

- Custom BQL query language superior to SQL and MongoDB
- High-performance document storage with advanced indexing
- Multi-threaded architecture with async I/O
- Built-in compression and caching
- WebSocket support for real-time applications
- REST API for easy integration

## Quick Start

1. Start the service:
   ```bash
   sudo systemctl start bermuda-db
   sudo systemctl enable bermuda-db
   ```

2. Connect using CLI:
   ```bash
   bermuda-cli --host localhost --port 27017
   ```

3. Basic BQL usage:
   ```bql
   CREATE COLLECTION users;
   INSERT INTO users {name: "John Doe", age: 30};
   SELECT * FROM users WHERE age > 25;
   ```

## Configuration

- Configuration: /etc/bermuda-db/bermuda-db.conf
- Data directory: /var/lib/bermuda-db
- Logs: /var/log/bermuda-db

## Web Interface

Available at http://localhost:8080 when enabled.
EOF

# Create tarball
cd "$TARBALL_DIR"
tar czf "bermuda-db-$VERSION.tar.gz" "$TARBALL_NAME"
rm -rf "$TARBALL_NAME"

# Create RPM spec file
echo "Creating RPM spec file..."
cat > "$RPM_BUILD_DIR/SPECS/bermuda-db.spec" << EOF
Name:           bermuda-db
Version:        $VERSION
Release:        $RELEASE%{?dist}
Summary:        High-performance document database with BQL query language

License:        Apache-2.0
URL:            https://github.com/bermuda-family/bermuda-db
Source0:        %{name}-%{version}.tar.gz

BuildArch:      $ARCHITECTURE
BuildRequires:  systemd-rpm-macros
Requires:       systemd
Requires(pre):  shadow-utils
Requires(post): systemd
Requires(preun): systemd
Requires(postun): systemd

%description
Bermuda DB is a revolutionary document database that surpasses MongoDB
and traditional SQL databases. It features:

- Custom BQL (Bermuda Query Language) superior to SQL and MongoDB queries
- High-performance document storage with advanced indexing  
- Multi-threaded architecture with async I/O
- Built-in compression (LZ4) and intelligent caching
- WebSocket support for real-time applications
- Comprehensive REST API for easy integration
- Professional web management interface

Perfect for modern applications requiring high performance, flexibility,
and advanced querying capabilities.

%prep
%setup -q

%build
# Binary already built and included in source

%install
rm -rf %{buildroot}

# Create directory structure
mkdir -p %{buildroot}%{_bindir}
mkdir -p %{buildroot}%{_sysconfdir}/bermuda-db
mkdir -p %{buildroot}%{_unitdir}
mkdir -p %{buildroot}%{_mandir}/man1
mkdir -p %{buildroot}%{_docdir}/%{name}
mkdir -p %{buildroot}%{_localstatedir}/lib/bermuda-db
mkdir -p %{buildroot}%{_localstatedir}/log/bermuda-db
mkdir -p %{buildroot}%{_datadir}/applications
mkdir -p %{buildroot}%{_datadir}/pixmaps

# Install binary
install -m 755 bermuda-db %{buildroot}%{_bindir}/bermuda-db

# Create CLI tool symlinks
ln -sf bermuda-db %{buildroot}%{_bindir}/bermuda-cli
ln -sf bermuda-db %{buildroot}%{_bindir}/bermuda-admin

# Install configuration
cat > %{buildroot}%{_sysconfdir}/bermuda-db/bermuda-db.conf << 'CONFEOF'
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
CONFEOF

# Install systemd service
cat > %{buildroot}%{_unitdir}/bermuda-db.service << 'SERVICEEOF'
[Unit]
Description=Bermuda DB Server
Documentation=man:bermuda-db(1)
After=network.target
Wants=network.target

[Service]
Type=simple
User=bermuda-db
Group=bermuda-db
ExecStart=%{_bindir}/bermuda-db --config %{_sysconfdir}/bermuda-db/bermuda-db.conf --daemon
ExecReload=/bin/kill -HUP \$MAINPID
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
ReadWritePaths=%{_localstatedir}/lib/bermuda-db %{_localstatedir}/log/bermuda-db
ProtectKernelTunables=true
ProtectKernelModules=true
ProtectControlGroups=true

# Environment
Environment=BERMUDA_DB_HOME=%{_prefix}
Environment=BERMUDA_DB_DATA=%{_localstatedir}/lib/bermuda-db

[Install]
WantedBy=multi-user.target
SERVICEEOF

# Install man page
cat > %{buildroot}%{_mandir}/man1/bermuda-db.1 << 'MANEOF'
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
MANEOF

# Install documentation
install -m 644 docs/README.md %{buildroot}%{_docdir}/%{name}/

# Install logo if available
if [ -f assets/bermuda-db-logo.png ]; then
    install -m 644 assets/bermuda-db-logo.png %{buildroot}%{_datadir}/pixmaps/bermuda-db.png
fi

# Create desktop file
cat > %{buildroot}%{_datadir}/applications/bermuda-db.desktop << 'DESKTOPEOF'
[Desktop Entry]
Name=Bermuda DB
Comment=High-performance document database server
Exec=bermuda-db
Icon=bermuda-db
Terminal=true
Type=Application
Categories=Development;Database;
StartupNotify=false
DESKTOPEOF

%files
%license
%doc %{_docdir}/%{name}/README.md
%{_bindir}/bermuda-db
%{_bindir}/bermuda-cli
%{_bindir}/bermuda-admin
%config(noreplace) %{_sysconfdir}/bermuda-db/bermuda-db.conf
%{_unitdir}/bermuda-db.service
%{_mandir}/man1/bermuda-db.1*
%{_datadir}/applications/bermuda-db.desktop
%{_datadir}/pixmaps/bermuda-db.png
%attr(750,bermuda-db,bermuda-db) %dir %{_localstatedir}/lib/bermuda-db
%attr(750,bermuda-db,bermuda-db) %dir %{_localstatedir}/log/bermuda-db

%pre
# Create bermuda-db user and group
getent group bermuda-db >/dev/null || groupadd -r bermuda-db
getent passwd bermuda-db >/dev/null || \
    useradd -r -g bermuda-db -d %{_localstatedir}/lib/bermuda-db \
    -s /sbin/nologin -c "Bermuda DB Server" bermuda-db
exit 0

%post
%systemd_post bermuda-db.service

# Set proper ownership and permissions
chown -R bermuda-db:bermuda-db %{_localstatedir}/lib/bermuda-db
chown -R bermuda-db:bermuda-db %{_localstatedir}/log/bermuda-db
chmod 750 %{_localstatedir}/lib/bermuda-db
chmod 750 %{_localstatedir}/log/bermuda-db

# Set config file permissions
chown root:bermuda-db %{_sysconfdir}/bermuda-db/bermuda-db.conf
chmod 640 %{_sysconfdir}/bermuda-db/bermuda-db.conf

echo ""
echo "Bermuda DB installation completed successfully!"
echo ""
echo "To start the service:"
echo "  sudo systemctl start bermuda-db"
echo "  sudo systemctl enable bermuda-db"
echo ""
echo "To connect with CLI:"
echo "  bermuda-cli --host localhost --port 27017"
echo ""
echo "Configuration: %{_sysconfdir}/bermuda-db/bermuda-db.conf"
echo "Data directory: %{_localstatedir}/lib/bermuda-db"
echo "Log directory: %{_localstatedir}/log/bermuda-db"
echo ""
echo "Web interface will be available at http://localhost:8080"
echo ""

%preun
%systemd_preun bermuda-db.service

%postun
%systemd_postun_with_restart bermuda-db.service

if [ \$1 -eq 0 ] ; then
    # Package removal, not upgrade
    getent passwd bermuda-db >/dev/null && userdel bermuda-db
    getent group bermuda-db >/dev/null && groupdel bermuda-db
    
    # Note: Preserve data directory
    if [ -d %{_localstatedir}/lib/bermuda-db ]; then
        echo "Data directory %{_localstatedir}/lib/bermuda-db preserved."
        echo "Remove manually if you want to delete all data:"
        echo "  sudo rm -rf %{_localstatedir}/lib/bermuda-db"
    fi
fi

%changelog
* $(date +'%a %b %d %Y') Bermuda Family <dev@bermuda-family.com> - $VERSION-$RELEASE
- Initial RPM release of Bermuda DB
- High-performance document database with BQL support
- SystemD integration with proper security settings
- Web management interface and CLI tools
EOF

# Build the RPM
echo "Building RPM package..."
rpmbuild --define "_topdir $RPM_BUILD_DIR" -ba "$RPM_BUILD_DIR/SPECS/bermuda-db.spec"

# Move to output directory
RPM_FILE=$(find "$RPM_BUILD_DIR/RPMS" -name "*.rpm" -type f | head -1)
if [ -n "$RPM_FILE" ]; then
    OUTPUT_RPM="$OUTPUT_DIR/$(basename "$RPM_FILE")"
    cp "$RPM_FILE" "$OUTPUT_RPM"
    
    echo "RPM package built successfully: $OUTPUT_RPM"
    echo "Package size: $(du -h "$OUTPUT_RPM" | cut -f1)"
    
    # Create package info
    cat > "$OUTPUT_DIR/rpm-package-info.txt" << EOF
Bermuda DB RPM Package
======================

Version: $VERSION-$RELEASE
Architecture: $ARCHITECTURE
Distribution: $DISTRIBUTION
File: $(basename "$OUTPUT_RPM")
Size: $(du -h "$OUTPUT_RPM" | cut -f1)

Installation:
  sudo rpm -ivh $(basename "$OUTPUT_RPM")

Or using yum/dnf:
  sudo yum install $(basename "$OUTPUT_RPM")
  sudo dnf install $(basename "$OUTPUT_RPM")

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

Compatible with:
- RHEL/CentOS 7+
- Fedora 30+
- SUSE Linux Enterprise 12+
- openSUSE Leap 15+
EOF

    echo "Package information saved to: $OUTPUT_DIR/rpm-package-info.txt"
else
    echo "Error: RPM build failed"
    exit 1
fi

# Create SRPM info
SRPM_FILE=$(find "$RPM_BUILD_DIR/SRPMS" -name "*.rpm" -type f | head -1)
if [ -n "$SRPM_FILE" ]; then
    OUTPUT_SRPM="$OUTPUT_DIR/$(basename "$SRPM_FILE")"
    cp "$SRPM_FILE" "$OUTPUT_SRPM"
    echo "Source RPM created: $OUTPUT_SRPM"
fi

# Cleanup
rm -rf "$RPM_BUILD_DIR"

echo "RPM package build completed!"