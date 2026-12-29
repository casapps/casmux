# Project Audit

Started: 2026-12-28
Scope: server-rendered pages, their API pairings, and page documentation.

## Current findings

- [ ] `tests/docker.sh` does not yet run the required full binary-validation suite: operator-token route cases, route content negotiation and the documented local IPC CLI read/write/failure checks are missing. AI.md PART 23, "Test Scripts" and "Testing Operator-Token Routes".
- [ ] `tests/e2e.sh` and `tests/e2e/` are missing. AI.md PART 23, "Browser E2E Testing" requires named SSR, no-JavaScript browser and full-browser scenarios for the project features.

## Documentation updates made

- `docs/index.md` and `docs/api.md` describe the registered server pages and API routes. The current dispatch implementation includes handlers for the page/API gaps that an earlier audit recorded; those stale findings were removed after a fresh route scan.
