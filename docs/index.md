# casmux documentation

casmux is an unreleased terminal multiplexer project. The current application
is an early scaffold, and many of the GUI, TUI, server and terminal-session
features described in [IDEA.md](https://github.com/casapps/casmux/blob/main/IDEA.md)
are still unfinished.

## Start here

- [Installation](installation.md): build the current app from source.
- [CLI reference](cli.md): commands and completion generation.
- [Configuration](configuration.md): current user and system config files.
- [API reference](api.md): declared server routes and current implementation
  status.
- [Security](security.md): local data boundaries and the incomplete server
  surface.
- [Integrations](integrations.md): current external integration status.
- [Development](development.md): Docker toolchain and contribution workflow.
- [Translating](translating.md): translation work when localization is
  implemented.

## Current behavior

The implemented CLI stores session metadata in a per-user data file. It does
not launch terminal processes. The server router and page templates are in the
source tree, but the CLI does not start a server and the declared routes are
not a complete running web application.

## Links

- [Source repository](https://github.com/casapps/casmux)
- API documentation route: `/server/docs/swagger` (declared in source; not
  currently served by the CLI)
- GraphiQL route: `/server/docs/graphql` (declared in source; not currently
  served by the CLI)

## License

Source is MIT licensed; distributed binaries are intended to use
GPL-3.0-or-later. See the repository's [LICENSE.md](https://github.com/casapps/casmux/blob/main/LICENSE.md).
