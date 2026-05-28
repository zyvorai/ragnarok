#!/usr/bin/env node
// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Full OpenAPI path indexer + TypeScript client generator for sdk/typescript/

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(__dirname, "..");
const openapiPath = path.join(root, "docs/openapi.yaml");
const outClient = path.join(root, "sdk/typescript/generated-client.ts");
const outTypes = path.join(root, "sdk/typescript/generated-paths.ts");

const yaml = fs.readFileSync(openapiPath, "utf8");

function extractPaths(content) {
  const paths = [];
  const lines = content.split("\n");
  let inPaths = false;
  for (const line of lines) {
    if (line.match(/^paths:\s*$/)) {
      inPaths = true;
      continue;
    }
    if (inPaths && line.match(/^[a-zA-Z]/)) break;
    if (inPaths) {
      const m = line.match(/^  (\/[^\s:]+):\s*$/);
      if (m) paths.push(m[1]);
    }
  }
  return paths;
}

const paths = extractPaths(yaml);

const methodLines = paths
  .map((p) => {
    const fn = p
      .replace(/^\//, "")
      .replace(/\{([^}]+)\}/g, "By$1")
      .replace(/[^a-zA-Z0-9]+/g, "_")
      .replace(/_+/g, "_")
      .replace(/^_|_$/g, "");
    const safe = fn || "root";
    return `  /** ${p} */\n  async ${safe}(init: RequestInit = {}): Promise<unknown> {\n    return this.call(${JSON.stringify(p)}, init);\n  }`;
  })
  .join("\n\n");

const client = `// Auto-generated — run: node scripts/generate-typescript-sdk.mjs
// ${paths.length} paths from docs/openapi.yaml

export type GeneratedClientOptions = { baseUrl: string; token?: string };

export class GeneratedRagnarokClient {
  constructor(private opts: GeneratedClientOptions) {}

  private async call(path: string, init: RequestInit = {}): Promise<unknown> {
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
      ...(init.headers as Record<string, string>),
    };
    if (this.opts.token) headers.Authorization = \`Bearer \${this.opts.token}\`;
    const res = await fetch(\`\${this.opts.baseUrl.replace(/\\/$/, "")}\${path}\`, { ...init, headers });
    if (!res.ok) throw new Error(\`HTTP \${res.status}: \${await res.text()}\`);
    return res.json();
  }

${methodLines}
}
`;

const types = `// Auto-generated path list (${paths.length} entries)
export const OPENAPI_PATHS = ${JSON.stringify(paths, null, 2)} as const;
export type OpenApiPath = (typeof OPENAPI_PATHS)[number];
`;

fs.writeFileSync(outClient, client);
fs.writeFileSync(outTypes, types);
console.log(`Generated ${paths.length} OpenAPI paths → sdk/typescript/`);
