# Package Ragnarok as a client tarball

Build on a Linux host you control; hand the `.tar.gz` to customers. Public download
mirrors are published as GitHub Releases on **zyvorai/ephemera** (binary only —
Ragnarok source stays private). Ephemera itself remains Apache-2.0 / free.

## Customer tarball contents

| File | Purpose |
|------|---------|
| `install.sh` | **Start here** — automated install |
| `QUICKSTART.txt` | 5-step guide |
| `README.txt` | Full install / deploy / test |
| `LICENSING.md` / `AFTER-TRIAL.md` | Signed `trial.token` (Ed25519) → sales@zyvor.dev |
| `trial.token` | Issued at package time from `secrets/` (never shipped as source) |
| `ragnarok` | API server (:5010) |
| `frontend/dist/` | React UI |
| `install-client-deps.sh`, `test-package.sh` | Deps + smoke test |

## Build

```bash
./scripts/package-binary-remote.sh <ephemeral-ip> operator --fetch
./scripts/package-binary-remote.sh <ephemeral-ip> operator --reuse-build --fetch
```

Auto-installs Rust/Node on the build host unless `--skip-deps`. Artifacts land in `dist/`.

## Publish (public binary on Ephemera GitHub)

```bash
./scripts/publish-trial-release.sh 0.5.1
# → https://github.com/zyvorai/ephemera/releases/tag/ragnarok-v0.5.1
```

## Customer install

```bash
curl -LO https://github.com/zyvorai/ephemera/releases/download/ragnarok-v0.5.1/ragnarok-0.5.1-linux-amd64.tar.gz
tar xzf ragnarok-0.5.1-linux-amd64.tar.gz && cd ragnarok-0.5.1-linux-amd64
ls -l trial.token              # keep beside ./ragnarok
./install.sh
# edit ragnarok.env — then start ./ragnarok
# optional: export RAGNAROK_TRIAL_TOKEN="$(cat trial.token)"
curl -s http://127.0.0.1:5010/api/v1/license/status
```

After the signed `trial.token` expires: email **sales@zyvor.dev** for a renewed
JWT (minted only from the private repo via `scripts/trial-tool.py`).
