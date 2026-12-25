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
- Treat imported configuration, process output, command lines, working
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
- Preserve familiar screen and tmux workflows without requiring import of
  existing configuration or saved state.
- Do not require a plugin ecosystem, paid tier, account, or mandatory telemetry.
- Do not silently re-execute saved commands during recovery.
- Do not expose session control to other users, or over the network without the
  web client's login.
