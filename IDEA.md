## Project description

casmux is a single-binary terminal multiplexer for developers. It combines
persistent user-level socket instances, workspaces, and panes with coding-agent
orchestration and common built-in multiplexer plugin features. One socket can
hold many workspaces. A shared `{internal_name}_server.sock` registry tracks
named user-level instances across users, while each user's instance remains
owned and controlled by that user. casmux supports interactive terminal work
and administration across phones, tablets, laptops, and desktops, including
high-resolution displays, with useful defaults and no required configuration.

## Project variables

project_name: casmux
project_org: casapps
internal_name: casmux
internal_org: casapps
owner_cookie_suffix: casmuxab

## Business logic

### Product surfaces and platforms

- Provide GUI, TUI, and CLI surfaces over the same instance, workspace, pane,
  and agent capabilities. Automatically choose the best available surface and
  allow the user to explicitly select one.
- Provide the web UI required by `AI.md` for the authenticated user's
  instances, workspaces, and panes. The instance switcher lists, opens, and
  closes only that user's instances. It is usable for administration and
  terminal work on phones, tablets, laptops, and desktops, and follows the
  browser and WebSocket contract in `SPEC.md`.
- Keep GUI, TUI, and CLI clients user-level. Support a system-level global
  `{internal_name}_server.sock` registry when configured; it tracks user-owned
  named instances and does not become a system-owned multiplexer for users'
  processes.
- Support X11 and Wayland as first-class Linux and BSD GUI backends.
- Support terminal workflows on Linux, macOS, Windows, and BSD. Respect
  terminal size and remain usable from narrow phone-sized terminals through
  large desktop displays and high-resolution screens.
- Make web layouts mobile-first and responsive across phone, tablet, laptop,
  desktop, and high-resolution viewports. Keep administration and instance
  switching usable with touch, keyboard, and pointer input. Adapt layout and
  terminal controls to the available viewport and display scale.
- Work without mandatory configuration. Settings and key bindings can be
  customized by the user.

### Sockets, workspaces, and panes

- A socket is a named per-user multiplexer instance. The default socket is
  named `Default`; multiple sockets can separate projects or contexts. Each
  socket can contain many workspaces, and each workspace contains panes.
- A pane is the terminal unit that runs a shell, command, SSH connection, or
  coding agent. Use `Workspace` and `Pane` as the user-facing names for the
  workspace/project and window/pane concepts.
- Support creating, attaching to, detaching from, switching, listing, renaming,
  cloning, and closing sockets, workspaces, and panes as applicable.
- Cloning copies structure and saved locations, never live process state. A
  socket clone copies its workspaces; a workspace clone copies its panes; and
  a pane clone copies that pane. Clones preserve workspace and pane layouts,
  synchronization settings, workspace roots, and pane working directories.
  Each cloned pane starts a new login shell in its saved working directory;
  casmux does not attach to an existing process or replay a command, SSH
  connection, or coding agent. The requested destination name must be unused.
  If starting any cloned pane or saving the clone fails, stop every process
  started for that operation and remove all clone-created state; the source
  remains unchanged and no partial clone remains.
- The CLI supports `--socket`, `--workspace`, `--pane`, and `--dir` in any
  order, with an optional command. Missing `--dir` uses the caller's current
  directory; a missing command starts `$SHELL`. If a requested workspace
  and/or pane already exists, select the matching existing target and ignore
  the supplied directory and command.
- Provide a built-in CLI batch operation that takes a workspace, a parent
  directory, and a command. It enumerates the parent directory's immediate
  child directories and, for each one, creates or selects a pane named after
  that directory, sets its working directory to that child, and starts the
  command there. Ignore non-directory entries. If the matching workspace and
  pane already exist, select the pane and ignore the supplied directory and
  command, following the existing-target behavior above.
- `casmux repo` is a repository shortcut on the current socket: use the
  repository's push destination owner or organization as the workspace and the
  repository name as the pane. Resolve the push destination first and fall
  back to `origin` when needed.
- Keep a pane's working directory when creating a related pane. Allow a pane
  name without an explicit workspace to target the caller's current workspace.
- The `{internal_name}_server.sock` registry records named user-level socket
  instances and their owning users. Each user registers and deregisters their
  own records through the registry; the user's title updates are reflected in
  the record. Registry records survive server restarts and crashes. The
  registry is metadata and discovery; attach, terminal input/output, and
  instance lifecycle control use the user's `{name}.sock`, never the global
  registry channel. When the system registry is running, all users register
  through it; otherwise each user uses their own registry as defined by
  `AI.md`.
