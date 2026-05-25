# Ragnarok TypeScript client (minimal)

Track **5** — thin REST wrapper. Install by copying `ragnarok.ts` or publishing as `@zyvor/ragnarok` later.

```typescript
import { RagnarokClient } from "./ragnarok";

const client = new RagnarokClient({
  baseUrl: "http://localhost:5010",
  token: process.env.RAGNAROK_TOKEN,
});

const health = await client.health();
const vms = await client.listVms({ limit: 10 });
```

See [ragnarok.ts](./ragnarok.ts) for methods. Full OpenAPI client generation is planned for S2.
