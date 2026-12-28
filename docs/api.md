# API reference

The CLI starts the Axum router with `casmux --server user`. The public backend
implements a subset of the registered page and API routes; routes without a
backend implementation return a maintenance response. The authenticated
instance API and browser terminal are not complete.

## Declared API routes

The router declares versioned routes under `/api/{api_version}/server/`,
including public about, privacy, contact, help, terms, DPO, security,
preferences, health, reports, Swagger, GraphQL and MCP routes. It also declares
the convenience aliases `/api/healthz`, `/api/swagger`, `/api/graphql` and
`/api/mcp`.

The router also declares `POST /mcp` and browser WebSocket `GET /ws`. These
routes are registered, but authentication, the instance switcher, persistence
and browser terminal attachment are not implemented end to end.

## Local instance socket protocol

Local clients use the version 1 JSON-RPC protocol on each user's private
instance socket. This is separate from the HTTP API. The transport currently
implements attach, input, resize, detach and close with bounded newline-framed
messages and per-attachment output notifications. The current workspace and
pane method schemas are defined in [SPEC.md](https://github.com/casapps/casmux/blob/main/SPEC.md); their multi-pane PTY
implementation is in progress. Socket registry discovery is local metadata and
does not carry terminal traffic.

## Implemented backend slice

The router delegates these page requests to working handlers:

| Method | Path | Behavior |
| --- | --- | --- |
| `GET` | `/server/about` | About page |
| `GET` | `/server/privacy` | Privacy page |
| `GET`, `POST` | `/server/consent` | Consent preferences page and form submission |
| `POST` | `/server/ccpa` | CCPA opt-out form submission |
| `GET` | `/server/terms` | Terms page |
| `GET` | `/server/help` | Help page |
| `GET` | `/server/dpo` | Data protection contact page |
| `GET` | `/server/security/policy` | Security policy page |
| `GET` | `/server/security/thanks` | Security acknowledgments page |
| `GET` | `/server/healthz` | Shared public health response, rendered as HTML or text by content negotiation |

The versioned public JSON handlers currently cover `GET
/api/{api_version}/server/about`, `privacy`, `terms`, `help`, `dpo`,
`security/policy`, `security/thanks` and `healthz`. The unversioned
`/api/healthz` alias uses the same health API handler. The health response is
backed by a cached database read/write probe, an in-process cache round trip,
a writable data-directory probe and scheduler heartbeat. The response also
includes build metadata and process-local aggregate request counts. Request
totals reset on server restart, and external cache fallback, persisted request
counters, maintenance lifecycle details and data-set health registration are
not implemented yet. The consent and CCPA handlers are
server-rendered form actions; no separate API endpoints are registered for
them.

Other registered route identifiers, including the homepage, contact, login,
preferences, security report, MCP and interactive API documentation, do not
have working handlers in the current public backend and return a maintenance
response. Unknown paths return not found. The router's route
registration and bundled assets do not imply these services are operational.
No OpenAPI contract or GraphQL schema is currently published as an operational
API.

## Interactive documentation

The server registers `/server/docs/swagger` and `/server/docs/graphql` and
bundles local UI assets for both. Their current backend response is a
maintenance response until the API contracts and authenticated backend are
implemented.
