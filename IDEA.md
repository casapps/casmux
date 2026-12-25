## Project description

casmux is a single-binary terminal multiplexer for developers. It brings the
persistent session management of screen and tmux together with herdr-style
workspaces and coding-agent orchestration, and includes the common plugin
features users otherwise have to install and maintain. It is designed for
interactive local and remote terminal work, from small displays to large
desktops, with useful defaults and no required configuration.

## Project variables

project_name: casmux
project_org: casapps
internal_name: casmux
internal_org: casapps

## Business logic

### Product surfaces and platforms

- Provide GUI, TUI, and CLI surfaces over the same session and agent
  capabilities. Automatically choose the best available surface and allow the
  user to explicitly select one.
- Provide an optional web client: a browser terminal for attaching to and
  controlling sessions without SSH or a native client. It is off until the user
  starts it and always requires a login.
- Support X11 and Wayland as first-class Linux and BSD GUI backends.
- Support terminal workflows on Linux, macOS, Windows, and BSD. Respect
  terminal size and remain usable from narrow phone-sized terminals through
  large desktop displays.
- Work without mandatory configuration. Settings and key bindings can be
  customized by the user.

### Sessions and terminal workflows

- Manage persistent sessions containing named windows and panes. Support
  create, attach, detach, switch, list, rename, clone, and kill operations.
- Run ordinary shells, commands, SSH connections, and coding agents in panes.
  Keep a pane's working directory when creating a related window or pane.
- Keep sessions available through client detaches and recover session layout
  after application restarts or system interruptions. Offer saved snapshots and
  a restore picker. By default, restore layout and working directories without
  restarting prior commands; restarting commands requires an explicit user
  choice.
- Support common multiplexer controls: splits, pane navigation and resizing,
  window navigation and reordering, layouts, zoom, copy mode, scrollback,
  clipboard integration, mouse interaction, and nested multiplexer use.
- Support synchronized pane input, sending a command or input to selected or
  all panes, joining windows into panes, breaking panes into windows, and
  session and window switchers with consistent numbering within each layer.
- Provide status indicators for the active session, window, pane, prefix,
  copy mode, and synchronized input. Show useful Git and process state, and
  support optional availability/weather information. Adapt status content to
  available width.
- Provide activity, silence, and bell notifications, desktop notifications,
  and an in-application notification history for all panes.
- Include built-in equivalents of commonly used tmux plugins and conveniences,
  including sensible defaults, persistence and automatic restore, prefix and
  Git status indicators, tiling navigation, online/status widgets, file-tree
  access, file opening, pane controls, editor-aware navigation, and clipboard
  support. Users must not need a plugin manager or runtime plugin ecosystem.
- Offer reusable session presets for shells, development languages, AI-agent
  work, DevOps, monitoring, databases, builds, testing, SSH, and general
  productivity. Presets can be customized and named.

### Coding-agent workflows

- Treat Claude Code, Codex, OpenCode, Gemini, and other command-line coding
  agents as first-class pane participants alongside ordinary shells.
- Let users start and stop agents and send input to their pane.
- Show agent state such as working, waiting, blocked, done, and error when it
  can be determined from observed process and terminal activity. Agent
  detection must remain useful for unknown CLI agents.
- Let users group and coordinate multiple agents, inspect their status, and
  broadcast input to selected agent panes.
- Keep agent processes and data local to the user's machine. Do not send
  commands, terminal output, environment values, or session state to a remote
  service as part of casmux operation.

### Stored data and trust boundaries

- Store user configuration, session layouts, recovery snapshots, notification
  history, and agent metadata in per-user platform-standard locations.
- Treat user-provided configuration, process output, command lines, working
  directories, and agent-generated text as untrusted input. Display them as
  data and validate values before using them in filesystem or process actions.
- A local session service and its clients are limited to the same user's
  account. Other local users must not be able to inspect or control sessions.
