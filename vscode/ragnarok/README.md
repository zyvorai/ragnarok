# Ragnarok VS Code extension (v0.4.1)

IDE integration for the Ragnarok confidential platform API.

## Features

- **VM tree** in the Explorer sidebar (`Ragnarok VMs`) with status badges
- **Start / stop VM** from the tree context menu or command palette
- Health check, phase catalog, and quick links to Confidential Hub / Intelligence UI

## Install (local)

```bash
cd vscode/ragnarok
npm install
npm run compile
code --install-extension .
```

Or package with `vsce package` and install the `.vsix`.

## Settings

| Setting | Default | Description |
|---------|---------|-------------|
| `ragnarok.apiBase` | `http://127.0.0.1:5010` | API origin (no `/api/v1` suffix) |
| `ragnarok.uiBase` | `http://127.0.0.1:5173` | Frontend origin for deep links |
| `ragnarok.token` | *(empty)* | JWT bearer token for authenticated calls |

## Commands

- `Ragnarok: Refresh VM Tree`
- `Ragnarok: Start VM` / `Ragnarok: Stop VM` (requires tree selection)
- `Ragnarok: Health Check`
- `Ragnarok: Show Phase Catalog`
