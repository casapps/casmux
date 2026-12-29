# casmux documentation

casmux is a Rust terminal multiplexer with per-user socket instances,
workspaces, panes, and local coding-agent workflows. CLI, TUI, and GUI clients
share the local runtime; the browser connects through the per-user server.

## Start here

- [Installation](installation.md): build binaries, build the container image,
  and install a supported server service.
- [CLI reference](cli.md): commands, key bindings, output, and shell
  completions.
- [Configuration](configuration.md): server configuration files and
  precedence.
- [Fonts and attribution](fonts.md): bundled fonts, exact file hashes, and
  upstream licenses.
- [API reference](api.md): REST, OpenAPI, GraphQL, MCP, and local socket
  control.
- [Security](security.md): authentication, CSRF, local data, public discovery,
  and security reporting.
- [Integrations](integrations.md): API and protocol endpoints, contact
  integrations, and desktop display support.
- [Development](development.md): Docker toolchain, verification gates, and
  GUI smoke checks.
- [Translating](translating.md): locale workflow and translation conventions.

## Product surfaces

The CLI manages named per-user instances and provides workspace and pane
commands, repository and batch helpers, output formatting, and shell
completions. The TUI and GUI provide socket, workspace, pane, preset, clone,
and terminal controls. The TUI file tree opens with the configured prefix and
F4; the GUI has a collapsible workspace file tree. Both keep file access
inside the persisted workspace root and use `$VISUAL`, `$EDITOR`, or the
operating system's default handler to open a file.

Editor-aware pane navigation is limited to direct `vi`, `vim`, `nvim`,
`view`, `helix`, and `hx` commands. In those panes, the configured previous
and next pane bindings send `Ctrl+W h` and `Ctrl+W l`; other panes use normal
casmux navigation. Clones copy structure and saved working directories but
start fresh login shells; they do not replay commands, SSH sessions, or
coding agents.

## Server and browser

Run the per-user HTTP server with `casmux --server user`. Its server-rendered
pages include the homepage, login, product information, help, contact,
privacy, consent, preferences, terms, DPO, security, health, Swagger UI, and
GraphiQL. Browser sessions can manage their own instances and attach to a live
pane over `/ws`. The server also provides the versioned REST API, OpenAPI,
read-only GraphQL, MCP Streamable HTTP, health text output, and the documented
well-known security and product discovery paths. See the [API reference](api.md)
for exact routes and response formats.

## Links

- [Source repository](https://github.com/casapps/casmux)
- Swagger UI path: `/server/docs/swagger`
- GraphiQL path: `/server/docs/graphql`

The paths above are text references because this documentation is hosted away
from a running casmux server.

## License

Source is MIT licensed; distributed binaries are GPL-3.0-or-later. See
[LICENSE.md](../LICENSE.md) for license texts and third-party notices.
