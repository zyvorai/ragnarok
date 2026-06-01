# Secure Dark Professional — Ragnarok UI

Design direction for the Ragnarok confidential computing dashboard: trustworthy, sharp, enterprise-grade dark UI with **solid surfaces** and **minimal decorative effects**.

## Token palette (default dark)

| Token | Hex | Usage |
|-------|-----|--------|
| Background | `#0A0C11` | App shell |
| Surface | `#11151C` | Cards, panels, navbar |
| Elevated | `#161B24` | Hover, inputs context |
| Border | `#1F2937` | Default borders |
| Border strong | `#374151` | Emphasis |
| Text primary | `#F1F5F9` | Headings |
| Text secondary | `#94A3B8` | Labels |
| Accent | `#3B82F6` | Primary actions |

CSS variables live in [`src/styles/themes.css`](../src/styles/themes.css) and [`src/styles/secure-design.css`](../src/styles/secure-design.css).

## Theme variants

Three variants share the **same solid surfaces**; only accent hues differ:

- **dark** — blue accent (`#3B82F6`)
- **steel** — cooler steel-blue accent (`#5d90f7`)
- **aurora** — purple/cyan accents on borders and active states

## Component classes

| Class | Purpose |
|-------|---------|
| `.overview-section-shell` | Page header / section wrapper |
| `.dash-card` / `.card-surface` | Content panels |
| `.glass-metric-card` | Stat tiles (solid; legacy name kept) |
| `.tab-chip` | Subnav tabs |
| `.page-context-bar` | Section kicker, breadcrumb, context chips |
| `.navbar-solid` | Top navigation |
| `.input-field` | Form inputs |
| `.btn-primary` / `.btn-secondary` / `.btn-danger` | Buttons |

## CloudOS shell (VMRogue IA, Secure Dark visuals)

Interaction patterns ported from VMRogue; all surfaces remain **solid Secure Dark** (no aurora, no `backdrop-filter`).

| Component | CSS / location | Role |
|-----------|----------------|------|
| Finder sidebar | `.finder-sidebar`, `.finder-item` | Collapsible left rail; favorites, ops, AI shortcuts |
| Browse mega menu | `.browse-mega-panel`, `.browse-filter-input` | Filterable grid of all `navGroups` routes |
| Page context bar | `.page-context-bar`, `.context-chip` | Section kicker, breadcrumb, cluster/scope chips |
| Command hero | `.command-hero` | Dashboard briefing + CTAs |
| Priority panel | `.priority-panel`, `.priority-item` | Top actionable items on home |
| Copilot drawer | `.copilot-drawer-panel` | Top-bar Copilot quick prompts |

Nav metadata lives in `src/utils/navGroups.ts` (`sectionId`, `allNavItems()`). Section accent colors use `.section-{overview|infrastructure|intelligence|tools}` on headers and context bars.

### Page rhythm (no duplicate kickers)

| Layer | Component | Shows |
|-------|-----------|--------|
| Wayfinding | `PageContextBar` | Section kicker (`.context-kicker`), breadcrumb, cluster/scope chips |
| Section nav | `SubnavTabs` | Sibling routes in the active nav group |
| Title row | `PageHeader` | Page title, subtitle, refresh/actions only — **no** section kicker |
| Content | `SectionCard` / `StatTile` | KPI tiles and section blocks |

Do not repeat the nav group name in both the context bar and `PageHeader`.

## Rules

- No `backdrop-filter` on dashboard surfaces
- Max radius `rounded-2xl` (16px); prefer `rounded-xl` (12px)
- Shadows: `shadow-sm` / `shadow-md` only on elevated UI (modals, dropdowns)
- Login: solid card on `#0A0C11` background; security footer cue on form

## Files

- Tokens: `src/styles/themes.css`, `src/styles/secure-design.css`
- Forms/buttons: `src/styles/machina-themes.css`
- Login: `src/zyvor-premium-login.css`, `src/components/PremiumLoginShell.tsx`
- Shared helpers: `src/utils/formClasses.ts`, `src/utils/themeSurface.ts`
