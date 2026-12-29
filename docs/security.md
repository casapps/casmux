# Security

casmux runs terminal commands with the operating-system privileges of the
user who launched the instance. A command, shell, SSH client, or coding agent
in a pane has the same access as that user. Keep local configuration, data,
instance sockets, and workspaces private to their owners.

## Browser and server security

The server can run in per-user or system service mode. Per-user instance
operations go through the owning user's relay and private instance socket;
the global registry contains discovery metadata and does not carry terminal
traffic. Browser login uses an authenticated user session. WebSocket upgrades
check the request origin, and browser attachment does not create or close an
instance. API and MCP bearer credentials are sent in the authorization header,
not in URLs.

Server-rendered write forms use CSRF tokens. The middleware checks the
double-submit cookie and form token for cross-site or unknown-origin browser
requests. Versioned API paths are outside the form CSRF check; operations that
change owner data still require their authorized owner token. Browser
preferences and owner tokens are kept separately, and token listings mask
secrets. Primary and linked token values are returned only on explicit
creation, reveal, or rotation operations.

Requests receive standard security headers and a request ID. Access and error
logs support configured formats, rotation and retention; sensitive credential
values are redacted. Routine HTTP outcomes are recorded locally without
per-request webhooks. Report and owner-token operations use their configured
rate limits; the browser-report endpoint also has a per-IP limit.

## Health and public discovery

The public health endpoints are `/server/healthz`, the optional `/healthz`
alias when `healthz.root.enabled=true` (disabled by default),
`/api/{api_version}/server/healthz`, `/api/healthz`, and the versioned
plain-text `/api/{api_version}/server/healthz.txt`. They expose the public
health snapshot, not operator paths or credentials. Text browsers receive a
server-rendered no-JavaScript HTML health page.

The server defines these public well-known and discovery paths:

| Path | Purpose |
| --- | --- |
| `/.well-known/security.txt` | Security contact and disclosure instructions. |
| `/.well-known/pgp-key.asc` | Public security key when a key is configured. |
| `/.well-known/llms.txt` and `/llms.txt` | Machine-readable product and route guidance. |
| `/api/autodiscover` | Discover the current API version. |

Unknown `/.well-known/*` entries return not found. Routes such as OpenID
Provider Metadata, WebFinger, Apple association, Android App Links, and
MTA-STS are not defined by casmux.

## Security reporting

Use the public `/server/security` page for disclosure guidance and
`/server/security/policy` for the coordinated disclosure policy. Human
submissions use the contact form at `/server/contact`; a successful security
report receives a tracking link at `/server/security/report/{tracking_id}`.
The server can encrypt a report to the configured PGP key when one is
available.

Browser-generated reports use
`POST /api/{api_version}/server/reports/{name}`. Supported names are `csp`,
`nel`, `default`, `deprecation`, `intervention`, `crash`, and `error`. The
endpoint checks the report media type, limits report bodies to 64 KiB, applies
a per-IP limit, and returns an empty `204 No Content` response on success.
This machine endpoint is not the human security disclosure form.

## Local data and external services

Instance records, sockets, workspaces, panes, and process output belong to the
local operating-system user. A workspace file tree is confined to its
persisted root and rejects paths outside it, including paths reached through
symlinks. Cloning starts fresh login shells and does not copy or replay a
running process, SSH connection, or coding agent.

The built-in contact challenge is the default. An external CAPTCHA provider
is opt-in and receives the challenge data and visitor IP needed for
verification. casmux does not send terminal commands, output, environment
values, or workspace state to that provider.