- Starting, stopping, and sending input to a process can have effects in the
  user's projects. These actions are initiated by the user, and the interface
  identifies the target pane before applying them.
- casmux does not require administrator privileges for ordinary operation. The
  web client is its only network listener, reachable from the local machine only
  unless the user changes the listen address.

### Compatibility and non-goals

- Preserve familiar screen and tmux session, window, pane, and keybinding
  workflows where practical, while providing built-in equivalents of common
  plugin features.
- Preserve familiar screen and tmux workflows without importing existing
  configuration or saved state. casmux is unreleased, so no migration flow is
  part of the initial product.
- Do not require a plugin ecosystem, paid tier, account, or mandatory telemetry.
- Do not silently re-execute saved commands during recovery.
- Do not expose session control to other users, or over the network without the
  web client's login.

### Product scope & non-goals

- Build one self-contained application with GUI, TUI, CLI, and an optional
  authenticated browser client for local sessions.
- Keep sessions, coding-agent processes, and their data on the user's machine.
- Provide common screen and tmux workflows and built-in plugin equivalents
  without requiring a plugin manager.
- Existing screen, tmux, or herdr configuration and saved state do not need to
  be imported. casmux has not been released.
- Do not require an account, paid tier, administrator privileges, or mandatory
  telemetry.

### Roles & permissions

- The local user starts, attaches to, controls, and stops sessions and agents.
- Same-user local clients may use the local session service. Other operating
  system users cannot inspect or control those sessions.
- Browser clients must authenticate before they can view or control sessions.

### Data model & sensitivity

- Sessions contain named windows and panes. Panes may hold a working directory,
  command metadata, terminal output, and optional coding-agent identity/status.
- Persist session layouts, recovery snapshots, preferences, notification
  history, and agent metadata in per-user locations.
- Working directories, command lines, terminal output, and session state are
  sensitive user data. Keep them local and exclude them from ordinary logs.

### Trust boundaries & external services

- The local service trusts only same-user local clients and verifies access
  using private per-user IPC paths and peer identity where supported.
- The optional browser client is a network listener, disabled until started,
  bound to the local machine by default, and requires login. Changing its bind
  address may expose it to other machines.
- casmux has no required external service and sends no session data to one.
- User-provided configuration, process output, command lines, paths, and agent
  text are untrusted inputs.

### Threat model & abuse cases

- Protect session controls, process input, command lines, working directories,
  terminal output, configuration, and saved state.
- A different local user may try to connect to session IPC; private directory
  and socket permissions plus peer identity checks must refuse access.
- A remote user may try to reach the browser listener; local-only binding is
  the default, and authenticated access is required when the bind address is
  changed.
- Malicious process output or agent text may attempt terminal escape injection
  or misleading UI. Render it as data and validate it before filesystem or
  process actions.
- A user may send input to the wrong pane or broadcast unexpectedly. Identify
  the target panes before applying input and make synchronized input visible.

### Security decisions & exceptions

- Normal operation uses per-user storage and requires no elevated privileges.
- Session IPC is local and restricted to the same user; there is no public
  network session-control service.
- The optional browser listener is the only network listener. It is disabled
  until requested, local-only by default, and always requires login.
- Do not restart saved commands automatically during recovery; require an
  explicit user choice before re-executing them.
- The GUI embeds the unmodified font assets supplied by `epaint_default_fonts`
  0.33.3, retrieved from its crates.io package on 2026-12-24. The source is
  <https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts>.
  `Hack-Regular.ttf` and `emoji-icon-font.ttf` are distributed with their
  included MIT notices; `NotoEmoji-Regular.ttf` uses OFL-1.1 and
  `Ubuntu-Light.ttf` uses Ubuntu-font-1.0. Preserve the package's font notices
  and include their full text in `LICENSE.md` through dependency attribution.

### API routes

No project-defined routes are specified yet. The optional browser client and
its authenticated session-control routes remain to be designed before they
are implemented.
