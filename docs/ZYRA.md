# Zyra AI Assistant

Zyra is the intelligent operating layer of Ragnarok — a context-aware infrastructure assistant with multi-provider LLM support, specialist agent routing, and approval-gated actions.

## Principles

1. **Deterministic-first** — collectors and engines produce facts; LLM synthesizes narrative only (`llm_assisted` label).
2. **Not a chatbot** — Zyra overlay drawer from the top nav; proactive insight cards on entity pages.
3. **Approval required** — all executable actions flow through the action queue.

## API (`/api/v1/zeus`)

| Method | Path | Description |
|--------|------|-------------|
| POST | `/ask` | Ask Zyra (threaded session, agent routing, proposed actions) |
| GET | `/ask/stream` | SSE stream (token events + final payload) |
| GET | `/sessions` | List user sessions |
| GET | `/sessions/{id}/messages` | Conversation history |
| GET | `/actions` | Pending action queue |
| POST | `/actions/{id}/approve` | Approve and execute action |
| POST | `/actions/{id}/reject` | Reject proposed action |
| GET | `/agents` | Selectable specialist agents |
| GET | `/routing` | Auto routing rule preview |
| GET/POST | `/providers` | AI provider CRUD (admin for mutations) |
| PUT/DELETE | `/providers/{id}` | Update/delete provider |
| POST | `/providers/{id}/test` | Health check |
| GET | `/models` | List models (`?provider_id=`) |

Legacy `/api/v1/intelligence/copilot/ask` remains for backward compatibility.

## Providers (Phase 1)

- OpenAI / Azure / custom OpenAI-compatible
- Anthropic Claude
- Ollama (local)

Configure in **Settings → Admin → AI Providers**. `OPENAI_API_KEY` auto-seeds a default provider on first boot.

## Specialist agents

Auto routing selects: Architect, DevOps, Kubernetes, Security, SRE, Cost Optimizer, AI Engineer. User override via agent selector in the Zyra drawer always wins.

## Architecture

```
collectors/ → engines/ → CopilotOrchestrator (deterministic)
                              ↓
                    ZeusOrchestrator (agent + LLM + actions)
                              ↓
                    zeus_sessions / zeus_messages / zeus_actions
```

## UI

- **Zyra drawer** — overlay from the top-nav sparkle on authenticated pages
- **ZyraProactiveCard** — Dashboard, VM Detail, Incidents
- **Intelligence → Zyra** — full-page Zyra panel

See also [INTELLIGENCE.md](./INTELLIGENCE.md) for the deterministic intelligence core.
