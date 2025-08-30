# Bermuda DB Windows MSI Installer Builder
# Requires WiX Toolset v3.11+

param(
    [string]$Version = "1.0.0",
    [string]$Configuration = "Release",
    [switch]$Sign,
    [string]$CertThumbprint = ""
)

$ErrorActionPreference = "Stop"

Write-Host "Building Bermuda DB MSI Installer v$Version" -ForegroundColor Green

# Check if WiX is installed
$wixPath = "${env:WIX}bin"
if (-not (Test-Path $wixPath)) {
    Write-Error "WiX Toolset not found. Please install WiX Toolset v3.11 or later."
    exit 1
}

$candle = "$wixPath\candle.exe"
$light = "$wixPath\light.exe"

# Build paths
$rootDir = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$targetDir = "$rootDir\target\release"
$installerDir = $PSScriptRoot
$outputDir = "$installerDir\output"

Write-Host "Root directory: $rootDir"
Write-Host "Installer directory: $installerDir"

# Create output directory
if (-not (Test-Path $outputDir)) {
    New-Item -ItemType Directory -Path $outputDir | Out-Null
}

# Build Rust binaries first
Write-Host "Building Rust binaries..." -ForegroundColor Yellow
Set-Location $rootDir

# Build main executable
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Error "Failed to build main executable"
    exit 1
}

# Build service wrapper
Write-Host "Building Windows service wrapper..." -ForegroundColor Yellow
cargo build --bin bermuda-service --release
if ($LASTEXITCODE -ne 0) {
    Write-Error "Failed to build service wrapper"
    exit 1
}

# Create config files
Write-Host "Creating configuration files..." -ForegroundColor Yellow
$configDir = "$rootDir\config"
if (-not (Test-Path $configDir)) {
    New-Item -ItemType Directory -Path $configDir | Out-Null
}

# Default config
@"
[server]
host = "0.0.0.0"
port = 27017
data_dir = "C:\ProgramData\Bermuda DB\data"
log_dir = "C:\ProgramData\Bermuda DB\logs"

[performance]
memory_limit = "2GB"
thread_pool_size = 8
compression = "lz4"
cache_size = "512MB"

[security]
enable_auth = true
jwt_secret = "change-this-in-production"
admin_user = "admin"
admin_password = "bermuda123"

[network]
enable_websocket = true
cors_origins = ["http://localhost:8080", "https://localhost:8080"]
max_connections = 1000
"@ | Out-File -FilePath "$configDir\default.toml" -Encoding UTF8

# Production config
@"
[server]
host = "0.0.0.0"
port = 27017
data_dir = "C:\ProgramData\Bermuda DB\data"
log_dir = "C:\ProgramData\Bermuda DB\logs"

[performance]
memory_limit = "4GB"
thread_pool_size = 16
compression = "lz4"
cache_size = "1GB"

[security]
enable_auth = true
jwt_secret = "CHANGE-THIS-SECRET-IN-PRODUCTION"
require_ssl = false

[logging]
level = "info"
rotate_size = "100MB"
keep_files = 10

[network]
enable_websocket = true
max_connections = 5000
timeout = "30s"
"@ | Out-File -FilePath "$configDir\production.toml" -Encoding UTF8

# Create Web UI files
Write-Host "Creating Web UI files..." -ForegroundColor Yellow
$webuiDir = "$rootDir\webui"
if (-not (Test-Path $webuiDir)) {
    New-Item -ItemType Directory -Path $webuiDir | Out-Null
}

# Copy logo to assets if not already there
$assetsDir = "$rootDir\assets"
if (Test-Path "$assetsDir\bermuda-db-logo.png") {
    Copy-Item "$assetsDir\bermuda-db-logo.png" "$webuiDir\" -Force
}

# Basic HTML page
@"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Bermuda DB Management</title>
    <link rel="stylesheet" href="style.css">
    <link rel="icon" type="image/png" href="bermuda-db-logo.png">