- Each named instance owns its `{name}.sock` endpoint and runs as its user.
  The global registry does not carry instance traffic or start processes.
- Recovery defaults to restoring everything: all sockets, workspaces, panes,
  and commands as they were. `ask` prompts once for an all-or-none restore;
  choosing none discards the saved workspace, pane, and command snapshot.
  Falsey recovery values disable restore, and recovery-specific aliases
  `always` and `none` are accepted. The default is `always`.
- Support common multiplexer controls: splits, pane navigation and resizing,
  pane reordering, layouts, zoom, copy mode, scrollback,
  clipboard integration, mouse interaction, and nested multiplexer use.
- Keyboard and mouse are both first-class, simultaneous input methods. Every
  workspace and pane operation has keyboard controls and mouse controls where
  the interaction fits: focus and switching, split and resize, scrolling,
  selection, and copy. When a pane application requests terminal mouse input,
  forward its events; provide an explicit modifier override for casmux
  selection and scrolling.
- Clipboard use is also available through both mouse selection and keyboard
  shortcuts, with platform clipboard integration. Copy and paste use familiar
  terminal shortcuts (Ctrl+Shift+C/V and platform equivalents); Ctrl+C remains
  the pane interrupt. casmux owns terminal text selection and extraction, so
  copied text contains only the selected pane content, without gutters,
  decorations, or padding. Soft-wrapped rows join; real line breaks remain.
- Support synchronized pane input, sending a command or input to selected or
  all panes, moving panes between workspaces, and socket and workspace
  switchers with consistent numbering within each layer.
- Provide status indicators for the active socket, workspace, pane, prefix,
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
- A workspace has a persisted filesystem root. A local workspace starts at the
  caller's current directory; a server-created workspace starts at the active
  pane's working directory or, if there is no active pane, the user's home.
  The file tree starts at that root
  and cannot navigate or open a path outside it, including through symlinks.
  Opening a file uses the first available `$VISUAL` or `$EDITOR`; if neither
  can open it, use the operating system's default file handler. Editor-aware
  navigation is enabled only while a supported editor is positively detected
  in the focused pane; otherwise casmux keeps its own pane navigation.
  Supported editors are `vi`, `vim`, `nvim`, `view`, `helix`, and `hx`, matched
  case-insensitively by the pane's launched executable basename. In those
  panes, the configured previous/next-pane bindings send the editor's
  window-navigation keys (`Ctrl+W h` and `Ctrl+W l`); other panes use casmux
  pane navigation.
- Offer reusable workspace presets for shells, development languages, AI-agent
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
  commands, terminal output, environment values, or workspace state to a remote
  service as part of casmux operation.

### Built-in fonts

- Bundle selectable Nerd Font families for app-rendered terminal content and
  native GUI text, including Source Code Pro (the patched `SauceCodePro`
  family), Space Mono, Ubuntu Mono, Noto Sans Mono, and Nerd Fonts Symbols
  Only, with room to add compatible families. Font selection and size are user
  preferences. A TUI rendered by an external terminal uses that terminal's
  configured font; casmux cannot select or bundle its font.
- Before bundling each font file, record its exact upstream source, version,
  license, retrieval date, and required notices in `LICENSE.md` and the
  attribution page, following AI.md PART 0. Keep each font's applicable license
  with the distributed binary.

### Stored data and trust boundaries

- Store user configuration, socket records and runtime state, workspace and
  pane layouts, recovery snapshots, notification history, and agent metadata
  in per-user platform-standard locations. The optional system-level
  `{internal_name}_server.sock` registry stores socket ownership and discovery
  records as defined in `AI.md`; each peer can access only its own records.
- Treat user-provided configuration, process output, command lines, working
  directories, and agent-generated text as untrusted input. Display them as
  data and validate values before using them in filesystem or process actions.
- User-level socket services and clients are limited to the same user's
  account. The global registry accepts operations only for the caller's own
  records and lists only that user's instances. Other users cannot inspect or
  control a user's workspaces, panes, or processes.
- Starting, stopping, and sending input to a process can have effects in the
  user's projects. These actions are initiated by the user, and the interface
  identifies the target pane before applying them.
- casmux does not require administrator privileges for ordinary user-level
  operation. The optional system registry may run with system scope as defined
  by `AI.md`; it does not change ownership of GUI, TUI, CLI, instances,
  workspaces, or panes.
  The optional web client is the network listener and follows `SPEC.md`.

### Compatibility and non-goals

- Preserve familiar screen and tmux socket, workspace, pane, and keybinding
  workflows where practical, while providing built-in equivalents of common
  plugin features.
