# casmux Project-Specific Rule Overrides (SPEC.md)

This file contains implementation rules that OVERRIDE the template (AI.md) or global conventions. SPEC.md > AI.md > global CLAUDE.md.

---

## Web Client

`server.address` defaults to `127.0.0.1` outside a container (overrides AI.md's `[::]`). The user may change it.

Login is AI.md's per-system-user `sys_` token; there is no option to turn it off. The WebSocket upgrade is authenticated by the login session cookie and checks `Origin`. A token is never accepted in a URL.

### Terminal connection

- Endpoint: `/ws`, one connection per attached browser
- Binary frames carry terminal input and output as raw bytes
- Text frames carry JSON control messages (`resize`, `ping`, `focus`)
- The relay decodes each local `instance.output` notification's base64 `data`, verifies its stream sequence, and sends the terminal bytes as a WebSocket binary frame. The browser sends binary frames as terminal input to the attached local stream; local JSON notifications are never forwarded to the browser.
- Ping/pong every 30s; reconnect with exponential backoff and jitter, 1s up to 30s
- Attaching in the browser never creates, restarts or ends a session
- Browser shortcuts stay with the browser; the casmux prefix key is captured only inside the terminal view

### Browser control protocol

Text frames for instance, workspace, and pane actions are JSON-RPC 2.0
requests. Each request has a non-empty string `id` (at most 64 bytes), a
listed `method`, and an object `params`; a control frame is at most 4 KiB.
Responses use the AI.md JSON-RPC success or error envelope. The WebSocket
session is the authority for the system user; the browser never supplies a
user identity, command, executable path, working directory, environment, or
socket path. The server validates every request and performs instance work
through that user's relay and instance socket.

| Method | Parameters | Result and behavior |
|---|---|---|
| `instance.list` | `{}` | Returns `{ "instances": [...] }` with the per-user socket record shape from AI.md PART 4. |
| `instance.create` | `{ "name": string }` | The user's relay starts a named instance with the user's login shell in the user's home directory. The new instance starts in workspace `main` and pane `main`; returns `{ "name": string }`. |
| `instance.clone` | `{ "name": string, "new_name": string }` | Clones the source instance into a new user-owned instance. It copies workspace/pane structure, workspace roots, layouts, synchronization settings, and saved pane working directories. Each destination pane starts a fresh login shell; running commands, SSH sessions, coding agents, process state, and terminal output are never copied or replayed. The new name is validated and unique case-insensitively. Any process-start or persistence failure stops all newly started panes and removes the destination instance; the source is unchanged. |
| `instance.select` | `{ "name": string }` | Selects and attaches to a live instance owned by the authenticated user. The server detaches the prior stream before attaching the new one and returns `{ "name": string }`. |
| `casmux.instance.rename` | `{ "name": string, "new_name": string }` | Renames a live instance owned by the authenticated user. `new_name` must match `[A-Za-z0-9._-]{1,64}` and be unique case-insensitively for that user. Exact no-op renames succeed. Success returns `{ "name": string }`; unknown or cross-user instances return `-32001`, invalid params return `-32602`, a name collision returns `-32003`, and an I/O or registry failure returns `-32004` while leaving the old name usable. The request never accepts a path, command, environment, or user identity. |
| `instance.close` | `{ "name": string }` | Closes the named instance through its `{name}.sock`, detaches the browser stream, and returns `{ "closed": true }`. |
| `workspace.list` | `{ "name": string }` | Uses the local `workspace.list` result schema. |
| `workspace.create` | `{ "name": string, "workspace": string }` | Uses the local `workspace.create` behavior and result. |
| `workspace.clone` | `{ "name": string, "workspace": string, "new_name": string }` | Clones the named workspace in the same instance, including its root, pane names and working directories, layout, and synchronized-input setting. It starts a fresh login shell for every cloned pane, never replays source commands or attaches to source processes, and rolls back all new processes and state on failure. `new_name` must be unused case-insensitively. |
| `workspace.select` | `{ "name": string, "workspace": string }` | Selects the workspace, detaches the current stream, and attaches to its active pane when one exists. |
| `workspace.rename` | `{ "name": string, "workspace": string, "new_name": string }` | Uses the local `workspace.rename` behavior and result. |
| `workspace.close` | `{ "name": string, "workspace": string }` | Uses the local `workspace.close` behavior and result; if it closes the attached workspace, the server attaches to the newly active pane when one exists. |
| `workspace.layout.get` | `{ "name": string, "workspace": string }` | Returns `{ "layout": LayoutNode|null }` for the workspace. |
| `workspace.layout.set` | `{ "name": string, "workspace": string, "layout": LayoutNode|null }` | Validates that the layout references every pane exactly once, then persists it. Invalid or stale layouts return `-32602` without changing state. |
| `workspace.synchronized_input` | `{ "name": string, "workspace": string, "enabled": boolean }` | Persists the synchronized-input preference and returns `{ "enabled": boolean }`. |
| `pane.list` | `{ "name": string, "workspace": string }` | Returns each pane's name, cwd, command, active flag, `{pid,alive,exit_code}` process facts, `{last_output_ms,bell_count}` activity facts, nullable `{branch,dirty}` local Git facts, and `{identity,state}` agent facts. `state` is nullable and is inferred only for a configured agent from observed process/output: `working`, `waiting`, `blocked`, `done`, or `error`. `blocked` requires a recent output chunk containing an explicit approval, permission, authentication, rate-limit, or `blocked by` signal. Git inspection is read-only and bounded; unavailable repositories return `null`. |
| `pane.create` | `{ "name": string, "workspace": string, "pane": string }` | Starts the user's login shell in a new pane. The working directory is the active pane's working directory, or the user's home directory when the workspace has no active pane. The browser cannot choose the command, path, or environment. |
| `pane.clone` | `{ "name": string, "workspace": string, "pane": string, "new_name": string }` | Adds a pane with `new_name` to the same workspace, preserving the source pane's saved working directory and workspace layout position by inserting the new pane adjacent to the source. The new pane starts the user's login shell; it never copies or replays the source command or process. A name collision or startup/persistence failure leaves the workspace unchanged and stops any new process. |
| `pane.split` | `{ "name": string, "workspace": string, "pane": string, "axis": "horizontal"|"vertical", "ratio_millis"?: integer }` | Atomically creates a pane running the user's login shell in the active pane's working directory and replaces the active pane's layout leaf with a split. The default ratio is 500; accepted values are 100 through 900. Invalid input or a missing workspace/active pane returns `-32602`; process start or persistence failure returns `-32603`. Failure stops the new process and leaves no pane process or state entry. |
| `pane.select` | `{ "name": string, "workspace": string, "pane": string }` | Selects the pane, detaches the current stream, and attaches to the selected pane. |
| `pane.rename` | `{ "name": string, "workspace": string, "pane": string, "new_name": string }` | Uses the local `pane.rename` behavior and result. |
| `pane.close` | `{ "name": string, "workspace": string, "pane": string }` | Uses the local `pane.close` behavior and result; if it closes the attached pane, the server attaches to the newly active pane when one exists. |
| `pane.reorder` | `{ "name": string, "workspace": string, "pane": string, "index": integer }` | Moves the pane to the zero-based index in the same workspace. The index must be less than the pane count. |
| `pane.move` | `{ "name": string, "from_workspace": string, "to_workspace": string, "pane": string, "index": integer }` | Moves a pane and its running process to the target workspace at the zero-based index. Both workspaces and the pane must exist; a case-insensitive pane-name collision or out-of-range index returns an error without moving it. Cross-workspace moves clear both stored layouts so no stale pane references remain. |

### Server-rendered control fallback

`POST /` provides the no-JavaScript form path required by AI.md PART 15. Its
`application/x-www-form-urlencoded` body contains `csrf_token`, `action`, and
`name`, plus only the parameters listed for that method in the browser
control-protocol table above. `action` is limited to `instance.create`,
`instance.select`, `instance.clone`, `casmux.instance.rename`, `instance.close`,
`workspace.create`, `workspace.clone`, `workspace.select`, `workspace.rename`, `workspace.close`,
`pane.create`, `pane.clone`, `pane.select`, `pane.rename`, or `pane.close`. Clone and rename actions
include only `new_name` in addition to the common fields. The server applies
the same authenticated
session, ownership, validation, and operation behavior as the matching `/ws`
method; it never accepts a command, executable, environment, working
directory, or socket path from the form. Success redirects to `/` with
`303 See Other`. A validation error re-renders the page with an accessible,
localized field error and status `422 Unprocessable Content`. JavaScript may
enhance these forms by sending the same action over `/ws`.

The `name` parameter is always a user-owned instance name. A missing or
unavailable target returns a stable JSON-RPC error; the server never reveals
another system user's instance or whether a cross-user name exists. Browser
selection changes only the attached browser stream and active target; they do
not restart a process. With no active pane, the browser shows an empty state
and sends no terminal input until the user creates or selects a pane.

### Local workspace and pane IPC

The project-specific JSON-RPC methods use the version 1 user socket from AI.md
PART 4. Every request includes `name`, the case-insensitive instance name. The
socket owner check and closed-parameter validation apply to every method.

| Method | Parameters | Result and behavior |
|---|---|---|
| `workspace.list` | `{ "name": string }` | `{ "active": string|null, "workspaces": [{"name": string, "root": string, "active": boolean, "synchronized_input": boolean}] }`. `root` is the canonical workspace-root path. |
| `workspace.create` | `{ "name": string, "workspace": string }` | Creates an empty workspace, makes it active, and returns its name. Names are non-empty, contain no control characters, and are unique case-insensitively. Its root is the active pane's working directory, or the user's home directory when no active pane exists. |
| `casmux.workspace.create_at` | `{ "name": string, "workspace": string, "root": string }` | Local-client-only method used by CLI workspace creation. It requires an existing directory, stores its canonical path as the new workspace root, and is never exposed through browser control. |
| `casmux.workspace.root.set` | `{ "name": string, "workspace": string, "root": string }` | Local-client-only internal method used while constructing a full instance clone. It requires an existing directory and stores its canonical path. It is never exposed through browser control. |
| `workspace.select` | `{ "name": string, "workspace": string }` | Selects an existing workspace and returns its name. |
| `workspace.rename` | `{ "name": string, "workspace": string, "new_name": string }` | Renames an existing workspace and updates the active name and stored layout references. |
| `workspace.close` | `{ "name": string, "workspace": string }` | Stops its pane processes and removes it. The last workspace cannot be closed. Closing the active workspace selects the workspace at the removed index, or the final workspace if the removed one was last. |
| `workspace.layout.get` | `{ "name": string, "workspace": string }` | Returns the workspace's validated `LayoutNode` or `null`. |
| `workspace.layout.set` | `{ "name": string, "workspace": string, "layout": LayoutNode|null }` | Persists a layout that references every pane exactly once. Invalid layouts are rejected without changing state. |
| `workspace.synchronized_input` | `{ "name": string, "workspace": string, "enabled": boolean }` | Persists whether input is synchronized across the workspace's panes. |
| `pane.list` | `{ "name": string, "workspace": string }` | `{ "active": string|null, "panes": [{"name": string, "cwd": string, "command": [string], "active": boolean, "process": {"pid": integer|null, "alive": boolean, "exit_code": integer|null}, "activity": {"last_output_ms": integer, "bell_count": integer}, "git": {"branch": string, "dirty": boolean}|null, "agent": {"identity": string|null, "state": "working"|"waiting"|"blocked"|"done"|"error"|null}}] }`. `last_output_ms` is Unix epoch milliseconds, or `0` before output. Git inspection is read-only, limited to 500 ms and 16 KiB of captured status, and returns `null` when unavailable or over budget. Agent state is reported only when a configured agent can be classified from process exit or observed output recency; `blocked` requires a recent output chunk within 120 seconds containing explicit approval, permission, authentication, rate-limit, or `blocked by` wording. Otherwise state is `null`. |
| `pane.create` | `{ "name": string, "workspace": string, "pane": string, "cwd": string, "command": [string] }` | Starts `command` in a new pane PTY with `cwd` as its working directory, adds it to the workspace, makes it active, and returns its name. `cwd` must be an existing directory and `command` must be non-empty. |
| `pane.split` | `{ "name": string, "workspace": string, "pane": string, "axis": "horizontal"|"vertical", "ratio_millis"?: integer }` | Atomically starts a pane with the user's login shell in the active pane's working directory and splits the active pane's layout leaf. Ratio defaults to 500 and must be 100 through 900. Invalid input/missing workspace or active pane returns `-32602`; process start or persistence failure returns `-32603`. On failure, the new process is stopped and saved state remains unchanged. |
| `pane.select` | `{ "name": string, "workspace": string, "pane": string }` | Selects an existing pane and returns its name. |
| `casmux.pane.attach` | `{ "name": string, "workspace": string, "pane": string, "rows": integer, "cols": integer }` | Project-specific explicit-pane attachment. Returns `{ "stream_id": string, "rows": integer, "cols": integer }` like `instance.attach`, without changing the active workspace or pane. Dimensions are each 1 through 1000. Invalid fields or dimensions return `-32602`; a missing instance, workspace, or pane returns the generic unknown-target error `-32001`. Each attachment stays pinned to the requested pane until detached or that pane closes. |
| `pane.rename` | `{ "name": string, "workspace": string, "pane": string, "new_name": string }` | Renames an existing pane and updates its stored layout references. |
| `pane.close` | `{ "name": string, "workspace": string, "pane": string }` | Stops the pane process and removes it. Closing the active pane selects the pane at the removed index, or the final pane if the removed one was last. A workspace may have no panes. |
| `pane.reorder` | `{ "name": string, "workspace": string, "pane": string, "index": integer }` | Moves the pane to a zero-based index in the same workspace; index must be less than pane count. |
| `pane.move` | `{ "name": string, "from_workspace": string, "to_workspace": string, "pane": string, "index": integer }` | Moves the pane process and state to the target workspace at a zero-based index. Name collisions and invalid indexes fail without changing state. Cross-workspace moves clear both layouts to avoid stale references. |

Workspace and pane names are compared case-insensitively for uniqueness. The
instance name in each request is resolved case-insensitively. Errors use the
AI.md JSON-RPC error envelope. These methods change only resources owned by the
connected user's instance socket; the global registry is never used for
workspace, pane, process, or terminal traffic.

Every new instance starts with workspace `main` and pane `main`; the command
used to start the instance runs in that pane. `instance.attach` binds its
stream to the instance's active workspace and pane at attach time. The stream
remains bound to that pane until detach or pane close. `instance.input` writes
to that stream's pane, `instance.resize` resizes that pane, and
`instance.output` carries its bytes. Selecting a different workspace or pane
changes the active target for future attachments and does not retarget existing
streams. Closing a pane ends its process and attachments; clients must attach
again to another selected pane to resume terminal work.

`casmux.pane.attach` binds an independent stream directly to its named pane
without changing which workspace or pane is active. It uses the same output
notification and input, resize, detach lifecycle as `instance.attach`.

When the instance switcher has keyboard focus, `Alt+Shift+ArrowLeft` selects
the previous instance and `Alt+Shift+ArrowRight` selects the next instance,
wrapping at either end. The shortcuts do not fire while focus is in an editable
field or the terminal, leaving browser navigation and terminal application
shortcuts intact.

## Rule Overrides

### Client-side JavaScript

This permits the browser-side JavaScript that AI.md PART 15 requires or allows. These assets are embedded as data in the Rust binary and follow every file, size, security, accessibility, and progressive-enhancement limit in PART 15. It also overrides PART 15's closed JavaScript list and works-without-JavaScript rule only for the terminal view:

- Terminal grid rendering
- Keyboard event capture and forwarding
- WebSocket message handling

All other browser JavaScript follows PART 15, including its shared `app.js`, PWA service worker, interactive API documentation, and declared scoped files. Validation, authentication, session management, and other security decisions stay server-side.
