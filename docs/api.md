# API reference

The HTTP API version is configured by `server.api_version`; the default is
`v1`. Versioned endpoints use `/api/{api_version}`. The API is separate from
the local instance socket protocol described at the end of this page.

## Versioned endpoints

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/api/{api_version}` | Discover the versioned API and its routes. |
| `GET` | `/api/{api_version}/server/about` | Product and build information. |
| `GET` | `/api/{api_version}/server/privacy` | Privacy policy and browser preference state. |
| `GET`, `POST` | `/api/{api_version}/server/contact` | Read contact form metadata or submit a report. |
| `GET` | `/api/{api_version}/server/help` | Help content. |
| `GET` | `/api/{api_version}/server/help/mcp` | MCP endpoint and connection guidance. |
| `GET` | `/api/{api_version}/server/terms` | Terms of use. |
| `GET` | `/api/{api_version}/server/dpo` | Data-protection contact information. |
| `GET` | `/api/{api_version}/server/security` | Security disclosure information. |
| `GET` | `/api/{api_version}/server/security/policy` | Coordinated disclosure policy. |
| `GET` | `/api/{api_version}/server/security/thanks` | Public researcher acknowledgements. |
| `GET` | `/api/{api_version}/server/auth/check` | Check bearer-token validity and principal kind. |
| `GET` | `/api/{api_version}/server/preferences` | Read browser preferences. |
| `POST` | `/api/{api_version}/server/preferences` | Update browser preferences. |
| `GET` | `/api/{api_version}/server/preferences/sync` | Export preferences to a short-lived sync code. |
| `GET` | `/api/{api_version}/server/preferences/sync/import` | Import preferences with a sync code. |
| `GET` | `/api/{api_version}/server/preferences/tokens` | List the authenticated owner's tokens. |
| `POST` | `/api/{api_version}/server/preferences/tokens/primary` | Create an owner primary token. |
| `POST` | `/api/{api_version}/server/preferences/tokens/primary/reveal` | Reveal an eligible primary token once. |
| `POST` | `/api/{api_version}/server/preferences/tokens/primary/rotate` | Rotate the primary token. |
| `DELETE` | `/api/{api_version}/server/preferences/tokens/primary` | Delete the owner and its tokens. |
| `POST` | `/api/{api_version}/server/preferences/tokens` | Create a linked owner token. |
| `POST` | `/api/{api_version}/server/preferences/tokens/{token_id}/reveal` | Reveal an eligible linked token once. |
| `POST` | `/api/{api_version}/server/preferences/tokens/{token_id}/rotate` | Rotate a linked token. |
| `PATCH` | `/api/{api_version}/server/preferences/tokens/{token_id}` | Update a linked token's name or expiry. |
| `DELETE` | `/api/{api_version}/server/preferences/tokens/{token_id}` | Revoke a linked token. |
| `GET` | `/api/{api_version}/server/healthz` | Read the cached health snapshot. |
| `GET` | `/api/{api_version}/server/healthz.txt` | Read the same health fields as plain text. |
| `GET` | `/api/{api_version}/server/metrics[/{service}]` | Internal metrics endpoints; each service requires its own bearer token. They are excluded from OpenAPI, GraphQL and MCP documentation. |
| `GET` | `/api/{api_version}/server/swagger` | OpenAPI 3.1 document. |
| `GET`, `POST` | `/api/{api_version}/server/graphql` | Read-only GraphQL query endpoint. |
| `POST` | `/api/{api_version}/server/mcp` | MCP Streamable HTTP endpoint. |
| `POST` | `/api/{api_version}/server/reports/{name}` | Submit a supported browser report; success is `204 No Content`. |
| `GET` | `/api/autodiscover` | Discover the current API version. |

## Direct aliases and documentation pages

The following direct aliases use the current API version without an explicit
version segment:

| Method | Path | Alias |
| --- | --- | --- |
| `GET` | `/api/healthz` | Versioned health endpoint. |
| `GET` | `/api/metrics[/{service}]` | Versioned internal metrics endpoint; uses the matching per-service bearer token. |
| `GET` | `/api/swagger` | Versioned OpenAPI document. |
| `GET`, `POST` | `/api/graphql` | Versioned GraphQL endpoint. |
| `POST` | `/api/mcp` | Versioned MCP endpoint. |
| `POST` | `/mcp` | MCP root alias. |

Browser documentation pages are `GET /server/docs/swagger` and
`GET /server/docs/graphql`. They link to the API's Swagger UI and GraphiQL
surfaces; the API documents themselves are at the versioned
`/api/{api_version}/server/swagger` and `/api/{api_version}/server/graphql`
paths above.

## Authentication and ownership

Public information, contact, preference, health, and documentation routes use
the request context described by their operation. `/server/auth/check` and
MCP requests use bearer authentication. Owner-token operations require an
authorized owner context, and each operation enforces its primary or linked
token scope. Token values are returned only for explicit creation, reveal, or
rotation operations; list responses contain masked token metadata. The API
does not accept a user identity in a request body to select another user's
data.

## Response formats and content types

JSON API responses use `application/json; charset=utf-8`. Plain-text
representations use `text/plain; charset=utf-8`. The health `.txt` endpoint is
always plain text. Other registered versioned API operations also accept a
`.txt` suffix, for example `/api/v1/server/about.txt`; that form dispatches to
the same operation and forces the text representation. MCP is protocol-native
and is not passed through the generic API text serializer.

For versioned API operations, representation selection follows this order:

1. A `.txt` path always selects text.
2. An exact `Accept: application/json` media range selects JSON.
3. An exact `Accept: text/plain` media range selects text.
4. A detected HTTP tool (`curl`, `wget`, `httpie`) or text browser (`lynx`,
   `w3m`, `links`) selects text when neither explicit media range applies.
5. Other clients receive JSON.

Media types are parsed as complete, case-insensitive type/subtype values;
`application/jsonp` is not JSON. A range with `q=0` is treated as absent,
other parameters such as `charset` are ignored, and unsupported `Accept`
values do not produce `406 Not Acceptable`. Errors from negotiable API routes
use the selected representation as well. The versioned health response keeps
its aggregate health status as the HTTP status in both JSON and text forms.

Browser routes use their HTML/JSON/text response negotiation and text-browser
HTML is the no-JavaScript variant. Their `Accept` rules are distinct from the
API rules: `Accept: text/html` is an explicit HTML choice on a frontend route,
but not on `/api/**`.

The browser report endpoint returns an empty `204 No Content` response on
success. This follows the HTTP status contract; a successful 204 has no body.

## Local instance socket protocol

The local client protocol is version 1 JSON-RPC over each user's private
`{name}.sock`. It carries instance, workspace, and pane control; terminal
streams use per-instance sockets rather than the global discovery registry.
See [SPEC.md](../SPEC.md) for the full method, parameter, result, and error
contracts.

| Method | Parameters | Behavior |
| --- | --- | --- |
| `instance.clone` | `name`, `new_name` | Copies instance structure, workspace roots, layouts, synchronized-input settings, and pane working directories. Every cloned pane starts a fresh login shell; running commands, SSH sessions, agents, output, and process state are not copied or replayed. |
| `workspace.clone` | `name`, `workspace`, `new_name` | Copies one workspace, its panes, root, layout, synchronization setting, and pane working directories, then starts fresh login shells. |
| `pane.clone` | `name`, `workspace`, `pane`, `new_name` | Creates an adjacent pane at the source pane's saved working directory and starts a fresh login shell. |

Clone destination names must be unused case-insensitively. If process startup
or persistence fails, the operation stops the processes it started and
removes its partial clone; the source remains unchanged.
