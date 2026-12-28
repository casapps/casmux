# Project Audit

Started: 2026-12-28
Scope: server-rendered pages, their API pairings, and page documentation.

## Pass 5: Spec Compliance

- [ ] Home and browser terminal: AI.md PART 15 "Homepage Rendering" and "Instance Switcher (Core)", IDEA.md `### Page routes` / `### Homepage`, and SPEC.md `## Web Client` require an authenticated instance switcher and `/ws` terminal protocol. `src/server/mod.rs` registers `/` and `/ws`, but `src/server/backend.rs` has no `Home` or `WebSocket` dispatch arm; both fall through to `503 MAINTENANCE`.
- [ ] Health page and API: AI.md PART 15 `### /server/healthz Response Formats` requires the public HTML page and shared health representation for versioned and alias API routes. `src/server/mod.rs` registers `/server/healthz`, `/api/{api_version}/server/healthz` and `/api/healthz`, but `src/server/backend.rs` has no `HealthPage` or `HealthApi` dispatch arm; requests fall through to `503 MAINTENANCE`.
- [ ] Contact and report intake: AI.md PART 15 `### /server/contact` and PART 11 `### Security Report Storage & Operator Workflow` define the contact form, its API pair, security report page and report API. `src/server/mod.rs` registers these routes, but `src/server/backend.rs` has no `ContactPage`, `ContactSubmit`, `ContactApi`, `ContactApiSubmit`, `SecurityReportPage` or `ReportsApi` dispatch arm; requests fall through to `503 MAINTENANCE`.
- [ ] Login, logout and preferences: AI.md PART 15 `### Login Page`, `### Preferences and Help Hubs (page registry)`, and PART 8's per-system-user token contract require working session entry and preference pages/actions. `src/server/mod.rs` registers login, logout, preferences, and sync routes, but `src/server/backend.rs` has no corresponding dispatch arms; requests fall through to `503 MAINTENANCE`.
- [ ] MCP page and endpoint: AI.md PART 11 `### MCP Endpoint` requires the authenticated MCP endpoint; PART 15's help-page registry requires `/server/help/mcp`. The router registers MCP help and endpoint routes, but `src/server/backend.rs` has no `McpHelpPage`, `McpHelpApi` or `McpApi` dispatch arm; requests fall through to `503 MAINTENANCE`.
- [ ] Security overview and API: AI.md PART 15 requires the public security page and its report entry points. The router registers `/server/security` and `/api/{api_version}/server/security`, but `src/server/backend.rs` has no `SecurityPage` or `SecurityApi` dispatch arm. Only the policy and acknowledgments page/API pairs are currently dispatched.
- [ ] Interactive API documentation: AI.md PART 15's "Interactive API documentation pages" requires working `/server/docs/swagger` and `/server/docs/graphql` pages with local tools and non-JavaScript fallbacks. The router registers those pages and their APIs, but `src/server/backend.rs` has no `SwaggerPage`, `GraphqlPage`, `SwaggerApi` or `GraphqlApi` dispatch arm; requests fall through to `503 MAINTENANCE`.

## Documentation updates made

- `docs/index.md` now lists the public pages and JSON handlers actually dispatched, identifies consent/CCPA as server-rendered form actions, and points to the API route coverage.
- `docs/api.md` now separates implemented page/API handlers from registered routes that still return maintenance responses.

