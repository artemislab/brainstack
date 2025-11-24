# ✅ **1. ARCHITECTURE TECHNIQUE (FINALISÉE)**

**Objectif :** un système RAG modulaire, scalable, pouvant tourner localement ou en entreprise, entièrement pilotable via Docker Compose ou via le système interne d’autoload.

## 🏛️ **Vue d’ensemble**

```
                      ┌───────────────────────────────┐
                      │           USER UI              │
                      │  (HTMX Web App in Rust)        │
                      └──────────────┬────────────────┘
                                     │ (REST/gRPC Admin + Chat)
                                     ▼
                       ┌──────────────────────────────┐
                       │       RAG Controller         │
                       │   (Rust main application)    │
                       └───────┬───────────┬──────────┘
                               │           │
                               │           │ gRPC
                               │           ▼
                    ┌──────────▼──────────┐
                    │   Indexer Service   │ (Rust)
                    │  - File ingestion   │
                    │  - DB ingestion     │
                    │  - S3/Minio ingest  │
                    │  - Audio/PDF/etc    │
                    └───────┬─────────────┘
                            │ vectors
                            ▼
                  ┌────────────────────────┐
                  │    Vector Store         │
                  │ (Milvus / Qdrant / FAISS)│
                  └──────────┬─────────────┘
                             │ queries
                             ▼
            ┌─────────────────────────────────────────┐
            │       LLM / Reasoning Engine            │
            │   (OpenAI / Claude / Grok / Ollama)     │
            └─────────────────────────────────────────┘


```

---

## ⚙️ **Composants techniques**

### **1. Rust Web App (HTMX)**

* Interface admin
* Interface chatbot
* Pages de config
* Interactions type “server-side UI” (pas de SPA, donc moins lourd)

### **2. Rust RAG Controller**

* Orchestration complète
* Choix du LLM
* Choix du vector store
* Gestion de la sécurité
* API REST et gRPC unified

### **3. Indexer (Rust)**

Gère :

* PDF, images, audio → embeddable
* Bases SQL
* Fichiers locaux
* Dossiers montés
* S3 / Minio
* Streams (option entreprise)

**Capable d’utiliser des workers multiprocess Rust pour ingestion massive.**

### **4. Vector Store**

Support natif :

* **Milvus** (scalable)
* **Qdrant** (léger et rapide)
* **FAISS** (local / offline)

Dans Docker Compose, l’app détecte ce qui existe et l’utilise automatiquement.

### **5. Storage Layer (autodétectable)**

* PostgreSQL **ou** SQLite si rien d’autre
* S3 ou Minio pour fichiers bruts

### **6. LLM Adapter**

Choix à chaud :

* OpenAI
* Claude
* Grok
* Ollama (local)
* (Option) LM Studio serverless

### **7. Optional Runtime Helpers**

* Redis pour le caching s’il existe
* Sinon fallback interne en RAM

---

## 🔧 **SELF-MANAGED DOCKER**

L’app peut :

### **Mode 1 — “External Compose” (non invasif, recommandé)**

L’utilisateur crée son docker compose.
L’app détecte :

* Milvus ?
* Qdrant ?
* Minio ?
* PostgreSQL ?
* Redis ?

Et s’adapte automatiquement.

### **Mode 2 — “Auto-Spin” des Services**

L’utilisateur n’a pas les services →
L’app génère et lance automatiquement via la CLI :

```
ragctl deploy --with milvus minio postgres
```

⚠️ Sans toucher au docker.sock directement → elle génère un compose que l’utilisateur exécute.

---

# ✅ **2. FORMAT JSON STANDARD DES SOURCES**

**Chaque source de données est déclarée comme un objet standard.**

### 📄 **Exemple JSON**

```json
{
  "id": "src_001",
  "type": "local_path",
  "label": "Documents Internes",
  "path": "/mnt/data/docs",
  "icon": "https://cdn-icons-png/fluent/folder-open.png",
  "indexing": {
    "recursive": true,
    "file_types": ["pdf", "md", "txt", "jpg", "mp3"]
  }
}
```

### 🔥 Autres types disponibles

```json
{
  "type": "postgres",
  "label": "DB Production",
  "connection": "postgres://user:pass@host/db",
  "icon": "https://cdn-icons-png/fluent/database.png"
}
```

