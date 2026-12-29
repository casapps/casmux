# Integrations

## HTTP API and browser protocols

The server exposes its versioned REST API, OpenAPI 3.1, read-only GraphQL, and
MCP Streamable HTTP. MCP clients use a bearer token authorized for that user's
tools. The browser connects to `/ws` using its authenticated session and a
same-origin WebSocket upgrade; it can manage that user's instances,
workspaces, and panes and attach to a live pane. It cannot supply a command,
environment, user identity, or arbitrary server-side path in a control
request. See the [API reference](api.md) and [security guide](security.md).

Public discovery endpoints are `GET /api/autodiscover`,
`GET /api/{api_version}`, `GET /llms.txt`, and `GET /.well-known/llms.txt`.
Security discovery uses `/.well-known/security.txt` and, when configured,
`/.well-known/pgp-key.asc`. Swagger UI and GraphiQL are served at
`/server/docs/swagger` and `/server/docs/graphql`.

## Contact and security reporting

The contact and human security-report forms use local validation and storage,
with optional SMTP delivery when configured. The server can verify contact
challenges with the built-in challenge or an explicitly configured reCAPTCHA
or hCaptcha provider. External CAPTCHA verification sends the provider the
challenge token and required request metadata, including the visitor IP where
the provider supports it. Provider credentials belong in the server's secret
configuration.

Browser-generated security reports use the API routes documented in the
[API reference](api.md); they are distinct from a researcher's human
disclosure report.

## Local development and platform integration

CLI, TUI, GUI, and coding-agent panes use the local instance and workspace
runtime. Agent processes, commands, terminal output, and workspace data stay
on the user's machine. Shell integration can generate completions and setup
snippets for Bash, Zsh, Fish, and PowerShell.

The GUI supports X11 and Wayland on supported Linux and BSD targets. The TUI
uses the host terminal's display and font settings; app-rendered GUI and
terminal surfaces can use the bundled font families documented in
[Fonts](fonts.md). The workspace file tree is rooted at the persisted
workspace directory, rejects path escapes, and opens files with `$VISUAL`,
`$EDITOR`, or the operating system's default handler.

## Unsupported federation endpoints

casmux does not define OpenID Connect or OAuth provider metadata, WebFinger,
Android App Links, Apple Universal Links, federation endpoints, or public
webhook delivery. Unknown `/.well-known/*` paths return `404`.
