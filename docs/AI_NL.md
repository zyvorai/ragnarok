# Natural Language Provisioning

Parse plain-English VM requests into structured specs.

## API

`POST /api/v1/ai/nlp/parse`

```json
{ "prompt": "Create Ubuntu 22.04 with 4GB RAM and 2 cores named web-01" }
```

## Modes

1. **Heuristic** (default) — regex/intent parsing in Rust, no external API.
2. **LLM** — set `OPENAI_API_KEY` (and optional `OPENAI_BASE_URL`, `OPENAI_MODEL`) for OpenAI-compatible APIs.

## CLI

```bash
rgn nlp "Create a 2 core 8Gi VM named app-1"
```

## UI

AI Dashboard → Natural Language tab; Create VM wizard integration.

Accuracy claims in marketing materials refer to heuristic/LLM-assisted parsing quality on sample prompts, not a separate ML model service.
