# casmux documentation

casmux is an unreleased Rust terminal multiplexer project. The current build
starts named per-user PTY instances and provides CLI, TUI and GUI socket
managers. Workspace and pane workflows and the authenticated web server remain
unfinished; see the current implementation notes below and
[IDEA.md](https://github.com/casapps/casmux/blob/main/IDEA.md) for product scope.

## Start here

- [Installation](installation.md): build the current app from source.
- [CLI reference](cli.md): commands and completion generation.
- [Configuration](configuration.md): current user and system config files.
- [Fonts and attribution](fonts.md): bundled font files and license notices.
- [API reference](api.md): declared server routes and current implementation
  status.
- [Security](security.md): local data boundaries and the incomplete server
  surface.
- [Integrations](integrations.md): current external integration status.
- [Development](development.md): Docker toolchain and contribution workflow.
- [Translating](translating.md): translation work when localization is
  implemented.

## Current behavior

The CLI can list, create and close named local PTY instances. Instance
discovery metadata lives in a private per-user registry and terminal traffic
uses each instance's local socket. The GUI and TUI currently manage sockets;
they do not provide the complete workspace and pane behavior in IDEA.md. The
CLI starts a per-user HTTP server with `casmux --server user`. Its backend
currently serves the About, Privacy, Consent, Terms, Help, DPO, Security
Policy, Security Thanks and health pages, along with public About, Privacy,
Terms, Help, DPO, Security Policy, Security Thanks and health JSON endpoints.
Consent and CCPA changes use the server-rendered POST forms. The health
endpoint exposes cached database, in-process cache, disk and scheduler probes,
build metadata and process-local request counts; totals reset when the server
restarts. External cache fallback, persisted request metrics, maintenance
lifecycle state and data-set health registration are not implemented yet. The
homepage, authenticated instance switcher, browser terminal and remaining
server routes are not complete yet; see the [API reference](api.md) for the route inventory
and current backend coverage.

## Links

- [Source repository](https://github.com/casapps/casmux)
- API documentation route: `/server/docs/swagger` (registered by the server;
  currently returns a maintenance response)
- GraphiQL route: `/server/docs/graphql` (registered by the server; currently
  returns a maintenance response)

## License

Source is MIT licensed; distributed binaries are intended to use
GPL-3.0-or-later. See the repository's [LICENSE.md](https://github.com/casapps/casmux/blob/main/LICENSE.md).