```json
{
  "type": "s3",
  "label": "Bucket Contrats",
  "bucket": "contrats-2024",
  "icon": "https://cdn-icons-png/fluent/cloud.png"
}
```

```json
{
  "type": "api",
  "label": "Service RH",
  "endpoint": "https://hr.api.company.com",
  "icon": "https://cdn-icons-png/fluent/link.png"
}
```

---

# ✅ **3. SPÉCIFICATION PRODUIT — VERSION PO (FINALISÉE)**

## 🎯 **Objectif du produit**

Créer un moteur RAG professionnel, robuste et flexible, utilisable :

* par une PME,
* par un développeur solo,
* par un service IT,
* ou en entreprise avec conformité et restrictions.

Le système doit pouvoir fonctionner **100 % local**, **hybride** ou **cloud**.

---

# 📌 **Fonctionnalités MVP**

## **A. Collecte & Indexation**

### L’utilisateur peut :

* ajouter des sources dans l’UI
* ou via un fichier JSON
* chaque source a :

  * un ID
  * un label
  * un type
  * une icône/image
  * sa config spécifique

### Types supportés (MVP)

* dossiers locaux
* fichiers individuels
* S3 / Minio
* bases SQL (PostgreSQL d’abord)
* URLs (crawl léger)
* images / audio / PDF

### Indexation automatique :

* scheduling
* delta indexing (option entreprise)

---

## **B. Chatbot**

Unifié, capable de :

* rechercher dans toutes les sources
* citer les extraits
* utiliser le LLM choisi
* appeler l’API via webhooks
* support du streaming de tokens

---

## **C. Configuration Admin**

L’utilisateur peut choisir :

### **1. Le LLM**

* OpenAI
* Claude
* Grok
* Ollama
* (Option) LM Studio

### **2. Le Vector Store**

* Milvus
* Qdrant
* FAISS (local)

### **3. Le Storage**

* PostgreSQL
* SQLite fallback
* S3 ou Minio

### **4. Les Prompts**

* Prompts par défaut
* Prompts custom
* Templates pré-définis

### **5. Docker Mode**

* Auto-detection
* External compose
* Auto-generated compose (clic → télécharge un fichier docker compose)

---

# 📌 **Fonctionnalités BONUS (pro version)**

* multi-tenancy
* access control RBAC
* audit logs
* scheduled full index
* hook système pour tests automatiques
* encryption at rest et en transit
* partitionnement du vector store

---

# 🏗️ **Résumé ultra bref**

Tu vas livrer :

* un **moteur RAG Rust**
* une **UI HTMX**
* une **interface admin**
* **JSON standardisé des sources**
* **choix de LLM, vector store, storage**
* **gestion docker : external ou auto-spin**
* **indexation multi-formats**
* **icônes pour chaque source**

Architecture conçue pour scaler, être propre, modulaire, et exploitable en entreprise ou local, minimal en coûts.

---

