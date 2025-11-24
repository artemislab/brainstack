# 🧠 BrainStack User Guide

Welcome to BrainStack! This guide will help you get started with your local RAG (Retrieval-Augmented Generation) system.

## What is BrainStack?

BrainStack lets you chat with an AI that has access to your own documents and data. Think of it as ChatGPT, but with knowledge of your specific files, databases, and information sources.

## Getting Started

### Step 1: Install Prerequisites

You only need Docker installed on your computer:
- **Mac**: Download [Docker Desktop for Mac](https://www.docker.com/products/docker-desktop)
- **Windows**: Download [Docker Desktop for Windows](https://www.docker.com/products/docker-desktop)
- **Linux**: Install Docker and Docker Compose via your package manager

### Step 2: Start BrainStack

Open your terminal and run:
```bash
make start
```

Wait a few moments while BrainStack sets up. You'll see a success message with links.

### Step 3: Open the Application

Open your web browser and go to: **http://localhost:3000**

## Using BrainStack

### The Interface

#### Sidebar Menu
- **Logo**: Click to start a new chat
- **Admin**: Access all settings and configurations
- **Language Selector** (top-right): Change interface language
  - English
  - Français (French)
  - العربية (Arabic)
  - हिन्दी (Hindi)

#### Chat Area
- **✏️ Button**: Start a new conversation
- **🗑️ Button**: Delete old conversations
  - Click to enter selection mode
  - Select chats individually or use "Select All"
  - Click "Delete" to remove selected chats

### Initial Configuration

#### 1. Configure Your AI Provider

1. Click **Admin** in the sidebar
2. Select **LLM Providers** tab
3. Choose your AI provider:
   - **OpenAI**: Enter your API key (get one from https://platform.openai.com)
   - **Claude**: Enter your Anthropic API key
   - **Ollama**: For running AI locally (no API key needed)
4. Click **Test** to verify the connection
5. Click **Save**

#### 2. Add Your Data Sources

1. In Admin, select **Sources** tab
2. Click **Add Source**
3. Choose a source type:
   - **Local Files**: Point to a folder on your computer
   - **S3/Minio**: Connect to cloud storage
   - **Database**: Connect to PostgreSQL or other databases
   - **API**: Connect to external data APIs
4. Fill in the required information
5. Click **Create**

Your data will be automatically indexed and ready to search.

#### 3. Customize Prompts (Optional)

1. In Admin, select **Prompts** tab
2. Click **Add Prompt**
3. Give it a name (e.g., "Technical Support", "Research Assistant")
4. Write your system prompt (instructions for the AI)
5. Click **Save**

You can now select this prompt when chatting.

### Chatting with Your Data

1. Click the logo or use the chat menu to start a conversation
2. (Optional) Select a prompt template from the dropdown
3. Type your question in the text box
4. Click **Send**

The AI will search through your indexed data and provide an answer with sources.

### Tips for Better Results

- **Be Specific**: "What are the sales figures for Q3?" is better than "Tell me about sales"
- **Use Context**: Reference specific documents or topics
- **Try Different Prompts**: Different prompts can give different perspectives
- **Check Sources**: The AI shows which documents it used for answers

## Managing Your System

### Common Tasks

**View what's running:**
```bash
make status
```

**Check if everything is healthy:**
```bash
make health
```

**View logs if something's wrong:**
```bash
make logs
```

**Stop BrainStack:**
```bash
make stop
```

**Restart everything:**
```bash
make restart
```

### Understanding Services

BrainStack runs several services in the background:

- **BrainStack App** (Port 3000): The main application
- **PostgreSQL**: Stores your configuration and metadata
- **Redis**: Speeds up repeated queries
- **Qdrant**: Stores vector embeddings for semantic search
- **Minio**: Object storage for files (like AWS S3)

You can access Minio's web interface at http://localhost:9001 (username: `minioadmin`, password: `minioadmin`)

## Troubleshooting

### "Services show Not Configured"
1. Go to Admin > Infrastructure
2. Click "Check Services"
3. Make sure all services show "Connected"
4. If not, try: `make restart`

### "Can't connect to localhost:3000"
1. Make sure BrainStack is running: `make status`
2. Check the logs: `make logs-app`
3. Try restarting: `make restart`

### "My changes don't appear"
If you modified configuration:
```bash
make restart
```

If you're a developer who modified templates:
```bash
make rebuild
```

### "Out of memory" or slow performance
BrainStack runs several services. Recommended minimum:
- 8GB RAM
- 10GB free disk space
- Quad-core processor

## Advanced Features

### Multi-language Interface

BrainStack supports 4 languages with full RTL (right-to-left) support for Arabic:
- Click the language selector in the top-right
- Your choice is saved automatically
- The entire interface switches instantly

### Infrastructure Management

Admin > Infrastructure lets you:
- Check which services are running
- View connection status
- Test connectivity
- See infrastructure health

### API Access

For developers, BrainStack provides a JSON API:

```bash
curl -X POST http://localhost:3000/api/query \
  -H "Content-Type: application/json" \
  -d '{"query": "What is in my documents?", "top_k": 5}'
```

## Getting Help

- **Check Logs**: `make logs` shows what's happening
- **Health Check**: `make health` verifies all services
- **Documentation**: See README.md for technical details
- **Issues**: Report bugs on GitHub

## Next Steps

1. ✅ Start BrainStack
2. ✅ Configure your AI provider
3. ✅ Add your first data source
4. ✅ Start chatting!

Enjoy using BrainStack! 🧠✨

---

**Quick Reference Card**

| Command | What it does |
|---------|-------------|
| `make start` | Start BrainStack |
| `make stop` | Stop BrainStack |
| `make status` | Show what's running |
| `make health` | Check if services are healthy |
| `make logs` | View all logs |
| `make restart` | Restart everything |
| `make help` | Show all commands |

**URLs**
- Application: http://localhost:3000
- Minio Console: http://localhost:9001
- Qdrant Dashboard: http://localhost:6333/dashboard
