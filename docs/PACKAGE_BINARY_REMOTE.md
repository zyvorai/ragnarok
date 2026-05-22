# Package Ragnarok as a client tarball

Build on a Linux host you control; hand the `.tar.gz` to customers.

## Customer tarball contents

| File | Purpose |
|------|---------|
| `install.sh` | **Start here** — automated install |
| `QUICKSTART.txt` | 5-step guide |
| `README.txt` | Full install / deploy / test |
| `ragnarok` | API server (:5010) |
| `frontend/dist/` | React UI |
| `install-client-deps.sh`, `test-package.sh` | Deps + smoke test |

## Build

```bash
./scripts/package-binary-remote.sh 212.8.252.194 sus --fetch
./scripts/package-binary-remote.sh 212.8.252.194 sus --reuse-build --fetch
```

Auto-installs Rust/Node on the build host unless `--skip-deps`.

## Customer install

```bash
tar xzf ragnarok-*-linux-amd64.tar.gz && cd ragnarok-*-linux-amd64
./install.sh
```
