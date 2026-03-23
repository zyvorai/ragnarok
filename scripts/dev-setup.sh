#!/bin/bash
set -e

echo "🔧 Setting up KubeVM Studio development environment..."

# Check prerequisites
command -v docker >/dev/null 2>&1 || { echo "❌ Docker is required but not installed."; exit 1; }
command -v kubectl >/dev/null 2>&1 || { echo "❌ kubectl is required but not installed."; exit 1; }

# Backend setup
echo "📦 Setting up backend..."
cd backend

# Copy .env.example if .env doesn't exist
if [ ! -f .env ]; then
    cp .env.example .env
    echo "✅ Created backend/.env from .env.example"
fi

# Build backend (optional - checks Rust toolchain)
if command -v cargo >/dev/null 2>&1; then
    echo "🦀 Checking Rust backend build..."
    cargo check
else
    echo "⚠️  Rust not installed. Skipping backend build check."
fi

cd ..

# Frontend setup
echo "🎨 Setting up frontend..."
cd frontend

# Copy .env.example if .env doesn't exist
if [ ! -f .env ]; then
    cp .env.example .env
    echo "✅ Created frontend/.env from .env.example"
fi

# Install dependencies
if command -v npm >/dev/null 2>&1; then
    echo "📦 Installing frontend dependencies..."
    npm install
else
    echo "⚠️  npm not installed. Skipping frontend setup."
fi

cd ..

# Copy .env.example at root if .env doesn't exist
if [ ! -f .env ]; then
    if [ -f .env.example ]; then
        cp .env.example .env
        echo "✅ Created .env from .env.example"
    fi
fi

echo ""
echo "✅ Development environment setup complete!"
echo ""
echo "🚀 Next steps:"
echo "   1. Configure credentials in .env:"
echo "      export JWT_SECRET=\$(openssl rand -base64 32)"
echo "      export KUBEVM_ADMIN_PASSWORD_HASH=\$(htpasswd -nbBC 12 '' 'your-password' | cut -d: -f2)"
echo "   2. Ensure your Kubernetes cluster has KubeVirt installed"
echo "   3. Run 'docker-compose up' for local development"
echo "   4. Or run './scripts/deploy.sh dev' to deploy to Kubernetes"
