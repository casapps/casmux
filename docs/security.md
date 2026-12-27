# Security

casmux is an unreleased scaffold. The implemented CLI keeps configuration and
session metadata in per-user locations. Its saved session metadata may include
working directories and command paths; protect the user's data directory as
you would other local project metadata.

## Browser and server security

The source declares server-rendered routes including `/server/auth/login`,
`/server/auth/logout`, `/server/preferences`, `/server/healthz`,
`/server/security`, `/server/security/policy`, `/server/contact`,
`/server/docs/swagger` and `/server/docs/graphql`. The API router also declares
health and security routes under `/api/{api_version}/server/`. The CLI does
not start this router, and route declarations do not establish a running,
authenticated service. Do not expose the scaffold as a network service.

## Public health and well-known paths

The source declares `/server/healthz`, `/api/healthz`,
`/api/{api_version}/server/healthz`, `/.well-known/security.txt`,
`/.well-known/pgp-key.asc`, `/.well-known/llms.txt` and `/llms.txt`. These
paths are not currently served by the CLI application. No claim is made here
about live rate limiting, a deployed security policy or a working reporting
intake.

## Security reports

The source declares `/server/security/report/{tracking_id}` and
`POST /api/{api_version}/server/reports/{name}`, but the current CLI does not
serve them. This repository does not publish a configured reporting email or
live intake service. Do not include exploit details in a public issue.

## Local data

The current runtime stores session metadata in a per-user `sessions.json`
file. It does not launch or manage terminal processes. Do not treat the
existing server route declarations as proof that browser authentication or
cross-user isolation is operational.