UI TEST:
```HTMX
<!doctype html>
<html lang="fr">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width,initial-scale=1">
  <title>BrainStack — Admin</title>
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;600;700&display=swap" rel="stylesheet">
  <style>
    :root{
      --bg:#f5f7fa; --panel:#ffffff; --muted:#6b7280; --accent:#0f5fff; --danger:#d9534f;
      --radius:8px; font-family:Inter,system-ui,-apple-system,Segoe UI,Roboto,"Helvetica Neue",Arial;
    }
    body{background:var(--bg); margin:0; color:#111;}
    header{background:linear-gradient(90deg,#f8fafc,#eef2ff); padding:14px 24px; display:flex; align-items:center; gap:16px; box-shadow:0 1px 0 rgba(16,24,40,0.03);}
    .brand{font-weight:700; color:var(--accent);}
    .container{max-width:1200px; margin:28px auto; padding:0 20px;}
    .grid{display:grid; grid-template-columns:260px 1fr; gap:20px;}
    nav{background:var(--panel); border-radius:var(--radius); padding:12px; box-shadow:0 6px 20px rgba(15,23,42,0.04);}
    .card{background:var(--panel); border-radius:var(--radius); padding:16px; box-shadow:0 6px 20px rgba(15,23,42,0.04);}
    .btn{background:var(--accent); color:#fff; padding:8px 12px; border-radius:6px; border:0; cursor:pointer;}
    input, textarea, select{width:100%; padding:8px 10px; margin-top:6px; border:1px solid #e6e9ef; border-radius:6px; background:#fff;}
    .small{font-size:13px; color:var(--muted);}
    .list-item{display:flex; gap:12px; align-items:center; padding:8px; border-radius:6px;}
    .icon{width:36px; height:36px; border-radius:6px; background:#f3f6ff; display:flex; align-items:center; justify-content:center; font-size:18px;}
    .muted{color:var(--muted); font-size:13px;}
    .row{display:flex; gap:10px; align-items:center;}
    footer{margin:24px 0; text-align:center; color:var(--muted); font-size:13px;}
  </style>
  <script src="https://unpkg.com/htmx.org@1.9.2"></script>
</head>
<body>
  <header>
    <div class="brand">BrainStack</div>
    <div class="small muted">Local RAG · Admin</div>
  </header>

  <div class="container">
    <div class="grid">
      <nav>
        <div style="font-weight:600; margin-bottom:8px">Navigation</div>
        <a href="/admin" class="list-item">Dashboard</a>
        <a href="/admin/sources" class="list-item">Sources</a>
        <a href="/admin/prompts" class="list-item">Prompts</a>
        <a href="/admin/providers" class="list-item">LLM Providers</a>
        <a href="/admin/infrastructure" class="list-item">Infrastructure</a>
        <a href="/chat" class="list-item">Chat</a>
      </nav>

      <main id="main-content">
        <!-- Content rendered here by server or HTMX -->
        {{ content }}
      </main>
    </div>

    <footer>© BrainStack — local-first RAG</footer>
  </div>
</body>
</html>

```
Mais assures toi que cette UI est flexible afin de ne pas copier colle le header et le footer a chaque fois ...

Page Sources (list + add) — /admin/sources

Server renders the main list. HTMX used for add/edit/delete.

Main fragment (server)

<div class="card">
  <div style="display:flex; justify-content:space-between; align-items:center;">
    <h3>Sources</h3>
    <button class="btn" hx-get="/admin/sources/new" hx-target="#modal" hx-swap="innerHTML">Ajouter une source</button>
  </div>

  <div id="sources-list" style="margin-top:12px;">
    <!-- server: render each source as below -->
    <!-- example item -->
    <div class="card list-item" style="margin-bottom:8px;">
      <div class="icon"><img src="https://cdn-icons-png.flaticon.com/512/716/716784.png" alt="icon" style="width:20px; height:20px"/></div>
      <div style="flex:1;">
        <div style="font-weight:600">Documents Internes</div>
        <div class="muted">type: local_path — /mnt/data/docs</div>
      </div>
      <div class="row">
        <button class="btn" hx-get="/admin/sources/edit/src_001" hx-target="#modal" hx-swap="innerHTML">Edit</button>
        <button class="btn" style="background:#ef4444" hx-post="/admin/sources/delete" hx-vals='{"id":"src_001"}' hx-swap="none">Suppr</button>
      </div>
    </div>
  </div>
</div>

<!-- modal area -->
<div id="modal"></div>


Add form returned by /admin/sources/new

<div class="card">
  <h4>Nouvelle source</h4>
  <form hx-post="/admin/sources/create" hx-target="#sources-list" hx-swap="innerHTML">
    <label>Label</label><input name="label" required />
    <label>Type</label>
    <select name="type" id="src-type" hx-trigger="change" hx-get="/admin/sources/form?type={{value}}" hx-target="#type-config" hx-swap="innerHTML">
      <option value="local_path">Local path</option>
      <option value="postgres">PostgreSQL</option>
      <option value="s3">S3 / Minio</option>
      <option value="api">API</option>
    </select>

    <div id="type-config" class="small muted" style="margin-top:8px">
      <!-- server returns config fields for selected type (path, conn string, bucket...) -->
    </div>

    <label>Icon (url)</label><input name="icon" placeholder="https://..." />
    <div style="margin-top:12px;">
      <button class="btn">Créer</button>
    </div>
  </form>
</div>


UX note : le champ icon est libre (URL). On peut proposer une galerie d’icônes par défaut via /assets/icons.

3) Prompts page — /admin/prompts

Small editor with list of prompts. HTMX used to save and update.