</head>
<body>
    <div class="container">
        <header>
            <img src="bermuda-db-logo.png" alt="Bermuda DB" class="logo">
            <h1>Bermuda DB Management Console</h1>
        </header>
        
        <nav class="tabs">
            <button class="tab-button active" onclick="showTab('dashboard')">Dashboard</button>
            <button class="tab-button" onclick="showTab('query')">BQL Query</button>
            <button class="tab-button" onclick="showTab('collections')">Collections</button>
            <button class="tab-button" onclick="showTab('metrics')">Metrics</button>
        </nav>
        
        <main>
            <div id="dashboard" class="tab-content active">
                <h2>Database Status</h2>
                <div class="status-grid">
                    <div class="status-card">
                        <h3>Server Status</h3>
                        <div id="server-status" class="status-indicator">Online</div>
                    </div>
                    <div class="status-card">
                        <h3>Total Collections</h3>
                        <div id="collection-count" class="metric">0</div>
                    </div>
                    <div class="status-card">
                        <h3>Total Documents</h3>
                        <div id="document-count" class="metric">0</div>
                    </div>
                    <div class="status-card">
                        <h3>Memory Usage</h3>
                        <div id="memory-usage" class="metric">0 MB</div>
                    </div>
                </div>
            </div>
            
            <div id="query" class="tab-content">
                <h2>BQL Query Console</h2>
                <div class="query-interface">
                    <textarea id="query-input" placeholder="Enter your BQL query here...">SELECT * FROM users WHERE age > 18;</textarea>
                    <button onclick="executeQuery()" class="execute-btn">Execute Query</button>
                </div>
                <div id="query-results" class="results-panel"></div>
            </div>
            
            <div id="collections" class="tab-content">
                <h2>Collections Manager</h2>
                <div class="collections-list" id="collections-list">
                    <p>Loading collections...</p>
                </div>
            </div>
            
            <div id="metrics" class="tab-content">
                <h2>Performance Metrics</h2>
                <div class="metrics-grid">
                    <canvas id="performance-chart" width="400" height="200"></canvas>
                </div>
            </div>
        </main>
    </div>
    
    <script src="app.js"></script>
</body>
</html>
"@ | Out-File -FilePath "$webuiDir\index.html" -Encoding UTF8

# Create CLI tools placeholders (these would be separate binaries in a real implementation)
Write-Host "Creating CLI tool references..." -ForegroundColor Yellow
$binDir = "$rootDir\bin"
if (-not (Test-Path $binDir)) {
    New-Item -ItemType Directory -Path $binDir | Out-Null
}

# Copy main executable as CLI tools for now
Copy-Item "$targetDir\bermuda-db.exe" "$binDir\bermuda-cli.exe" -Force
Copy-Item "$targetDir\bermuda-db.exe" "$binDir\bermuda-admin.exe" -Force

# Build WiX components
Write-Host "Building WiX installer components..." -ForegroundColor Yellow
Set-Location $installerDir

# Compile WiX source
Write-Host "Running candle.exe..." -ForegroundColor Yellow
& $candle -nologo -dVersion=$Version -dConfiguration=$Configuration bermuda-db.wxs
if ($LASTEXITCODE -ne 0) {
    Write-Error "candle.exe failed with exit code $LASTEXITCODE"
    exit 1
}

# Link installer
Write-Host "Running light.exe..." -ForegroundColor Yellow
$outputMsi = "$outputDir\BermudaDB-$Version-x64.msi"
& $light -nologo -ext WixUIExtension -ext WixUtilExtension -out $outputMsi bermuda-db.wixobj
if ($LASTEXITCODE -ne 0) {
    Write-Error "light.exe failed with exit code $LASTEXITCODE"
    exit 1
}

# Sign the MSI if requested
if ($Sign -and $CertThumbprint) {
    Write-Host "Signing MSI installer..." -ForegroundColor Yellow
    $signtool = "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe"
    $signtoolPath = Get-ChildItem $signtool | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    
    if ($signtoolPath) {
        & $signtoolPath.FullName sign /sha1 $CertThumbprint /t http://timestamp.sectigo.com /d "Bermuda DB" $outputMsi
        if ($LASTEXITCODE -ne 0) {
            Write-Warning "Code signing failed, but installer was built successfully"
        }
    } else {
        Write-Warning "signtool.exe not found, skipping code signing"
    }
}

Write-Host "MSI installer built successfully: $outputMsi" -ForegroundColor Green
Write-Host "File size: $([math]::Round((Get-Item $outputMsi).Length / 1MB, 2)) MB"

# Create installer info file
$infoFile = "$outputDir\installer-info.txt"
@"
Bermuda DB Windows MSI Installer
================================

Version: $Version
Build Date: $(Get-Date -Format "yyyy-MM-dd HH:mm:ss")
File: $(Split-Path $outputMsi -Leaf)
Size: $([math]::Round((Get-Item $outputMsi).Length / 1MB, 2)) MB

Installation Features:
- Core Bermuda DB engine with BQL support
- Windows Service integration with auto-start
- Web Management UI accessible at http://localhost:8080
- Command-line tools (bermuda-cli, bermuda-admin)
- Start Menu and Desktop shortcuts
- Automatic environment variable setup
- Registry entries for system integration

Default Installation Path: C:\Program Files\Bermuda DB
Default Data Path: C:\ProgramData\Bermuda DB\data
Service Name: BermudaDB

To install silently: msiexec /i BermudaDB-$Version-x64.msi /quiet /norestart

Administrator privileges required for installation.
"@ | Out-File -FilePath $infoFile -Encoding UTF8

Write-Host "Installer information saved to: $infoFile" -ForegroundColor Green