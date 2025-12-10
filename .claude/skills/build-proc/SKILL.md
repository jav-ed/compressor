---
name: build-proc
description: Package manager and build process rules for this project
---

# Build Process & Package Management

## Instructions
**Package Managers**:
- **bun**: Used for local testing and development
- **pnpm**: Used internally by Cloudflare when final deployment
- **npm**: NEVER use npm - always use bun or pnpm

**Summary**:
- Local dev/test: `bun run dev`, `bun run build`
- Deployment: `pnpm install`, `pnpm run build`
- Never: `npm` commands

**The One Rule**: No npm, ever. Use bun locally, pnpm for Cloudflare.
