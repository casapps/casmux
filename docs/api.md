# API reference

The server exposes a versioned public API under
`/api/{api_version}/server/`. The versioned OpenAPI document is served by
`GET /api/{api_version}/server/swagger`; the interactive pages are
`/server/swagger` and `/server/graphql`.

## Public API routes

| Method | Path | Behavior |
| --- | --- | --- |
| `GET` | `/api/{api_version}/server/about` | Public product and build information |
| `GET` | `/api/{api_version}/server/privacy` | Privacy policy and browser preference state |
| `GET`, `POST` | `/api/{api_version}/server/contact` | Contact form metadata and report submission |
| `GET` | `/api/{api_version}/server/help` | Help content |
| `GET` | `/api/{api_version}/server/help/mcp` | MCP connection guidance and tool inventory |
| `GET` | `/api/{api_version}/server/terms` | Terms of use |
| `GET` | `/api/{api_version}/server/dpo` | Data protection contact information |
| `GET` | `/api/{api_version}/server/security` | Security disclosure information |
| `GET` | `/api/{api_version}/server/security/policy` | Coordinated disclosure policy |
| `GET` | `/api/{api_version}/server/security/thanks` | Public researcher acknowledgements |
| `GET` | `/api/{api_version}/server/auth/check` | Bearer-token validity and principal kind |
| `GET` | `/api/{api_version}/server/healthz` | Cached health document; JSON by default, negotiates text |
| `GET` | `/api/{api_version}/server/healthz.txt` | Cached health document as `text/plain` |
| `GET`, `POST` | `/api/{api_version}/server/preferences` | Read or update browser preferences |
| `GET` | `/api/{api_version}/server/preferences/sync` | Export browser preferences |
| `GET` | `/api/{api_version}/server/preferences/sync/import` | Import browser preferences |
| `GET` | `/api/{api_version}/server/swagger` | OpenAPI 3.1 document |
| `GET`, `POST` | `/api/{api_version}/server/graphql` | Read-only GraphQL query endpoint |
| `POST` | `/api/{api_version}/server/mcp` | MCP Streamable HTTP endpoint |
| `POST` | `/api/{api_version}/server/reports/{name}` | Submit a browser-generated report |

Discovery is available at `GET /api/{api_version}` and
`GET /api/autodiscover`. Direct aliases are `/api/healthz`, `/api/swagger`,
`/api/graphql`, `/api/mcp`, and `/mcp`.

## Health responses

The health document is built from the cached health snapshot. The regular
endpoint negotiates JSON or plain text and returns the aggregate health status
as its HTTP status. The `.txt` endpoint always returns `text/plain; charset=utf-8`
with the same health fields and status calculation. Health probes are excluded
from request counters.

The web page `/server/healthz` renders the same snapshot with a localized HTML
view. `/server/healthz.txt` is an API representation, not an HTML page.

## Local instance socket protocol

Local clients use the version 1 JSON-RPC protocol on each user's private
instance socket. This is separate from the HTTP API. It carries authenticated
workspace and pane operations and does not carry terminal traffic through the
socket registry. See [SPEC.md](../SPEC.md) for the method and data contracts.
