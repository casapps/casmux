# Security

casmux is unreleased. Its CLI starts named PTY instances as the invoking user
and stores instance discovery records in a per-user socket directory. Commands
run with that user's privileges. Working directories and command paths are
local data; protect the user's data and socket directories accordingly.

## Browser and server security

The server persona starts the HTTP router. The router includes server-rendered
routes such as `/server/auth/login`, `/server/preferences`, `/server/healthz`,
`/server/contact` and `/server/docs/swagger`, plus versioned API routes under
`/api/{api_version}/server/`. Several route handlers still return a maintenance
response because their services are not implemented. Route registration does
not mean authentication or a complete web application is available; review
each handler before exposing the listener beyond a trusted local network.

The consent and CCPA forms use a double-submit `csrf_token` cookie and hidden
form field. CSRF checks apply to frontend form actions when the request origin
is cross-site or unknown. Bearer requests and `/api/**` paths are outside the
CSRF check. The `web.csrf.enabled` setting defaults to `true`; `secure` accepts
`auto`, `true` or `false`; `exempt_paths` accepts glob patterns for frontend
paths only. Invalid patterns do not exempt a path. Disabling CSRF is intended
only for deployments with no browser forms.

## Public health and well-known paths

The source declares `/server/healthz`, `/api/healthz`,
`/api/{api_version}/server/healthz`, `/.well-known/security.txt`,
`/.well-known/pgp-key.asc`, `/.well-known/llms.txt` and `/llms.txt`. These
paths are handled by the server router, but some health, security and
well-known behavior is incomplete. No claim is made here about live rate
limiting or a working reporting intake.

## Security reports

The server router declares `/server/security/report/{tracking_id}` and
`POST /api/{api_version}/server/reports/{name}`, but the report intake service
is not implemented. This repository does not publish a configured reporting
email or live intake service. Do not include exploit details in a public issue.

## Local data

The current runtime stores registry metadata in a per-user `registry.json`
file and launches the instance command in a PTY. Instance sockets are
user-owned. The separate workspace and recovery state stores are not yet wired
into startup. Do not treat the server route declarations as proof that browser
authentication or cross-user isolation is operational.
