#!/bin/bash

echo "🧠 Starting BrainStack..."
echo ""

# Check if Docker is installed
if ! command -v docker &> /dev/null; then
    echo "❌ Docker is not installed. Please install Docker first."
    exit 1
fi

# Check if Docker Compose is installed
if ! command -v docker-compose &> /dev/null; then
    echo "❌ Docker Compose is not installed. Please install Docker Compose first."
    exit 1
fi

# Create necessary directories
echo "📁 Creating directories..."
mkdir -p config data assets

# Copy example configs if they don't exist
if [ ! -f config/config.json ]; then
    cp config/config.example.json config/config.json
    echo "✅ Created config/config.json"
fi

if [ ! -f config/sources.json ]; then
    echo '{"sources":[]}' > config/sources.json
    echo "✅ Created config/sources.json"
fi

# Start Docker services
echo ""
echo "🐳 Starting Docker services..."
docker-compose up -d

# Wait for services to be ready
echo ""
echo "⏳ Waiting for services to start..."
sleep 5

# Check if the app is running
if curl -s http://localhost:3000 > /dev/null; then
    echo ""
    echo "✅ BrainStack is running!"
    echo ""
    echo "🌐 Access the application at: http://localhost:3000"
    echo "📊 Minio console at: http://localhost:9001 (minioadmin/minioadmin)"
    echo ""
    echo "📝 To view logs: docker-compose logs -f"
    echo "🛑 To stop: docker-compose down"
else
    echo ""
    echo "⚠️  Services started but application may still be initializing..."
    echo "Please wait a moment and check http://localhost:3000"
    echo ""
    echo "View logs with: docker-compose logs -f brainstack"
fi