<div class="card">
  <div style="display:flex; justify-content:space-between;align-items:center;">
    <h3>Prompts</h3>
    <button class="btn" hx-get="/admin/prompts/new" hx-target="#modal" hx-swap="innerHTML">Ajouter</button>
  </div>

  <div id="prompts-list">
    <!-- server renders rows: name + snippet + actions -->
  </div>
</div>


Editor returned by /admin/prompts/new:

<form hx-post="/admin/prompts/create" hx-target="#prompts-list" hx-swap="innerHTML">
  <label>Nom</label><input name="name" required />
  <label>Prompt système</label><textarea name="content" rows="6"></textarea>
  <label>Visible pour</label><select name="scope"><option value="global">Global</option><option value="chat">Chat</option></select>
  <div style="margin-top:12px"><button class="btn">Sauver</button></div>
</form>

4) Providers (LLM) page — /admin/providers

Configure OpenAI / Claude / Ollama and test connection.

<div class="card">
  <h3>Providers</h3>
  <form hx-post="/admin/providers/save" hx-target="#providers-status" hx-swap="innerHTML">
    <label>Provider</label>
    <select name="provider">
      <option>openai</option><option>claude</option><option>grok</option><option>ollama</option>
    </select>
    <label>API Key / Config</label><input name="config" placeholder="key or endpoint or model path" />
    <div style="margin-top:10px;">
      <button class="btn">Save</button>
      <button class="btn" hx-post="/admin/providers/test" hx-vals='{"provider":"openai"}' hx-target="#providers-status" hx-swap="innerHTML">Tester</button>
    </div>
  </form>
  <div id="providers-status" class="small muted"></div>
</div>

5) Chat UI (client) — /chat

Minimal chat using HTMX to append messages.

<div class="card" style="display:flex; flex-direction:column; height:70vh;">
  <div id="chat-window" style="flex:1; overflow:auto; padding:12px;">
    <!-- messages inserted here -->
  </div>

  <form hx-post="/chat/send" hx-target="#chat-window" hx-swap="afterend" class="row" style="margin-top:8px;">
    <input name="question" placeholder="Posez votre question..." />
    <select name="prompt_id" style="width:220px;">
      <!-- list of prompts -->
    </select>
    <button class="btn">Envoyer</button>
  </form>
</div>


On server, /chat/send returns a <div class="card"> fragment (message from user + assistant) to append.

B — Endpoints (PO mapping) — what server must expose

Minimal set (Axum handlers):

GET /admin — dashboard

GET /admin/sources — render sources list

GET /admin/sources/new — return add form (type config partial)

GET /admin/sources/form?type=... — return type-specific config fields

POST /admin/sources/create — create source (body form or JSON). Return updated #sources-list fragment.

GET /admin/sources/edit/:id — edit form

POST /admin/sources/delete — delete

GET /admin/prompts — list prompts

POST /admin/prompts/create — create prompt

POST /admin/prompts/update — update

GET /admin/providers — providers page

POST /admin/providers/save — save provider config

POST /admin/providers/test — test connectivity and return success/error HTML fragment

GET /chat — chat page

POST /chat/send — handle chat message; calls RAG pipeline; returns HTML fragment

POST /api/query — JSON API for programmatic queries

POST /admin/infrastructure/provision — generate compose for requested services (returns download link or command)

POST /admin/infrastructure/check — health checks (returns status fragment)

GET /assets/icons — list of default icons (serve static)

Notes:

All POST endpoints should validate authentication in prod (JWT / session).

For UI fragments, server returns small HTML snippets to be swapped by HTMX.

C — Plan étape-par-étape (sprints) — livrables & critères

Je découpe en sprints fonctionnels. Pas de durées (tu choisis cadence). Chaque sprint = définition + livrable + critère d’acceptation.

Sprint 0 — Préparations (prérequis)

Livrables

Repo skeleton (Rust + Axum)

Templates folder + base.html

CI simple (build Rust binary)

Dockerfile minimal pour Rust server

AC (acceptance)

cargo build success

Server starts and serves GET /admin (static stub)

Sprint 1 — Core Chat + RAG stub

Livrables

Chat UI page (/chat) + HTMX form

POST /chat/send accepts question and returns canned answer (HTML fragment)

Basic RAG pipeline stub: retrieve nothing, format prompt, call mock LLM provider

