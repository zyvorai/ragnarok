# Apple editorial — Ragnarok UI

Ragnarok’s operator console follows an **Apple.com / AirPods** grammar: light-first, sparse chrome, full-bleed section bands, and ops tables nested in a workbench — not a glass ops dashboard.

## Tokens

CSS variables live in [`src/styles/apple-editorial.css`](../src/styles/apple-editorial.css) (`--ed-*`).

| Token | Light | Usage |
|-------|--------|--------|
| `--ed-bg` | `#f5f5f7` | Page parchment |
| `--ed-bg-alt` | `#ffffff` | Alternating bands |
| `--ed-ink` | `#1d1d1f` | Headings |
| `--ed-ink-secondary` | `#6e6e73` | Lede / labels |
| `--ed-accent` | `#0071e3` | Action Blue CTAs |
| `--ed-slab` | `#000000` | Dark product bands |
| `--ed-nav-h` | `48px` | Sticky global nav |

Themes collapse to **`light`** (default) and **`dark`**. Legacy Machina names remap in `src/stores/theme.ts`.

## Page rhythm

Every authenticated route should read as one product story:

1. **Global nav** (`.ed-nav`) — brand, primary links (Overview, VMs, Confidential, Intelligence, Platform, Settings), Create VM, Zyra, appearance.
2. **Product localnav** (`.ed-product-subnav`) — sibling routes or in-page chapter anchors (Overview, Compare, Fleet).
3. **Hero** (`EditorialHero` / `PageHeader`) — brand wordmark, one huge title, one lede, pill CTAs. Hero is the first viewport; no breadcrumbs or tab chips above it.
4. **Section bands** (`SectionBand` / `SectionCard`) — one job per band; alternate white / muted / black slab.
5. **Family slabs** (`.ed-feature-slab`) — tall product tiles, not card grids.
6. **Workbench** — tables, filters, and forms only.

## Login

Store chapter: full-bleed white hero (`login-store.css`) — wordmark → **Designed to operate.** → lede → Sign in / Learn more pills → quiet note. Credentials open as a parchment chapter after Sign in. Sticky `LoginStoreNav` (product links + appearance). English only.

## Primitives

| Component | Role |
|-----------|------|
| `EditorialPage` | Page root |
| `EditorialHero` | Centered product hero |
| `ProductSubnav` | Sticky chapter / sibling localnav |
| `SectionBand` | Full-bleed band |
| `FeatureSlab` | Family / capability tile |
| `CompareTable` | AirPods-style compare matrix |
| `Workbench` | Interactive table/form surface |
| `LearnMoreLink` | Text CTA with › |
| `PageHeader` | Same hero grammar for secondary routes |
| `SectionCard` | Band + workbench wrapper for ops pages |

Nav metadata: `src/utils/navGroups.ts`. Zyra is an overlay drawer (`ZyraRail`), not a persistent sidebar.

## Files

- Tokens: `src/styles/apple-editorial.css`
- Login: `src/styles/login-store.css`, `src/components/PremiumLoginShell.tsx`, `src/components/auth/LoginStoreNav.tsx`
- Shell: `src/components/Layout.tsx`
- Editorial kit: `src/components/editorial/`
