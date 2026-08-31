# Common workflows

## Purpose

Shortest useful paths after you sign in.

1. Open Overview (`/`) from [Getting Started](getting-started.md).
2. Use the [page index](PAGE_INDEX.md) to jump to the domain you need.
3. Confirm status on Activity when present.

## Related

- [Getting Started](getting-started.md)
- [Page-by-page guides](pages/README.md)
- [Using the Dashboard](using-the-dashboard.md)

## Typical jobs

| Job | Start |
|-----|--------|
| Create a VM | Top nav **Create VM** or `/vms/create` |
| Operate the fleet | **VMs** → workbench |
| Attest / trust | **Confidential** |
| Ask Zyra | Sparkle in the top nav |
| Identity / MFA | **Settings** |

## Operate from the console (UX)

1. Open the UI NodePort (see [Admin basics](admin-basics.md)). Sign in from the Store hero.
2. Use sticky top nav or product localnav — not a Finder sidebar.
3. Mutating actions stay behind role gates and confirmations.
4. **Empty / fail:** Check health, auth, and domain CRDs.
5. **Success:** Live data loads; mutations complete without error toasts.