AC

User can type question → server returns assistant fragment appended to chat

Logs show pipeline steps (retrieve → build prompt → call provider)

Sprint 2 — Sources JSON + Sources UI

Livrables

config/sources.json loader & validator

/admin/sources UI list and add form with HTMX

Server starts ingestion job for added local_path sources (scan, count files) — no embeddings yet

AC

Admin can add a local_path source via UI; server persists config and shows source in list

Ingestion job lists files found and status

Sprint 3 — Prompts + Providers admin

Livrables

/admin/prompts UI + CRUD

/admin/providers UI + save and test handler (mock test OK)

Persist prompts & provider config in Postgres or JSON fallback

AC

Admin can create prompt and select it in chat

Admin can save provider config; test endpoint returns success

Sprint 4 — Embeddings + Vector store (FAISS local)

Livrables

Implement embedding step (call external service or local model) — for MVP call OpenAI embeddings if configured, else fallback to dummy vectors

Integrate FAISS local (simple Python service or Rust binding) OR Qdrant if preferred

POST /admin/infrastructure/check shows vector store health

AC

Indexing a small doc produces embeddings and stored in vector store

Query pipeline retrieves top-k chunks

Sprint 5 — RAG end-to-end (Local LLM via Ollama or cloud)

Livrables

Full pipeline: ingest → chunk → embed → vector store → retrieve → build prompt → call LLM → respond

Chat reflects answers from real model (OpenAI if key present or call Ollama local sidecar)

AC

User asks a question about an indexed document → assistant answers using document content and provides source citation (filename + offset)

Sprint 6 — Infrastructure & Provisioning (compose gen)

Livrables

/admin/infrastructure UI to detect services (pg, redis, minio, ollama)

Button “Generate docker-compose” that produces compose files for selected services and returns a download or display of docker compose -f … up -d instructions

Healthcheck route to confirm started services

AC

If no PG found, admin can click “create PG” → server returns compose YAML and instructions to run it

After user runs compose, Admin UI check returns healthy

Sprint 7 — Multimedia ingestion (OCR + ASR via sidecar)

Livrables

Sidecar gRPC / HTTP stub for OCR & ASR (can be local Python or wrapper)

Integration hooks in indexer to call sidecar on images/audio, store transcriptions in index

AC

Upload image → text extracted and becomes searchable; upload audio → transcript searchable

Sprint 8 — Cache (Redis) + Performance hardening

Livrables

Redis cache integration for query results (TTL configurable in admin)

Metrics endpoints (simple counters) and logs

Basic auth + session for admin pages

AC

Repeated identical queries hit cache (measurable)

Admin can change TTL

Sprint 9 — Packaging & Release

Livrables

docker-compose.dev.yml with services (rust server, minio, postgres, redis, optional milvus/ollama flags)

Documentation: install guide, config examples (sources.json), sample docker compose generation flow

Example configmap for k8s

AC

Running docker compose -f docker-compose.dev.yml up boots a working stack with chat & admin; sample data indexable

Sprint 10 — Polish & Pilot

Livrables

UX polish (icons gallery for sources)

Error handling & retries

Pilot feedback loop: ship to 1-2 beta customers, collect logs & fix issues

AC

Beta customers can onboard via BYOS or auto-compose and index documents; first feedback ticket list addressed.

Sécurité & QoS (notes PO)

Auth mandatory en prod (session or JWT).

Sanitize uploads + size limits.

Rate limit API calls to external LLM providers to avoid bill shock.

Data locality policy visible in UI (cloud calls opt-in).

Backups PG + vector snapshots.

Détails pratiques & snippets utiles
Example sources.json entry with icon (complete)
{
  "sources": [
    {
      "id": "src_docs_internal",
      "type": "local_path",
      "label": "Documents internes",
      "path": "/data/docs",
      "icon": "https://cdn-icons-png.flaticon.com/512/716/716784.png",
      "indexing": {"recursive": true, "file_types":["pdf","md","txt","jpg","mp3"]},
      "enabled": true
    }
  ]
}

HTMX tips

Use hx-trigger="change" on selects to load dependent partials.

Use hx-vals to submit JSON-like payloads: hx-vals='{"id":"src_001"}'.

Return small fragments (not full page) to keep UI snappy.