- Preserve familiar screen and tmux workflows without importing existing
  configuration or saved state. casmux is unreleased, so no migration flow is
  part of the initial product.
- Do not require a plugin ecosystem, paid tier, account, or mandatory telemetry.
- Do not expose a user's workspace or pane control to another user. Browser
  control requires the authentication defined in `SPEC.md`.

### Product scope & non-goals

- Build one self-contained application with user-level GUI, TUI, CLI, and the
  authenticated browser UI served by the same binary.
- Keep user instances, workspaces, panes, coding-agent processes, and their
  data under the owning user's control. Permit the global
  `{internal_name}_server.sock` registry to have system scope as specified by
  `AI.md`.
- Provide common screen and tmux workflows and built-in plugin equivalents
  without requiring a plugin manager.
- Existing screen, tmux, or herdr configuration and saved state do not need to
  be imported. casmux has not been released.
- Do not require an account, paid tier, administrator privileges, or mandatory
  telemetry.

### Roles & permissions

- Each operating-system user starts, attaches to, controls, and stops their own
  named instances, workspaces, panes, and agents.
- A user-level client can access only that user's socket instances. Through
  `{internal_name}_server.sock`, a user can register and deregister only their
  own records; instance title changes update their records. The registry may
  be system-level and lists only the authenticated user's instances; it does
  not grant cross-user process or terminal access.
- Browser clients authenticate as a user and can view or control only that
  user's instances, as constrained by `SPEC.md`.

### Data model & sensitivity

- A named user instance contains workspaces; each workspace contains panes. A
  pane may hold a working directory, command metadata, terminal output, and
  optional coding-agent identity/status.
- The global `{internal_name}_server.sock` registry holds instance discovery
  and ownership metadata. Each user's `{name}.sock` holds that user's
  workspace, pane, process, and terminal state.
- Persist user socket state, workspace and pane layouts, recovery snapshots,
  preferences, notification history, and agent metadata in per-user locations.
- Working directories, command lines, terminal output, process state, and
  workspace/pane state are sensitive user data. Keep them local and exclude
  them from ordinary logs.

### Trust boundaries & external services

- A user-level socket trusts only same-user local clients and verifies access
  using private per-user IPC paths and peer identity where supported.
- When configured at system scope, `{internal_name}_server.sock` is a trusted IPC service for
  socket registration, heartbeat/title updates, deregistration, and discovery.
  It verifies the caller and restricts operations to records owned by that
  operating-system user; it carries no terminal input/output or pane-control
  stream.
- The browser client follows the listener, authentication, and
  WebSocket rules in `SPEC.md`.
- casmux has no required external service and sends no multiplexer state to
  one.
