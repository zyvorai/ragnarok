---
name: Never use port 8080
description: User wants port 5010 instead of 8080 everywhere in the project
type: feedback
---

Never use port 8080. Use port 5010 for the backend/frontend HTTP port.

**Why:** User preference — they explicitly said "never use 8080 use 5010".

**How to apply:** When adding new services, configs, or documentation, always use port 5010 as the default HTTP port. Never default to 8080.
