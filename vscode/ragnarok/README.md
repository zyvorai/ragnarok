# Ragnarok VS Code extension (Phase 16)

IDE integration for the Ragnarok platform.

## Commands

- **Ragnarok: Health Check** — `GET /health`
- **Ragnarok: Open Confidential Hub URL** — opens `{uiBase}/confidential`
- **Ragnarok: Show Phase Catalog** — `GET /platform/phases` summary
- **Ragnarok: List VMs (top 10)** — authenticated `GET /vms`
- **Ragnarok: Open Intelligence Hub** — opens `{uiBase}/intelligence`

## Settings

| Key | Default |
|-----|---------|
| `ragnarok.apiBase` | `http://127.0.0.1:5010` |
| `ragnarok.uiBase` | `http://127.0.0.1:5173` |
| `ragnarok.token` | JWT for authenticated API calls |

## Develop

```bash
cd vscode/ragnarok
npm install
npm run compile
```

Press F5 in VS Code to launch Extension Development Host.