- Contact forms use the built-in simple challenge by default. An operator may
  opt into Google reCAPTCHA v2 or hCaptcha. The browser then contacts the
  selected provider, which receives the visitor's IP and challenge interaction
  data under its [Google privacy policy](https://policies.google.com/privacy)
  or [hCaptcha privacy policy](https://www.hcaptcha.com/privacy). The server
  verifies the returned proof: reCAPTCHA verification sends its configured
  secret and proof, plus the visitor IP when available, to Google's siteverify
  endpoint; hCaptcha verification sends its secret and proof to hCaptcha's
  siteverify endpoint. Provider failure rejects the submission and the
  built-in simple challenge remains available as the no-JavaScript fallback.
  Provider secrets stay server-side in `secrets.yml`.
- User-provided configuration, process output, command lines, paths, and agent
  text are untrusted inputs.

### Threat model & abuse cases

- Protect registry records, user socket controls, process input, command lines,
  working directories, terminal output, configuration, and saved state.
- A different local user may try to register, alter, remove, discover, or
  attach to another user's instance. Peer identity and ownership checks must
  refuse unauthorized registry mutations and user-socket access.
- A remote user may try to reach the browser listener; apply the authentication
  and origin protections defined in `SPEC.md`.
- Malicious process output or agent text may attempt terminal escape injection
  or misleading UI. Render it as data and validate it before filesystem or
  process actions.
- A user may send input to the wrong pane or broadcast unexpectedly. Identify
  the target panes before applying input and make synchronized input visible.

### Security decisions & exceptions

- Normal operation uses per-user storage and requires no elevated privileges.
- Instance IPC is local and restricted to the same user; there is no public
  network instance-control service.
- The browser listener follows the address, login, and Origin rules in
  `SPEC.md`.
- External CAPTCHA providers are opt-in only. The built-in challenge is the
  default; selecting a provider intentionally sends challenge data, including
  the visitor IP as specified above, to that provider. Verification fails
  closed when the provider cannot be reached.
- Recovery restores saved commands by default, with the all-or-none `always`,
  `ask`, and falsey/`none` behavior defined above. The saved command snapshot
  and registry records have distinct lifecycles: discarding a recovery
  snapshot does not silently deregister an instance from
  `{internal_name}_server.sock`.
- The GUI embeds the unmodified font assets supplied by `epaint_default_fonts`
  0.33.3, retrieved from its crates.io package on 2026-12-24. The source is
  <https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts>.
  `Hack-Regular.ttf` and `emoji-icon-font.ttf` are distributed with their
  included MIT notices; `NotoEmoji-Regular.ttf` uses OFL-1.1 and
  `Ubuntu-Light.ttf` uses Ubuntu-font-1.0. Preserve the package's font notices
  and include their full text in `LICENSE.md` through dependency attribution.
- `webpki-roots` supplies embedded root-certificate data under
  `CDLA-Permissive-2.0`. Keep the crate-scoped license-tool exceptions and
  include the agreement text in `LICENSE.md` through dependency attribution.

### API routes

| Method | Path | Auth | Purpose | Request / response |
|---|---|---|---|---|
| GET | `/ws` | Authenticated browser session; Origin checked per `SPEC.md` | Attach the browser terminal to the authenticated user's selected instance | WebSocket terminal I/O and the text control messages defined in `SPEC.md`; attaching does not create, restart, or end an instance |

### Page routes

| Method | Path | Page or action | Auth | Purpose |
|---|---|---|---|---|
| GET | `/` | Instance switcher and browser terminal | Authenticated browser session | List, create, close, and switch among the authenticated user's instances, then attach to the selected instance |
| POST | `/` | Instance, workspace, and pane action | Authenticated browser session | Submit the same resource controls as `/ws` when JavaScript is unavailable; fields are `csrf_token`, `action`, `name`, and only the selected action's `workspace`, `pane`, or `new_name` parameters |

### Homepage

- `title`: Terminal workspaces
- `description`: Attach to and manage your casmux workspaces and panes.
- `sections`:
  - `id`: terminal
  - `component`: Browser terminal

### UI components

| Name | Block and elements | Variants and states |
|---|---|---|
| Browser terminal | Terminal grid rendered by vendored `@xterm/xterm` 6.0.0 with screen-reader mode, fitted/resized by `@xterm/addon-fit` 0.11.0, terminal input and output, instance/workspace/pane controls, connection state (`static/js/components/browser-terminal.js`) | Connected, reconnecting, disconnected, attached |

The browser terminal supports the ANSI/VT sequences emitted by the attached
PTY and adds no project-specific escape-sequence extensions. Vendor provenance
and MIT license files are recorded in
`src/server/static/vendor/terminal/VENDOR.md`.

### JavaScript features

| File | Page or component | User action | Why HTML and CSS cannot do it |
|---|---|---|---|
| `static/js/components/browser-terminal.js` | Browser terminal | Render terminal output, send terminal input, resize, and operate instance/workspace/pane controls | Interactive terminal I/O requires keyboard handling; resource controls require authenticated JSON-RPC requests |
| `static/js/pages/home.js` | Homepage | Connect to `/ws`, exchange JSON-RPC messages, and reconnect when the connection closes | HTML and CSS cannot maintain a WebSocket session or process server-pushed terminal bytes |
| `static/js/pages/health.js` | Health page | Receive health update events, reload on a server-pushed change, and pause or resume the live refresh countdown | HTML and CSS cannot consume an EventSource stream or react to its server-pushed events |
| `static/js/docs-swagger.js` | Swagger UI page | Mount the interactive Swagger UI from the local OpenAPI document | HTML and CSS cannot render and operate an interactive OpenAPI explorer |
| `static/js/docs-graphql.js` | GraphiQL page | Mount the interactive GraphiQL editor and send queries to the versioned GraphQL endpoint | HTML and CSS cannot render and operate an interactive GraphQL editor |

### Terminology

| Term | Meaning | Not |
|---|---|---|
| Socket | The named `{name}.sock` endpoint of one user-owned instance; its instance is registered for discovery through `{internal_name}_server.sock`. | Multiplexer session, server registry |
| Workspace | A named collection within one socket that contains panes; it is also the user-facing project grouping. | Multiplexer session, window |
| Pane | A terminal area within a workspace that runs one shell, command, connection, or agent. | Window |
| Registry | The `{internal_name}_server.sock` service that records and discovers instances while exposing only the peer user's records. | Socket, terminal-control channel |
