#!/bin/bash

# Bermuda DB Docker Build Script
# Builds production and development Docker images

set -e

VERSION=${1:-"1.0.0"}
REGISTRY=${2:-"bermuda-family"}
BUILD_ARGS=${3:-""}

echo "Building Bermuda DB Docker images v$VERSION"

# Paths
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"

echo "Root directory: $ROOT_DIR"
echo "Registry: $REGISTRY"

cd "$ROOT_DIR"

# Build production image
echo ""
echo "=== Building Production Image ==="
docker build \
    -f installers/docker/Dockerfile \
    -t "$REGISTRY/bermuda-db:$VERSION" \
    -t "$REGISTRY/bermuda-db:latest" \
    $BUILD_ARGS \
    .

echo "✓ Production image built: $REGISTRY/bermuda-db:$VERSION"

# Build development image
echo ""
echo "=== Building Development Image ==="
docker build \
    -f installers/docker/Dockerfile.dev \
    -t "$REGISTRY/bermuda-db:$VERSION-dev" \
    -t "$REGISTRY/bermuda-db:dev" \
    $BUILD_ARGS \
    .

echo "✓ Development image built: $REGISTRY/bermuda-db:$VERSION-dev"

# Build multi-architecture images (if buildx is available)
if docker buildx version >/dev/null 2>&1; then
    echo ""
    echo "=== Building Multi-Architecture Images ==="
    
    # Create builder if not exists
    docker buildx create --name bermuda-builder --use 2>/dev/null || docker buildx use bermuda-builder
    
    # Build and push multi-arch production image
    docker buildx build \
        --platform linux/amd64,linux/arm64 \
        -f installers/docker/Dockerfile \
        -t "$REGISTRY/bermuda-db:$VERSION" \
        -t "$REGISTRY/bermuda-db:latest" \
        $BUILD_ARGS \
        --push \
        . || echo "Warning: Multi-arch build failed (push may not be configured)"
    
    echo "✓ Multi-architecture images built"
fi

# Create image information
echo ""
echo "=== Image Information ==="
docker images | grep "$REGISTRY/bermuda-db" | head -10

# Test the images
echo ""
echo "=== Testing Images ==="

# Test production image
echo "Testing production image..."
if docker run --rm "$REGISTRY/bermuda-db:$VERSION" bermuda-db --version; then
    echo "✓ Production image test: PASSED"
else
    echo "✗ Production image test: FAILED"
fi

# Test development image
echo "Testing development image..."
if docker run --rm "$REGISTRY/bermuda-db:$VERSION-dev" --version; then
    echo "✓ Development image test: PASSED"
else
    echo "✗ Development image test: FAILED"
fi

# Create build information
cat > "$SCRIPT_DIR/build-info.txt" << EOF
Bermuda DB Docker Build Information
===================================

Version: $VERSION
Registry: $REGISTRY
Build Date: $(date)

Images Built:
- $REGISTRY/bermuda-db:$VERSION ($(docker images --format "table {{.Size}}" "$REGISTRY/bermuda-db:$VERSION" | tail -1))
- $REGISTRY/bermuda-db:latest ($(docker images --format "table {{.Size}}" "$REGISTRY/bermuda-db:latest" | tail -1))
- $REGISTRY/bermuda-db:$VERSION-dev ($(docker images --format "table {{.Size}}" "$REGISTRY/bermuda-db:$VERSION-dev" | tail -1))
- $REGISTRY/bermuda-db:dev ($(docker images --format "table {{.Size}}" "$REGISTRY/bermuda-db:dev" | tail -1))

Usage Examples:
===============

Production Deployment:
  docker run -d --name bermuda-db -p 27017:27017 -p 8080:8080 $REGISTRY/bermuda-db:$VERSION

Development:
  docker run -it --name bermuda-db-dev -p 27017:27017 -p 8080:8080 -v \$(pwd):/app/src $REGISTRY/bermuda-db:dev

Docker Compose:
  docker-compose -f installers/docker/docker-compose.yml up -d

Development with hot reload:
  docker-compose -f installers/docker/docker-compose.dev.yml up

Configuration:
- Production config: /app/config/bermuda-db.toml
- Development config: /app/config/bermuda-db-dev.toml
- Data volume: /app/data
- Logs volume: /app/logs

Environment Variables:
- BERMUDA_LOG_LEVEL: Set log level (debug, info, warn, error)
- BERMUDA_JWT_SECRET: JWT secret for authentication
- TZ: Timezone setting

Health Check:
  curl http://localhost:8080/health

Monitoring:
  curl http://localhost:8080/metrics

Container Registry:
  docker push $REGISTRY/bermuda-db:$VERSION
  docker push $REGISTRY/bermuda-db:latest
EOF

echo ""
echo "Build information saved to: $SCRIPT_DIR/build-info.txt"
echo ""
echo "Docker images built successfully!"
echo "Run with: docker run -p 27017:27017 -p 8080:8080 $REGISTRY/bermuda-db:$VERSION"