#!/bin/bash
# Ragnarok Backend - Docker Build Script

set -e

VERSION="${VERSION:-0.2.0}"
IMAGE_NAME="${IMAGE_NAME:-ragnarok}"
REGISTRY="${REGISTRY:-}"

echo "🐳 Building Ragnarok Backend Docker Image"
echo "Version: $VERSION"
echo "Image: $IMAGE_NAME:$VERSION"
echo ""

# Build release binary first
echo "📦 Building release binary..."
cargo build --release

if [ ! -f "target/release/ragnarok-backend" ]; then
    echo "❌ Binary not found at target/release/ragnarok-backend"
    exit 1
fi

echo "✅ Binary built: $(ls -lh target/release/ragnarok-backend | awk '{print $5}')"
echo ""

# Create Dockerfile
echo "📝 Creating Dockerfile..."
cat > Dockerfile.temp << 'EOF'
FROM debian:bookworm-slim

# Install CA certificates for HTTPS
RUN apt-get update && \
    apt-get install -y ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Copy the binary
COPY target/release/ragnarok-backend /usr/local/bin/ragnarok-backend

# Create non-root user
RUN useradd -r -u 1000 -s /sbin/nologin ragnarok

# Set permissions
RUN chmod +x /usr/local/bin/ragnarok-backend

USER ragnarok

EXPOSE 8080

ENTRYPOINT ["/usr/local/bin/ragnarok-backend"]
EOF

echo "✅ Dockerfile created"
echo ""

# Build Docker image
echo "🔨 Building Docker image..."
docker build -f Dockerfile.temp -t "$IMAGE_NAME:$VERSION" .

# Tag as latest
if [ "$VERSION" != "latest" ]; then
    echo "🏷️  Tagging as latest..."
    docker tag "$IMAGE_NAME:$VERSION" "$IMAGE_NAME:latest"
fi

# Tag with registry if specified
if [ -n "$REGISTRY" ]; then
    echo "🏷️  Tagging for registry $REGISTRY..."
    docker tag "$IMAGE_NAME:$VERSION" "$REGISTRY/$IMAGE_NAME:$VERSION"
    docker tag "$IMAGE_NAME:$VERSION" "$REGISTRY/$IMAGE_NAME:latest"
fi

# Clean up
rm -f Dockerfile.temp

echo ""
echo "✅ Docker image built successfully!"
echo ""
echo "📊 Image details:"
docker images "$IMAGE_NAME" --format "table {{.Repository}}\t{{.Tag}}\t{{.Size}}\t{{.CreatedAt}}"
echo ""

echo "🚀 Run the image:"
echo "   docker run -p 8080:8080 \\"
echo "     -e JWT_SECRET=\"\$(openssl rand -base64 32)\" \\"
echo "     -e RAGNAROK_ADMIN_PASSWORD_HASH='\$2b\$12\$...' \\"
echo "     -v ~/.kube/config:/home/ragnarok/.kube/config:ro \\"
echo "     $IMAGE_NAME:$VERSION"
echo ""

if [ -n "$REGISTRY" ]; then
    echo "📤 Push to registry:"
    echo "   docker push $REGISTRY/$IMAGE_NAME:$VERSION"
    echo "   docker push $REGISTRY/$IMAGE_NAME:latest"
    echo ""
fi

echo "🧪 Test the image:"
echo "   docker run --rm $IMAGE_NAME:$VERSION --help"
echo ""
