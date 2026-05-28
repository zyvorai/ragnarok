# Ragnarok TypeScript client

Track **5** — REST wrapper with full OpenAPI codegen.

## Hand-maintained client

```typescript
import { RagnarokClient } from "./ragnarok";

const client = new RagnarokClient({
  baseUrl: "http://localhost:5010",
  token: process.env.RAGNAROK_TOKEN,
});

await client.graphqlQuery("{ health { status version } }");
await client.getV7Phases(791, 840);
await client.inferTransformerNlp?.({ prompt: "scale the cluster" }); // via fetch to /intelligence/nlp/transformer
```

## Generated client (full OpenAPI paths)

```bash
node scripts/generate-typescript-sdk.mjs
# or: make sdk-gen  (when defined in Makefile)
```

CI runs the same generator and fails if `generated-client.ts` / `generated-paths.ts` drift from `docs/openapi.yaml`.

Outputs:

- `generated-client.ts` — one method per OpenAPI path
- `generated-paths.ts` — typed path list

```typescript
import { GeneratedRagnarokClient } from "./generated-client";
import { OPENAPI_PATHS } from "./generated-paths";
```
