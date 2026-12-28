# Integrations

No external identity provider, hosted service, webhook, or remote data source
is currently integrated into the running CLI scaffold. The intended product
keeps terminal and coding-agent data local; see the product requirements in
[IDEA.md](https://github.com/casapps/casmux/blob/main/IDEA.md).

## Declared server protocols

The user-mode server registers browser WebSocket `/ws`, MCP routes `/mcp` and
`/api/mcp`, Swagger and GraphQL routes, and well-known paths for security
reporting and `llms.txt`. The public page subset works, while authenticated
browser access, terminal attachment, MCP, Swagger and GraphQL remain
incomplete.

## Platform integrations

The GUI build is intended to support X11 and Wayland. The current GUI surface
and backend verification are unfinished. The TUI uses the host terminal's
display and font settings; the current TUI surface is unfinished as well.

There are no published app association files, federation flows, webhook
contracts or supported client bootstrap endpoints.
