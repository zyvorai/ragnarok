#!/bin/bash
# KubeVM Studio Backend - Development Environment Setup

set -e

echo "🚀 Setting up KubeVM Studio Backend development environment..."

# Check prerequisites
echo "📋 Checking prerequisites..."

if ! command -v cargo &> /dev/null; then
    echo "❌ Rust/Cargo not found. Please install: https://rustup.rs/"
    exit 1
fi

if ! command -v kubectl &> /dev/null; then
    echo "⚠️  kubectl not found. Install for Kubernetes integration."
fi

echo "✅ Prerequisites OK"

# Install Rust components
echo "🔧 Installing Rust components..."
rustup component add rustfmt clippy

# Check Kubernetes connectivity
if command -v kubectl &> /dev/null; then
    echo "🔍 Checking Kubernetes connectivity..."
    if kubectl cluster-info &> /dev/null; then
        echo "✅ Kubernetes cluster accessible"
        kubectl get nodes
    else
        echo "⚠️  Kubernetes cluster not accessible. Set KUBECONFIG or ~/.kube/config"
    fi
fi

# Set up environment variables
echo "🔧 Setting up environment variables..."
cat > .env.dev << 'EOF'
ENVIRONMENT=development
PORT=8080
# JWT_SECRET auto-generates in dev mode if unset
PROMETHEUS_URL=http://prometheus-operated.monitoring:9090
KUBEVM_LOG_LEVEL=debug

# Authentication: Generate a bcrypt hash for your password:
#   htpasswd -nbBC 12 '' 'your-password' | cut -d: -f2
# Then set:
# KUBEVM_ADMIN_PASSWORD_HASH=$2b$12$...
EOF

echo "✅ Created .env.dev file"

# Build dependencies
echo "📦 Building dependencies..."
cargo fetch

# Run tests
echo "🧪 Running tests..."
cargo test

# Build debug binary
echo "🔨 Building debug binary..."
cargo build

echo ""
echo "✅ Development environment setup complete!"
echo ""
echo "📝 Next steps:"
echo "   1. Review .env.dev and adjust settings"
echo "   2. Run: cargo run"
echo "   3. Test: curl http://localhost:8080/health"
echo ""
echo "🔧 Useful commands:"
echo "   cargo run          - Run in development mode"
echo "   cargo test         - Run tests"
echo "   cargo clippy       - Run linter"
echo "   cargo fmt          - Format code"
echo "   cargo build --release - Build optimized binary"
echo ""
