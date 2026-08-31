# Using the Dashboard

Ragnarok is an Apple-style product console: sticky top nav, chapter localnav, a centered hero, then section bands. Ops tables live in a workbench — not a Finder sidebar. Use ⌘K / command palette when you need a route by name.

## Surfaces

| Need | Path | Top nav |
|------|------|---------|
| Home | `/` | Overview |
| VMs | `/vms` | VMs |
| Confidential | `/confidential` | Confidential |
| Intelligence | `/intelligence` | Intelligence |
| Platform | `/platform` | Platform |
| Settings | `/settings` | Settings |

Sibling pages (templates, backups, users, …) appear as **text links** in the product localnav under the global bar.

## Browse vs act

Inventory and status views are safe to explore. Mutating actions (deploy, migrate, sign, remediate) follow role gates and confirmation dialogs — review impact first.

## Related

- [Getting Started](getting-started.md)
- [Page-by-page guides](pages/README.md)

## Operate from the console (UX)

1. Open this route from the top nav, product localnav, or command palette and wait for live API data.
2. Use filters/search in the workbench when present; drill into a row for detail.
3. For mutating actions: confirm role gates and impact before applying.
4. **Empty / fail:** Check service health, auth, and that required CRDs/backends for this domain are installed.
5. **Success:** Live data loads; created/updated objects appear without error toasts.
