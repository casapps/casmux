# Configuration

Client configuration controls interface selection, TUI behavior, GUI font
preferences, output, session recovery, key bindings, and language. Server
configuration is separate and never shares the client's files or data paths.

## Client files

The user file is `cli.yml` under the platform's per-user configuration path.
The app creates it with embedded defaults when it does not exist. The optional
global file is read-only; casmux never creates or writes it.

| Platform | User configuration directory |
|---|---|
| Linux and other Unix-like systems | `$HOME/.config/casapps/casmux/` |
| macOS | `$HOME/Library/Application Support/casapps/casmux/` |
| Windows | `%APPDATA%\casapps\casmux\` |

The optional read-only system file is `/etc/casapps/cli/casmux.yml` on Linux,
`/usr/local/etc/casapps/cli/casmux.yml` on FreeBSD, NetBSD and OpenBSD,
`/Library/Application Support/casapps/cli/casmux.yml` on macOS, and
`%ProgramData%\casapps\cli\casmux.yml` on Windows.

Named instance discovery records are stored in the per-user socket directory
as `registry.json`. The registry stores ownership and liveness metadata; each
instance's local socket carries terminal traffic. The separate runtime and
recovery state stays under the same per-user data root.

| Platform | Data directory |
|---|---|
| Linux and other Unix-like systems | `$HOME/.local/share/casapps/casmux/` |
| macOS | `$HOME/Library/Application Support/casapps/casmux/` |
| Windows | `%LOCALAPPDATA%\casapps\casmux\` |

The socket directory is `sockets/` below the Linux and Windows data paths and
the application support directory on macOS. The registry file is
`{socket_directory}/registry.json`.

Client settings use this order, lowest to highest: compiled defaults, the
optional global file, the user's `cli.yml`, an environment override, and a
command-line flag. For example, `output.format` defaults to `table`; the user
file can set `json`, `{PROJECT_NAME}_OUTPUT_FORMAT=plain` overrides that, and
`--format table` wins over the environment. Invalid or missing values use the
next lower usable value. The global file is never created or changed by the
client.
## Client settings

| Key | Type | Default | Current effect |
|---|---|---|---|
| `display.mode` | string | `auto` | Selects automatic, GUI or TUI mode. Accepted values are `auto`, `gui` and `tui`. |
| `tui.enabled` | boolean | `true` | Allows TUI mode. |
| `tui.mouse` | boolean | `true` | Enables TUI mouse input. |
| `tui.unicode` | boolean | `true` | Uses Unicode box-drawing and symbols; `false` selects ASCII. |
| `tui.theme` | string | `dark` | Selects `dark`, `light` or `system` TUI colors. |
| `gui.font_family` | string | `sauce_code_pro` | Selects `sauce_code_pro`, `space_mono`, `ubuntu_mono`, `noto_sans_mono` or `symbols_only` for GUI text and app-rendered terminal content. |
| `gui.font_size` | integer | `14` | GUI font size in points, from 8 through 32. The TUI uses the external terminal's font. |
| `output.format` | string | `table` | Selects `table` (`NAME`, `STATUS`, `TITLE` columns), `plain` or `json` output for `casmux list`; `--format` and `CASMUX_OUTPUT_FORMAT` override the file. |
| `output.color` | string or boolean | `auto` | Controls ANSI output on a TTY. `--color`, `CASMUX_OUTPUT_COLOR`, `NO_COLOR` and `TERM=dumb` follow the documented output precedence. |
| `output.emoji` | boolean | unset (automatic) | Controls supported CLI success icons on a TTY; `CASMUX_OUTPUT_EMOJI` overrides the file, while non-empty `NO_COLOR` disables icons. |
| `output.pager` | string | `auto` | Accepts `auto`, `always` or `never`. Automatic paging is limited to long non-JSON output on a suitable terminal. |
| `output.quiet` | boolean | `false` | Suppresses non-essential success messages; data output such as `list` remains visible. |
| `output.verbose` | boolean | `false` | Adds detail lines with the resolved server, JSON-RPC request ID and elapsed time to non-JSON `list` output; configured by file/environment only, with no `--verbose` flag. |
| `multiplexer.restore_sessions` | string or boolean | `always` | `always` restores saved state, `ask` prompts before restore, and `none` or a falsey value starts fresh. |
| `multiplexer.prefix` | string | `Ctrl+B` | Prefix used for one-shot manager actions while attached to a terminal. |
| `multiplexer.bindings` | mapping | See defaults below | Maps action IDs to final keys after the prefix; manager-list actions remain direct. |
| `log.level` | string | `warn` | Minimum client log level: `debug`, `info`, `warn` or `error`. |
| `log.file` | string | `""` | Log file path; empty uses `{cli_log_dir}/cli.log`. |
| `log.rotate` | string | `weekly,50MB` | Client log rotation policy. |
| `log.keep` | string | `none` | Number or duration of rotated files to keep; `none` removes each file after rotation. |
| `log.compress` | boolean | `false` | Compress rotated logs when `log.keep` retains them. |
| `debug` | boolean | `false` | Enables debug output; `--debug` and `{PROJECT_NAME}_DEBUG` override the file. |
| `defaults.lang` | string | `auto` | Selects CLI, TUI and GUI language. `auto` uses `LC_ALL`, then `LANG`, then English; `--lang` overrides this value. Supported locales are English, Spanish, French, German, Italian and Arabic. |

Default bindings are `help.toggle=?`, `app.quit=q`, `socket.filter=/`,
`socket.attach=Enter`, `socket.create=n`, `socket.close=d`, `socket.clone=c`,
`workspace.previous=[`, `workspace.next=]`, `workspace.create=w`,
`workspace.rename=r`, `workspace.close=X`, `workspace.clone=C`,
`pane.previous=,`, `pane.next=.`,
`pane.create=p`, `pane.rename=R`, `pane.split_horizontal=s`,
`pane.split_vertical=S`, `pane.reorder_up=<`, `pane.reorder_down=>`,
`pane.move=m`, `workspace.layout_reset=L`, `workspace.sync_toggle=y`,
`pane.close=x`, `pane.clone=v`, `list.up=k`, `list.down=j`, `list.first=g`, `list.last=G`,
`preset.manager=P`, `terminal.detach=Ctrl+]`,
`terminal.pane_previous=Ctrl+Left`, `terminal.pane_next=Ctrl+Right`,
`terminal.resize_left=Ctrl+Alt+Left`, `terminal.resize_right=Ctrl+Alt+Right`,
`terminal.resize_up=Ctrl+Alt+Up`, `terminal.resize_down=Ctrl+Alt+Down`,
`notification.history=F2`, `terminal.zoom=F3`, `terminal.file_tree=F4`,
`clipboard.copy=Ctrl+Shift+C`, and `clipboard.paste=Ctrl+Shift+V`.

An invalid setting in the user file falls through to its global-file value,
then to the built-in default, with one warning naming the key and file. Empty
or invalid prefix values therefore use `Ctrl+B` only when no lower layer has
a usable value; malformed binding entries are discarded individually.
`casmux default-config` prints the exact embedded template.
## Client environment variables

`CASMUX_OUTPUT_FORMAT`, `CASMUX_OUTPUT_COLOR`, `CASMUX_OUTPUT_EMOJI` and
`CASMUX_DEBUG` override the matching settings in `cli.yml`; the corresponding
flags take precedence. `LC_ALL` and `LANG` select the language when
`defaults.lang` is `auto`; `--lang` has the highest priority. A
non-empty `NO_COLOR` disables color and emoji output. `PAGER` selects the pager command; it is split on
spaces and launched without a shell. The selected shell for completion
generation is inferred from `$SHELL` when `--shell` omits an explicit shell
name.
## Files

The client and server use separate files, directories and settings. The
operator configuration directory is selected by `--config`, then `CONFIG_DIR`,
then the platform path. User mode uses the user's directory; system mode and
containers use the system paths.

| Scope and platform | Server configuration directory |
|---|---|
| User, Linux and BSD | `~/.config/{internal_org}/{internal_name}/server/` |
| User, macOS | `~/Library/Application Support/{internal_org}/{internal_name}/server/` |
| User, Windows | `%APPDATA%\{internal_org}\{internal_name}\server\` |
| System, Linux | `/etc/{internal_org}/{internal_name}/` |
| System, macOS | `/Library/Application Support/{internal_org}/{internal_name}/` |
| System, BSD | `/usr/local/etc/{internal_org}/{internal_name}/` |
| System, Windows | `%ProgramData%\{internal_org}\{internal_name}\` |
| Container | `/config/{project_name}/` |

That directory contains `server.yml`, optional `server.d/` drop-ins, and
`secrets.yml`. The first run creates `server.yml` and `secrets.yml`; it never
creates drop-ins. Drop-in files may be named freely but only non-hidden
`*.yml` and `*.yaml` regular files directly inside `server.d/` are loaded,
sorted by byte-wise filename order. Hidden files, backups (`*.bak`, `*~`,
`*.orig`), other extensions and subdirectories are ignored. A symlinked
drop-in is read through its link, read-only; `server.d/` itself may also be a
symlink.
## Precedence

For each key, the order from lowest to highest is built-in defaults,
`server.yml`, drop-ins in filename order, `secrets.yml`, every-start
environment variables, then command-line flags. Maps merge recursively;
lists and scalar values replace the lower value. `secrets.yml` is for
credentials and overrides the other files.

For example, with `server.port: 8080` in `server.yml`, `server.port: 8443` in
`server.d/20-listener.yml`, and `PORT=9443`, the effective port is 9443. A
`--port 10443` flag takes precedence over all three.
## Missing, empty and invalid values

Missing, `null` and empty values fall through to the next lower layer unless
the setting's reference below explicitly gives empty a meaning. A wrong type,
out-of-range value, invalid value or duplicate scalar
key is ignored with one warning naming the file, line and key, then the next
lower value applies. A malformed file is skipped at startup; while running,
its last good configuration remains active. A shadowed file value is not
validated until its environment variable or flag is removed.

### Empty-value exceptions

The following keys define an explicit empty-value meaning:

| Key | Meaning |
|---|---|
| `db.url` | Full connection URL; empty uses SQLite at `{db_dir}/server.db`; when set it wins over host, port, name, username and password; `${DATABASE_URL}` ties it to the environment |
| `log.level` | `debug`, `info`, `warn` or `error`; empty follows the mode |
| `log.custom` | Format string of the ACCESS log when `log.access.type` is `custom` (`custom` is accepted for the access log only; every other kind keeps the formats of its own row in "Log Files", and a `type: custom` set on another kind is invalid and ignored with one warning, the kind keeping its default). `log.access.custom` wins over this key. When the type is `custom` and both are empty, the access log uses its default layout, `apache`, with ONE warning; a configuration is never rejected for it ("Startup Never Fails") |
| `log.access.custom` | The access log's own format string, used when `log.access.type` is `custom`; it wins over `log.custom`; an empty value falls back to `log.custom`, and when both are empty the access log uses `apache` with ONE warning |
| `log.audit.compress` | `true` or `false` for the audit log; empty follows `log.compress` (only useful when `log.audit.keep` is not `none`) |
| `log.syslog.address` | Syslog target: `host`, `host:port` (an IPv6 literal in brackets, `[::1]:514`) or an absolute Unix socket path; a missing port takes the default of `log.syslog.transport` (UDP and TCP 514, TLS 6514); empty = no syslog |
| `log.audit.group` | System mode: an existing group that may read the audit log; empty = none |
| `metrics.loki.url` | Full Loki push URL, which MUST end in `/loki/api/v1/push` ("Loki sink"); empty = no Loki forwarding |
| `ssl.key` | Manual private-key path (PEM); empty means the key is in the `ssl.cert` file; a key without `ssl.cert` is ignored with ONE warning; a pair that cannot be loaded is ONE warning and auto-detection applies ("Startup Never Fails") |
| `ssl.letsencrypt.email` | ACME account e-mail; empty uses `contact.admin.email` |
| `web.ui.accent` | Brand color `#RRGGBB`; empty = built-in |
| `web.security.policy` | Disclosure policy page body (Markdown); empty uses the built-in safe-harbor text |
| `security.encryption_key` | Base64 key (32 bytes) for data at rest; empty = generated at first run (secret) |
| `security.blocklists.reject_message` | Custom 403 text; empty uses the translated `errors.forbidden` |
| `notify.email.smtp_host` | SMTP host; empty autodetects a local server |
| `notify.email.from_name` | Sender name; empty = the application title |
| `notify.email.from_email` | Sender address; empty = `no-reply@{fqdn}` |
| `notify.email.reply_to` | Reply-To address of outgoing e-mail; empty = none |
| `contact.general.email` | General contact e-mail; empty means there is no PUBLIC general address (`{api_contact}` is omitted and the privacy page's DPO fallback shows no address) while delivery to the `general` recipient still goes to `contact.admin.email` ("Resolution Order Per Role") |
| `branding.content.{name}.body` | One string for every language, or a map from language code to string with an optional `default` key (`{ default: ..., fr: ... }`); empty or absent means no entry: the built-in content alone |

All config files and drop-ins must be mode `0600`; `server.d/` must be `0700`.
The server fixes modes at startup when it can. An already-private read-only
file is accepted with one warning. A group/world-readable or writable file
whose mode cannot be fixed prevents startup with exit code 78. At hot reload,
an invalid permission change rejects the whole file and keeps the last good
configuration.
## Where changes are saved

The admin panel, CLI and setup flow save each change to the file that currently
supplies that key. If only its built-in default supplies the value, it is
written to `server.yml`; credentials always go in `secrets.yml`. A value
currently supplied by an environment variable or flag is read-only and names
that source. Writes preserve the rest of the file, key order and comments, and
replace the file atomically with mode `0600`. If the supplying file is
read-only, the change fails instead of being written elsewhere.

The server never moves a setting between `server.yml` and drop-ins. The one
exception is a credential hand-written in `server.yml` or a drop-in: at the
next start, the server moves it to `secrets.yml`, then removes it from the
source after making a `.bak` copy. If the source cannot be rewritten, the
credential remains there and the server logs one warning. Secret values are
never logged or returned by an API.
## Environment variables

Every-start variables override files, are never saved, and are shown as
read-only where the operator UI exposes configuration. Init-only variables
seed configuration on the first run only; later changes are ignored. The
server reads no generic `{PROJECT_NAME}_*` overrides beyond the exact
variables listed here and project-specific runtime credentials declared in
`IDEA.md`.

### Every start

| Variable | Effect |
|---|---|
| `NO_COLOR` | Disables ANSI color when set and non-empty. |
| `TERM` | `dumb` selects CLI mode and disables configured ANSI color and emojis; explicit `--color=on` can restore color on a TTY unless `NO_COLOR` is set. |
| `DOMAIN` | Highest-priority public host name. |
| `HOSTNAME` | Read only as a fallback after the operating system hostname. |
| `PORT` | Listener port; `--port` takes precedence. |
| `LISTEN` | Listener scope; `--address` takes precedence. |
| `MODE` | Selects `production`, `development` or explicitly opted-in `debug`. |
| `DEBUG` | Enables debug endpoints when truthy; `--debug` takes precedence. |
| `PID_FILE` | PID file path; `--pid` takes precedence. |
| `TZ` | Process timezone, default `America/New_York`. |
| `{PROJECT_NAME}_OUTPUT_COLOR` | Server terminal color setting. |
| `{PROJECT_NAME}_OUTPUT_EMOJI` | Server terminal emoji setting. |
| `CONFIG_DIR` | Config directory; overridden by `--config`. |
| `DATA_DIR` | Data directory; overridden by `--data`. |
| `CACHE_DIR` | Cache directory; overridden by `--cache`. |
| `LOG_DIR` | Log directory; overridden by `--log`. |
| `BACKUP_DIR` | Backup directory; overridden by `--backup`. |
| `DATABASE_DIR` | SQLite file directory; has no config key or flag. |

### First run only

| Variable | Seeds |
|---|---|
| `APPLICATION_NAME`, `APPLICATION_TAGLINE` | `branding.title` and `branding.tagline`. |
| `DB_TYPE`, `DB_HOST`, `DB_TOKEN` | Database driver, URL and libSQL token when `DATABASE_URL` is unset. |
| `DATABASE_URL` | Full database connection string. |
| `CACHE_URL` | Full cache connection string. |
| `CACHE_TYPE`, `CACHE_HOST`, `CACHE_PORT`, `CACHE_DB`, `CACHE_USER`, `CACHE_PASSWORD` | Cache type and connection fields when `CACHE_URL` is unset. |
| `SMTP_HOST`, `SMTP_PORT`, `SMTP_USERNAME`, `SMTP_TLS` | SMTP host, port, username and TLS settings; an unset host leaves SMTP autodetection enabled. |
| `SMTP_PASSWORD` | SMTP password, saved in `secrets.yml`. |
| `SMTP_FROM_NAME`, `SMTP_FROM_EMAIL` | Sender name and address. |

Command-scoped backup and update variables are documented under their
commands in [CLI reference](cli.md).
## Upgrading

If `server.yaml` exists, it is migrated to `server.yml` on startup. When
`server.d/` is absent and the old `yaml.d/` exists, the directory is renamed
once to `server.d/`; its files are unchanged. If both directories exist,
`server.d/` is used and `yaml.d/` is ignored with one warning. A read-only
configuration directory keeps `yaml.d/` and reads it as the drop-in directory,
also with one warning.

Legacy setting names are renamed in place in the file where they were found,
after a `.bak` copy. Canonical destination values win. The server does not
split or combine configuration files during an upgrade.
## Reference

Types follow the default in the AI.md key reference. “Restart” means the
current process keeps its old value until it restarts. All other settings
reload without a restart, subject to their documented subsystem behavior.


### Server identity

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `server.port` | string | `{random}` | Yes | Listen port; empty picks a free port in the 64xxx range at first run, then keeps it; `0:{https}` or `none:{https}` serves HTTPS only |
| `server.address` | string | `"private"` | Yes | Comma-separated `private`, IP addresses and CIDR ranges; see "Listen Scope" (quote an IPv6 value) |
| `web.enabled` | boolean | `true` | Yes | Run the web UI and its TCP listener; falsey opens no TCP listener, and everything else uses the sockets |
| `server.mode` | string | `production` | Yes | `production`, `development` or `debug` (explicit opt-in) |
| `server.fqdn` | string | `{hostname}` | No | Host name detected at first run, informational: `DOMAIN` fixes the public host |
| `server.admin_path` | string | `administration` | No | URL path of the admin panel; this key exists only when PART 28 is implemented and is absent when the admin panel is absent |
| `server.api_version` | string | `v1` | No | API version prefix of `/api/{api_version}/` routes |
| `server.pid` | boolean | `true` | Yes | Create and check the PID file at start (false: none outside containers) |
| `server.daemonize` | boolean | `false` | Yes | Detach from the terminal at start (a service manager is the normal way) |
| `server.baseurl` | string | `/` | No | Path prefix when served below a sub-path; empty or `/` serves from the root |
| `server.token` | string | `(generated)` | No | Operator token (secret): generated at first run when empty, kept in `secrets.yml` |

### Config directory

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `config.dir` | string | `{config_dir}` | Yes | Configuration directory (`--config`, then `CONFIG_DIR`, then the platform default; the file locates itself through these, so the app never writes this key to the file, and a value an operator writes here is accepted but informational and never used to find the file) |

### Data directories

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `data.dir` | string | `{data_dir}` | Yes | Data directory (`--data`, then `DATA_DIR`, then this key) |
| `data.cve.source` | string | `"https://nvd.nist.gov/feeds/json/cve/2.0"` | No | Base URL of the NVD (NIST National Vulnerability Database) JSON 2.0 data feeds |
| `data.trivy.enabled` | boolean | `false` | No | Aqua Trivy vulnerability database (optional, for container scanning) |
| `data.trivy.source` | string | `"ghcr.io/aquasecurity/trivy-db:2"` | No | Trivy database source (OCI layer, schema version 2) |

### Cache

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `cache.dir` | string | `{cache_dir}` | Yes | Cache directory (`--cache`, then `CACHE_DIR`, then this key) |
| `cache.type` | string | `memory` | No | `none`, `memory`, `valkey` or `redis` (valkey or redis for an external cache) |
| `cache.url` | string | `""` | No | Connection URL; when set it wins over host, port, password and db |
| `cache.host` | string | `localhost` | No | Individual connection settings (alternative to url) |
| `cache.port` | number | `6379` | No | Cache port |
| `cache.username` | string | `""` | No | ACL username (Redis 6+) |
| `cache.password` | string | `""` | No | Cache password (secret) |
| `cache.db` | number | `0` | No | Cache database number |
| `cache.tls` | boolean | `false` | No | TLS settings (for secure connections) |
| `cache.tls_skip_verify` | boolean | `true` | No | true = accept any certificate (self-signed); a set `cache.tls_ca` with no mode stated verifies the certificate instead ("TLS", `verify-full`) |
| `cache.tls_ca` | string | `""` | No | Private CA and client certificate |
| `cache.tls_cert` | string | `""` | No | Client certificate for TLS |
| `cache.tls_key` | string | `""` | No | Client key for TLS |
| `cache.pool_size` | number | `10` | No | Connection pool |
| `cache.min_idle` | number | `2` | No | Minimum idle connections |
| `cache.timeout` | string | `5s` | No | Operation timeout |
| `cache.prefix` | string | `"{project_name}:"` | No | Key prefix to avoid collisions (use unique prefix per app) |
| `cache.ttl` | string | `1h` | No | TTL of an entry a project writes without naming its own; every content type of "Cache TTL Defaults" keeps its own fixed TTL, which this key never changes |

### Database

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `db.driver` | string | `sqlite` | Yes | `sqlite` or `libsql`; empty keeps the SQLite default (this template specifies no other driver; a project that adds one defines its schema, dialect and pool rules in IDEA.md `## Business logic`, and MongoDB is never `db.driver`) |
| `db.url` | string | `""` | Yes | Full connection URL; empty uses SQLite at `{db_dir}/server.db`; when set it wins over host, port, name, username and password; `${DATABASE_URL}` ties it to the environment |
| `db.token` | string | `""` | Yes | libSQL auth token (secret, kept in `secrets.yml`; "Secrets File") |
| `db.cache.path` | string | `{data_dir}/db/cache.db` | Yes | Local SQLite mirror file kept beside a remote primary database |
| `db.cache.sync_interval` | string | `30s` | Yes | How often the mirror pulls changes from the remote |
| `db.cache.max_age` | string | `1h` | Yes | Mirror age after which a read goes to the remote while it is reachable |
| `db.pool.max_open` | number | `25` | Yes | Max open connections |
| `db.pool.max_idle` | number | `5` | Yes | Max idle connections |
| `db.pool.max_lifetime` | string | `5m` | Yes | Max connection lifetime |
| `db.pool.max_idle_time` | string | `1m` | Yes | Max idle time before close |

### Logging

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `log.dir` | string | `{log_dir}` | Yes | Log directory (`--log`, then `LOG_DIR`, then this key) |
| `log.level` | string | `""` | No | `debug`, `info`, `warn` or `error`; empty follows the mode |
| `log.access.type` | string | `apache` | No | Access log layout: `apache` (Combined), `apache_common`, `nginx`, `json` or `custom` |
| `log.access.file` | string | `access.log` | No | Access log file name inside `log.dir` |
| `log.error.file` | string | `error.log` | No | Error log file name inside `log.dir` |
| `log.custom` | string | `""` | No | Format string of the ACCESS log when `log.access.type` is `custom` (`custom` is accepted for the access log only; every other kind keeps the formats of its own row in "Log Files", and a `type: custom` set on another kind is invalid and ignored with one warning, the kind keeping its default). `log.access.custom` wins over this key. When the type is `custom` and both are empty, the access log uses its default layout, `apache`, with ONE warning; a configuration is never rejected for it ("Startup Never Fails") |
| `log.access.custom` | string | `""` | No | The access log's own format string, used when `log.access.type` is `custom`; it wins over `log.custom`; an empty value falls back to `log.custom`, and when both are empty the access log uses `apache` with ONE warning |
| `log.rotate` | string | `weekly,50MB` | No | Rotation policy for every log: any combination the "Rotation Options" table lists (`never`, `daily`, `weekly`, `monthly`, `yearly`, a size alone such as `50MB` or `1GB`, or a time and a size joined by a comma, whichever comes first) |
| `log.keep` | string | `none` | No | Rotated files kept: `none` deletes each file right after rotation, `N` keeps N files, `Nd`, `Nw` and `Nm` keep files for N days, weeks or months, `forever` never deletes ("Retention Options") |
| `log.compress` | boolean | `false` | No | Compress rotated files of every log kind with gzip (only useful when `log.keep` is not `none`); `log.audit.compress` is the only per-kind override (when it is `true` or `false` it wins for the audit log; the other kinds always follow `log.compress`) |
| `log.access.rotate` | string | `monthly` | No | Rotation policy of the access log, overriding `log.rotate` |
| `log.server.type` | string | `text` | No | Server log format |
| `log.error.type` | string | `nginx` | No | Error log format: `nginx`, `text` or `json` |
| `log.audit.enabled` | boolean | `true` | No | Write the audit log |
| `log.audit.type` | string | `json` | No | Audit log format |
| `log.audit.rotate` | string | `daily` | No | Rotation policy of the audit log |
| `log.audit.compress` | string | `""` | No | `true` or `false` for the audit log; empty follows `log.compress` (only useful when `log.audit.keep` is not `none`) |
| `log.security.type` | string | `fail2ban` | No | Security log format |
| `log.debug.enabled` | boolean | `false` | No | Debug log has an enabled flag since it's for troubleshooting only |
| `log.debug.type` | string | `text` | No | Debug log format |
| `log.protocol.{service_id}.{log_id}.file` | string | service-conventional filename | No | Unique safe basename inside `log.dir` for the declared service and stream identified by `{service_id}` and `{log_id}`; no path separators or traversal |
| `log.protocol.{service_id}.{log_id}.type` | string | service format default | No | The declared service-stream format; accepted values are the formats documented for that stream in "Protocol Service Logs" |
| `log.syslog.enabled` | boolean | `false` | No | requires a valid address when enabled |
| `log.syslog.forward_debug` | boolean | `false` | No | true also forwards the debug stream to this sink only |
| `log.syslog.address` | string | `""` | No | Syslog target: `host`, `host:port` (an IPv6 literal in brackets, `[::1]:514`) or an absolute Unix socket path; a missing port takes the default of `log.syslog.transport` (UDP and TCP 514, TLS 6514); empty = no syslog |
| `log.syslog.transport` | string | `udp` | No | `udp`, `tcp` or `tls` |
| `log.syslog.app_name` | string | `"{project_name}"` | No | Syslog APP-NAME |
| `log.syslog.facility` | string | `user` | No | Syslog facility |
| `log.syslog.tls_verify_peer` | boolean | `true` | No | Verify the syslog server certificate (TLS only) |
| `log.syslog.tls_ca_file` | string | `""` | No | CA bundle for the syslog server |
| `log.syslog.tls_client_cert_file` | string | `""` | No | Client certificate for mutual TLS to syslog |
| `log.syslog.tls_client_key_file` | string | `""` | No | Client key for mutual TLS to syslog |
| `log.audit.file` | string | `audit.log` | Yes | Audit log file name inside `log.dir`: 1–64 characters of `[A-Za-z0-9._-]`; a name that ends in `.anchor` or equals another log file of the server (`server.log`, `access.log`, `error.log`, `security.log`, `debug.log`) is invalid, because the anchor `{stem}.anchor` or the other stream would share the file |
| `log.audit.keep` | string | `none` | No | none, N, Nd, Nw, Nm, or `forever` (never deleted) ("Audit Log Retention") |
| `log.audit.group` | string | `""` | Yes | System mode: an existing group that may read the audit log; empty = none |
| `log.audit.include_user_agent` | boolean | `true` | No | Add `actor.user_agent` to audit entries that come from a request ("Audit Log Format") |

### Terminal output

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `output.color` | string | `auto` | No | Color of the server's own terminal output: `auto`, or any truthy or falsey value (`--color`, `{PROJECT_NAME}_OUTPUT_COLOR`); a non-empty `NO_COLOR` overrides it (PART 8) |
| `output.emoji` | string | unset | No | Truthy or falsey forces emojis on or off; unset is automatic (`{PROJECT_NAME}_OUTPUT_EMOJI`); a non-empty `NO_COLOR` overrides it (PART 8) |

### Metrics and Loki

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `metrics.loki.url` | string | `""` | No | Full Loki push URL, which MUST end in `/loki/api/v1/push` ("Loki sink"); empty = no Loki forwarding |
| `metrics.loki.token.push` | string | `""` | No | Bearer token sent to Loki on every push (secret, set by the operator, never generated) |
| `metrics.loki.token.pull` | string | `""` | No | Token that protects `/server/metrics/loki` (secret, generated into `secrets.yml` when unset) |
| `metrics.loki.enabled` | boolean | `false` | No | Forward logs to Loki; requires a valid `metrics.loki.url` |
| `metrics.loki.debug` | boolean | `false` | No | true also forwards the debug stream to this sink only |
| `metrics.loki.tenant` | string | `""` | No | Loki tenant ID (`X-Scope-OrgID`) |
| `metrics.loki.username` | string | `""` | No | secret for Basic authentication |
| `metrics.loki.password` | string | `""` | No | secret for Basic authentication |
| `metrics.loki.environment` | string | `""` | No | Value of the `environment` label |
| `metrics.enabled` | boolean | `true` | No | Serve the metrics endpoint |
| `metrics.root.enabled` | boolean | `true` | No | Also serve metrics at the root path |
| `metrics.allow_unauthenticated` | boolean | `false` | No | Skip metrics token checks, for firewalled internal networks only |
| `metrics.prometheus.token` | string | `""` | No | Per-service bearer tokens - generated into secrets.yml when unset |
| `metrics.grafana.token` | string | `""` | No | Bearer token for Grafana scrapes (secret) |
| `metrics.include_system` | boolean | `true` | No | Include system metrics (CPU, memory, disk) |
| `metrics.include_runtime` | boolean | `true` | No | Include runtime metrics |
| `metrics.duration_buckets` | list | `[0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1, 2.5, 5, 10]` | No | Histogram buckets for request duration (seconds) |
| `metrics.size_buckets` | list | `[100, 1000, 10000, 100000, 1000000, 10000000]` | No | Histogram buckets for request size (bytes) |

### TLS

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `ssl.enabled` | boolean | `false` | Yes | Serve HTTPS directly (false: plain HTTP behind a reverse proxy) |
| `ssl.letsencrypt.enabled` | boolean | `false` | No | Obtain and renew certificates from Let's Encrypt |
| `ssl.cert` | string | `""` | Yes | Manual certificate path (PEM, full chain; user managed, no auto-renewal); when set and loadable the pair is used INSTEAD of auto-detection |
| `ssl.key` | string | `""` | Yes | Manual private-key path (PEM); empty means the key is in the `ssl.cert` file; a key without `ssl.cert` is ignored with ONE warning; a pair that cannot be loaded is ONE warning and auto-detection applies ("Startup Never Fails") |
| `ssl.min_version` | string | `"TLS1.2"` | Yes | TLS1.2, TLS1.3 |
| `ssl.letsencrypt.email` | string | `""` | No | ACME account e-mail; empty uses `contact.admin.email` |
| `ssl.letsencrypt.challenge` | string | `http-01` | No | http-01, tls-alpn-01, dns-01 |
| `ssl.letsencrypt.staging` | boolean | `false` | No | Use staging server for testing |
| `ssl.letsencrypt.domains` | list | `[]` | No | Certificate domains |
| `ssl.letsencrypt.dns_provider` | string | `""` | No | DNS provider ID; used by the `dns-01` challenge only |
| `ssl.letsencrypt.dns_credentials` | mapping | `{}` | No | ONE flat map of the provider's lego environment variable names to string values (secrets, kept in `secrets.yml`; the one exception is the key file path `DNSUPDATE_TSIG_FILE`, which stays in `server.yml` or a drop-in), for example `DNSUPDATE_TSIG_KEY: "acme"` |

### Limits

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `limit.read.requests` | number | `120` | No | per minute per IP (per token when authenticated) |
| `limit.read.window` | number | `60` | No | Window in seconds of the `read` class |
| `limit.write.requests` | number | `10` | No | per minute per IP (per token when authenticated) |
| `limit.write.window` | number | `60` | No | Window in seconds of the `write` class |
| `limit.health.requests` | number | `120` | No | per minute per IP (per token when authenticated) (health/status endpoints) |
| `limit.health.window` | number | `60` | No | Window in seconds of the `health` class |
| `limit.strict.requests` | number | `10` | No | Token issue, reveal, rotate and revoke: requests per window |
| `limit.strict.window` | number | `900` | No | Window in seconds of the `strict` class |
| `limit.auth_failures.requests` | number | `5` | No | Failed authentications per IP before lockout |
| `limit.auth_failures.window` | number | `900` | No | Window in seconds of the `auth_failures` class |
| `limit.auth_failures.prefix_requests` | number | `20` | No | Failed comparisons against one token prefix, all IPs together |
| `limit.auth_failures.global_requests` | number | `1000` | No | failed attempts server-wide |
| `limit.file_upload.requests` | number | `10` | No | per hour per IP (per authenticated principal and client IP) |
| `limit.file_upload.window` | number | `3600` | No | Window in seconds of the `file_upload` class |
| `limit.global_burst` | number | `240` | No | per minute per IP (per token when authenticated) (absolute ceiling across all endpoint types) |
| `limit.max_body_size` | string | `10MB` | No | Largest accepted request body |
| `limit.max_active_requests` | string | `CPU-scaled` | No | Optional override; omitted, it is `max(32, min(4096, logical CPUs × 64))` |
| `limit.read_timeout` | string | `30s` | No | HTTP read timeout |
| `limit.write_timeout` | string | `30s` | No | HTTP write timeout |
| `limit.idle_timeout` | string | `120s` | No | HTTP keep-alive idle timeout |

### Compression

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `compression.enabled` | boolean | `true` | No | Compress responses (gzip, brotli) when the client accepts it |
| `compression.level` | number | `5` | No | Compression level 1-9 |
| `compression.types` | list | `[text/html, text/css, text/javascript, application/json, application/xml]` | No | MIME types to compress |

### Web

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `web.cors` | string | `"*"` | No | `*` (default: every origin allowed, credentials not allowed, no allow-list is built), `fqdn`, `remote`, an origin list or a mix; empty = no CORS |
| `web.hsts.enabled` | boolean | `true` | No | Send the `Strict-Transport-Security` header |
| `web.hsts.max_age_seconds` | number | `63072000` | No | HSTS lifetime in seconds (2 years, preload-list eligible) |
| `web.hsts.include_subdomains` | boolean | `true` | No | Add `includeSubDomains` to the HSTS header |
| `web.hsts.preload` | boolean | `true` | No | Add `preload` to the HSTS header |
| `web.reports.rate_limit_per_minute` | number | `60` | No | Public reports endpoints: refill rate per IP |
| `web.reports.rate_limit_per_ip_burst` | number | `10` | No | Token-bucket capacity per IP |
| `web.headers.coop` | string | `"unsafe-none"` | No | Modern / privacy / cross-origin headers — see subsections below |
| `web.headers.coep` | string | `"unsafe-none"` | No | Cross-Origin-Embedder-Policy |
| `web.headers.corp` | string | `"cross-origin"` | No | Cross-Origin-Resource-Policy |
| `web.headers.origin_agent_cluster` | boolean | `true` | No | Send the `Origin-Agent-Cluster` header |
| `web.headers.cross_domain_policies` | string | `"none"` | No | X-Permitted-Cross-Domain-Policies |
| `web.headers.dns_prefetch_control` | string | `""` | No | "" = omit (browser default) |
| `web.headers.honor_sec_gpc` | boolean | `true` | No | Treat a `Sec-GPC: 1` request as an opt-out of sale and sharing |
| `web.headers.honor_dnt` | boolean | `false` | No | DNT is dead in modern browsers — off by default |
| `web.headers.sec_fetch_validation` | boolean | `true` | No | Reject cross-site state-changing requests on frontend routes only (a CSRF defense layer) |
| `web.headers.server_timing_in_debug_only` | boolean | `true` | No | `true`: Server-Timing is emitted in debug mode only; `false`: it is never emitted, not even in debug mode. The production prohibition is absolute and no value of this key lifts it ("Server-Timing (Debug Mode Only)") |
| `web.headers.clear_site_data_on_consent_withdrawal` | boolean | `true` | No | Send `Clear-Site-Data` when consent is withdrawn |
| `web.headers.clear_site_data_execution_contexts` | boolean | `false` | No | `true`: token-revocation responses also send `executionContexts`, which reloads open SPA tabs (Forget, which revokes nothing, never does) |
| `web.headers.nel_enabled` | boolean | `true` | No | Send Network Error Logging headers |
| `web.headers.nel_max_age_seconds` | number | `2592000` | No | NEL `max_age` in seconds (30 days) |
| `web.headers.nel_include_subdomains` | boolean | `true` | No | NEL covers subdomains |
| `web.headers.nel_sample_rate` | number | `1.0` | No | 0.0..1.0 — sample failures to control volume |
| `web.csp.enabled` | boolean | `true` | No | Send the `Content-Security-Policy` header |
| `web.csp.mode` | string | `enforce` | No | enforce \\| report-only |
| `web.csp.reports_enabled` | boolean | `true` | No | Accept and store CSP violation reports |
| `web.csp.reports_sample_rate` | number | `1.0` | No | Share of CSP violation reports that are stored, `0.0` to `1.0` |
| `web.robots.allow` | string | `- / - /api` | No | `robots.txt` Allow lines |
| `web.robots.deny` | list | `[]` | No | `robots.txt` Disallow lines |
| `web.security.report_url` | string | `"https://github.com/{project_org}/{project_name}/security/advisories/new"` | No | Primary contact — GitHub private vulnerability reporting |
| `web.security.keyservers` | string | `- keys.openpgp.org` | No | PGP keyservers the security key is published to |
| `web.security.expires` | string | `"{1year}"` | No | Auto-calculated 1 year from generation |
| `web.llms.include_endpoints` | boolean | `true` | No | Auto-generate endpoint list from routes |
| `web.llms.include_schemas` | boolean | `false` | No | Include request/response schemas (verbose) |
| `web.llms.custom_sections` | list | `[]` | No | Sections appended after the generated ones, in this order |
| `web.custom_domains.enabled` | boolean | `true` | No | Accept any name whose DNS points at the server (PART 8 "Custom Domains (DNS Only)") |
| `web.custom_domains.max` | number | `50` | No | Most accepted names at once; `0` is unlimited |
| `web.ui.theme` | string | `dark` | No | Default theme for visitors without a theme cookie |
| `web.ui.accent` | string | `""` | No | Brand color `#RRGGBB`; empty = built-in |
| `web.announcements.enabled` | boolean | `true` | No | Show announcement banners |
| `web.announcements.messages` | list | `[]` | No | List of announcement messages |
| `web.csrf.enabled` | boolean | `true` | No | CSRF protection; disable only for an API-only deployment with no browser forms |
| `web.csrf.secure` | string | `auto` | No | `Secure` flag of the CSRF cookie: `auto` follows the scheme |
| `web.csrf.exempt_paths` | list | `[]` | No | Frontend paths exempt from CSRF (globs); `/api/**` never needs one |
| `web.headers.clear_site_data_on_token_revocation` | boolean | `true` | No | Send `Clear-Site-Data` when a token is revoked |
| `web.security.policy` | string | `""` | No | Disclosure policy page body (Markdown); empty uses the built-in safe-harbor text |

### Sessions

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `session.admin.idle_timeout` | string | `24h` | No | Admin session idle expiry |
| `session.user.idle_timeout` | string | `24h` | No | User session idle expiry |
| `session.extend_on_activity` | boolean | `true` | No | Reset the idle timeout on each request |

### Security

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `security.encryption_key` | string | `""` | No | Base64 key (32 bytes) for data at rest; empty = generated at first run (secret) |
| `security.encryption_key_version` | number | `1` | No | Version of the at-rest key, raised by each rotation; kept in `secrets.yml` next to the key (not a secret itself) |
| `security.blocklists.enabled` | boolean | `true` | No | Master enable/disable for all blocklist enforcement |
| `security.blocklists.extra_sources` | list | `[]` | No | Blocklist sources the operator adds (the built-in firehol_level1 is always on) |
| `security.allowlist` | list | `[]` | No | A YAML list of IPs and CIDR ranges that bypass blocklists and country blocking. Each entry is an object with a required `cidr` (an IP or a CIDR) and an optional `description`, as in "Allowlist" of PART 12; a bare string entry is accepted as the `cidr` of an entry with no description. An entry whose `cidr` does not parse is invalid and skipped with one warning. The entries of the configuration example are illustrative, never defaults |
| `security.blocklists.auto_update` | boolean | `true` | No | Auto-update all enabled blocklists on schedule |
| `security.blocklists.action` | string | `reject` | No | Action when a blocked IP connects reject = return 403 Forbidden drop = close connection silently (no response) |
| `security.blocklists.log_blocked` | boolean | `true` | No | Log blocked requests |
| `security.blocklists.reject_message` | string | `""` | No | Custom 403 text; empty uses the translated `errors.forbidden` |
| `security.ip_block.enabled` | boolean | `true` | No | Block abusive IPs |
| `security.ip_block.escalation` | boolean | `true` | No | Lengthen the block of a repeat offender |
| `security.ip_block.first_duration` | string | `1h` | No | First block length |
| `security.ip_block.max_duration` | string | `7d` | No | Longest block |
| `security.reports.retention_days` | number | `365` | No | Days closed security reports are kept |
| `security.mfa.enabled` | boolean | `false` | No | Require two-factor authentication for administrators |
| `security.mfa.methods` | list | `[totp, passkey]` | No | Allowed two-factor methods: a YAML list (a JSON array in the API) of `totp` and `passkey`, at least one; only a listed method can be enrolled and counts toward the requirement of `security.mfa.enabled`; an empty list or another value is invalid |
| `security.blocked_ips` | list | `[]` | No | IPs and CIDR ranges blocked at start (list) |

### Archive import

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `import.max_archive_size` | string | `1G` | No | Largest archive accepted by a user-facing import (only when IDEA.md declares one) |
| `import.max_expanded_size` | string | `4G` | No | Largest total expanded size of an import |
| `import.max_files` | number | `10000` | No | Most files in an import archive |
| `import.max_file_size` | string | `512M` | No | Largest single extracted file |
| `import.max_ratio` | number | `100` | No | Largest expanded-to-compressed ratio (100 = 100:1) |

### Restore

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `restore.max_archive_size` | string | `20GB` | No | Largest disaster-recovery archive file |
| `restore.max_expanded_size` | string | `50GB` | No | Largest total size of the expanded base plus incremental |
| `restore.max_files` | number | `1000000` | No | Most entries in the expansion |
| `restore.max_path_length` | number | `4096` | No | Longest entry path in bytes |

### Proxy

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `proxy.trusted` | list | `[]` | No | Additional IPs/CIDRs to trust (the always-trusted ranges are never listed here) |
| `proxy.ip_header` | string | `auto` | No | Header that carries the client IP |

### URL detection

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `url_detection.learning` | boolean | `true` | No | Enable smart domain learning |
| `url_detection.min_samples` | number | `3` | No | Trusted-proxy requests before a learned host counts (an integer from 1 to 1000; anything else is rejected with `422`) |
| `url_detection.sample_window` | string | `5m` | No | Time window for pattern analysis (a duration from `1m` to `24h`; anything else is rejected with `422`) |
| `url_detection.log_changes` | boolean | `true` | No | Log domain changes to application log |
| `url_detection.live_reload` | boolean | `true` | No | Allow live reload without restart |

### Tokens

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `token.max_linked` | number | `25` | No | Most active linked tokens per owner |

### Notifications

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `notify.email.smtp_host` | string | `""` | No | SMTP host; empty autodetects a local server |
| `notify.email.smtp_port` | number | `587` | No | SMTP port |
| `notify.email.smtp_username` | string | `""` | No | SMTP user |
| `notify.email.smtp_password` | string | `""` | No | SMTP password (secret) |
| `notify.email.smtp_tls` | string | `auto` | No | `auto`, `starttls`, `tls` or `none` |
| `notify.email.from_name` | string | `""` | No | Sender name; empty = the application title |
| `notify.email.from_email` | string | `""` | No | Sender address; empty = `no-reply@{fqdn}` |
| `notify.email.reply_to` | string | `""` | No | Reply-To address of outgoing e-mail; empty = none |
| `notify.database_error.enabled` | boolean | `true` | No | Notify on repeated database errors |
| `notify.database_error.failures` | number | `3` | No | Failures before notifying |
| `notify.database_error.repeat` | string | `24h` | No | Minimum time between repeats |
| `notify.disk_low.enabled` | boolean | `true` | No | Notify when free disk space is low |
| `notify.disk_low.threshold_percent` | number | `85` | No | Used-space percent that triggers it |
| `notify.disk_low.repeat` | string | `24h` | No | Minimum time between repeats |
| `notify.webui.position` | string | `top-right` | No | Toast position |
| `notify.webui.duration` | number | `3` | No | Success and info toast seconds (0 = manual) |
| `notify.webui.warning_duration` | number | `5` | No | Warning toast seconds (0 = manual) |
| `notify.email.events_startup` | boolean | `false` | No | E-mail on startup |
| `notify.email.events_shutdown` | boolean | `false` | No | E-mail on shutdown |
| `notify.email.events_backup_complete` | boolean | `false` | No | E-mail on backup complete |
| `notify.email.events_backup_failed` | boolean | `true` | No | E-mail on backup failed |
| `notify.email.events_ssl_expiring` | boolean | `true` | No | E-mail on ssl expiring |
| `notify.email.events_ssl_renewed` | boolean | `false` | No | E-mail on ssl renewed |
| `notify.email.events_ssl_renewal_failed` | boolean | `true` | No | E-mail on ssl renewal failed |
| `notify.email.events_security_alert` | boolean | `true` | No | E-mail on security alert |
| `notify.email.events_scheduler_error` | boolean | `true` | No | E-mail on scheduler error |
| `notify.email.events_update_available` | boolean | `false` | No | E-mail on update available |
| `notify.email.events_update_installed` | boolean | `true` | No | E-mail on update installed |
| `notify.email.events_update_failed` | boolean | `true` | No | E-mail on update failed |
| `notify.email.events_update_staged` | boolean | `true` | No | E-mail on update staged |
| `notify.email.ssl_expiring_days` | number | `7` | No | Largest urgent rung that is e-mailed: 7, 3 or 1 |
| `notify.email.events_ip_blocked` | boolean | `false` | No | E-mail on an IP block other than the abuse-detection block, which always emails (through the `security_alert` template) |

### Contacts

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `contact.admin.email` | string | `"webmaster@{fqdn}"` | No | Server-internal recipient (RFC 2142 role mailbox, never public); empty is the same as unset. |
| `contact.admin.webhooks_telegram` | string | `""` | No | Telegram webhook URL for admin contact messages |
| `contact.admin.webhooks_discord` | string | `""` | No | Discord webhook URL for admin contact messages |
| `contact.admin.webhooks_slack` | string | `""` | No | Slack webhook URL for admin contact messages |
| `contact.admin.webhooks_generic` | string | `""` | No | Generic webhook URL for admin contact messages |
| `contact.security.email` | string | `"security@{fqdn}"` | No | RFC 2142 standard role mailbox |
| `contact.security.webhooks_telegram` | string | `""` | No | Telegram webhook URL for security contact messages |
| `contact.security.webhooks_discord` | string | `""` | No | Discord webhook URL for security contact messages |
| `contact.security.webhooks_slack` | string | `""` | No | Slack webhook URL for security contact messages |
| `contact.security.webhooks_generic` | string | `""` | No | Generic webhook URL for security contact messages |
| `contact.abuse.email` | string | `""` | No | RFC 2142 standard role mailbox is abuse@{fqdn} — opt in explicitly |
| `contact.abuse.webhooks_telegram` | string | `""` | No | Telegram webhook URL for abuse contact messages |
| `contact.abuse.webhooks_discord` | string | `""` | No | Discord webhook URL for abuse contact messages |
| `contact.abuse.webhooks_slack` | string | `""` | No | Slack webhook URL for abuse contact messages |
| `contact.abuse.webhooks_generic` | string | `""` | No | Generic webhook URL for abuse contact messages |
| `contact.dpo.name` | string | `""` | No | Data protection officer name |
| `contact.dpo.email` | string | `""` | No | Data protection officer e-mail |
| `contact.general.email` | string | `""` | No | General contact e-mail; empty means there is no PUBLIC general address (`{api_contact}` is omitted and the privacy page's DPO fallback shows no address) while delivery to the `general` recipient still goes to `contact.admin.email` ("Resolution Order Per Role") |
| `contact.general.webhooks_telegram` | string | `""` | No | Telegram webhook URL for general contact messages |
| `contact.general.webhooks_discord` | string | `""` | No | Discord webhook URL for general contact messages |
| `contact.general.webhooks_slack` | string | `""` | No | Slack webhook URL for general contact messages |
| `contact.general.webhooks_generic` | string | `""` | No | Generic webhook URL for general contact messages |

### Scheduler

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `scheduler.geoip_update.enabled` | boolean | `true` | No | Run the geoip update task |
| `scheduler.geoip_update.schedule` | string | random minute on Sunday from 03:00 to 05:59, saved at first run ("Randomized start time") | No | Cron expression or `@every {duration}` |
| `scheduler.geoip_update.retry_on_fail` | boolean | `true` | No | Retry the geoip update task after a failure |
| `scheduler.geoip_update.retry_delay` | string | `1h` | No | Wait before the retry |
| `scheduler.blocklist_update.enabled` | boolean | `true` | No | Run the blocklist update task |
| `scheduler.blocklist_update.schedule` | string | random minute from 03:00 to 05:59, saved at first run ("Randomized start time") | No | Cron expression or `@every {duration}` |
| `scheduler.blocklist_update.retry_on_fail` | boolean | `true` | No | Retry the blocklist update task after a failure |
| `scheduler.blocklist_update.retry_delay` | string | `1h` | No | Wait before the retry |
| `scheduler.cve_update.enabled` | boolean | `true` | No | Run the cve update task |
| `scheduler.cve_update.schedule` | string | random minute from 03:00 to 05:59, saved at first run ("Randomized start time") | No | Cron expression or `@every {duration}` |
| `scheduler.cve_update.retry_on_fail` | boolean | `true` | No | Retry the cve update task after a failure |
| `scheduler.cve_update.retry_delay` | string | `5m` | No | Wait before the retry |
| `scheduler.log_rotation.enabled` | boolean | `true` | No | Run the log rotation task |
| `scheduler.log_rotation.schedule` | string | `"0 0 * * *"` | No | Cron expression or `@every {duration}` |
| `scheduler.token_cleanup.enabled` | boolean | `true` | No | Run the token cleanup task |
| `scheduler.token_cleanup.schedule` | string | `"@every 15m"` | No | Cron expression or `@every {duration}` |
| `scheduler.backup_daily.enabled` | boolean | `true` | No | Run the backup daily task |
| `scheduler.backup_daily.schedule` | string | `"0 2 * * *"` | No | Cron expression or `@every {duration}` |
| `scheduler.ssl_renewal.enabled` | boolean | `true` | No | Run the ssl renewal task |
| `scheduler.ssl_renewal.schedule` | string | `"0 3 * * *"` | No | Cron expression or `@every {duration}` |
| `scheduler.healthcheck_self.enabled` | boolean | `true` | No | Run the healthcheck self task |
| `scheduler.healthcheck_self.schedule` | string | `"@every 5m"` | No | Cron expression or `@every {duration}` |
| `scheduler.timezone` | string | `America/New_York` | No | Timezone of scheduled tasks |
| `scheduler.catch_up_window` | string | `1h` | No | Catch-up window |
| `scheduler.cookie_key_rotation.schedule` | string | `"20 3 * * *"` | No | Cron expression or `@every {duration}` |
| `scheduler.update_check.schedule` | string | random minute from 03:00 to 05:59, saved at first run ("Randomized start time") | No | Cron expression or `@every {duration}` |
| `scheduler.update_check.enabled` | boolean | `true` | No | Run the update check task |
| `scheduler.public_ip_refresh.schedule` | string | `"@every 12h"` | No | Cron expression or `@every {duration}` |
| `scheduler.public_ip_refresh.enabled` | boolean | `true` | No | Run the public ip refresh task |
| `scheduler.keyserver_retry.schedule` | string | `"@every 15m"` | No | Cron expression or `@every {duration}` |
| `scheduler.keyserver_retry.enabled` | boolean | `true` | No | Run the keyserver retry task |
| `scheduler.backup_hourly.schedule` | string | `"@hourly"` | No | Cron expression or `@every {duration}` |
| `scheduler.backup_hourly.enabled` | boolean | `false` | No | Run the backup hourly task |
| `scheduler.database_check.schedule` | string | `"@every 1m"` | No | Cron expression or `@every {duration}` |
| `scheduler.disk_check.schedule` | string | `"@every 5m"` | No | Cron expression or `@every {duration}` |
| `scheduler.security_cleanup.enabled` | boolean | `true` | No | Run the security cleanup task |
| `scheduler.security_cleanup.schedule` | string | `"30 3 * * *"` | No | Cron expression or `@every {duration}` |
| `scheduler.ip_block_cleanup.enabled` | boolean | `true` | No | Run the ip block cleanup task |
| `scheduler.ip_block_cleanup.schedule` | string | `"@every 1m"` | No | Cron expression or `@every {duration}` |
| `scheduler.health_probe.enabled` | boolean | `true` | No | Run the health probe task |
| `scheduler.health_probe.schedule` | string | `"@every 30s"` | No | Cron expression or `@every {duration}` |
| `scheduler.disk_check.enabled` | boolean | `true` | No | Run the disk check task |
| `scheduler.database_check.enabled` | boolean | `true` | No | Run the database check task |

### Maintenance

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `maintenance.self_healing.retry_interval` | string | `30s` | No | Time between recovery attempts |
| `maintenance.self_healing.max_attempts` | number | `0` | No | Attempts before giving up; 0 = unlimited |
| `maintenance.cleanup.disk_threshold` | number | `90` | No | Start cleanup above this used-disk percent |
| `maintenance.cleanup.log_retention_days` | number | `7` | No | Days of logs kept by cleanup |
| `maintenance.notify.on_enter` | boolean | `true` | No | Email when maintenance mode starts (the `maintenance_entered` template, to `contact.admin.email`; needs email configured) |
| `maintenance.notify.on_exit` | boolean | `true` | No | The one switch of the `maintenance_recovered` email, sent to `contact.admin.email` when the server leaves maintenance mode (needs email configured); it gates no other notification, and the `server.maintenance_exited` audit event is written either way |

### Backup

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `backup.dir` | string | `{backup_dir}` | Yes | Backup directory (`--backup`, then `BACKUP_DIR`, then this key) |
| `backup.encryption.enabled` | boolean | `false` | No | Derived and read-only: `true` exactly when a backup password is set, so it is `false` until the operator sets one (the password is optional) |
| `backup.retention.max_backups` | number | `1` | No | Most backups kept (1-365) |
| `backup.retention.keep_weekly` | number | `0` | No | Weekly backups kept (0-52) |
| `backup.retention.keep_monthly` | number | `0` | No | Monthly backups kept (0-12) |
| `backup.retention.keep_yearly` | number | `0` | No | Yearly backups kept (0-10) |
| `backup.retention.max_total_size` | string | `"10%"` | No | Hard cap on the total size of all backups |
| `backup.encryption.password` | string | `""` | No | Backup encryption password (secret); setting it turns encryption on |

### CLI distribution

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `cli.binary_download.dir` | string | `{data_dir}/cli` | No | Directory holding the release files the server distributes (a directory: a change needs a restart) |
| `cli.binary_download.require_auth` | boolean | `false` | No | `true`: the CLI binary download needs an `Authorization: Bearer` token; `false`: it is public |

### Updates

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `update.branch` | string | `stable` | No | Release channel |
| `update.auto_install` | boolean | `false` | No | Install updates the update check finds (false: notify only) |
| `update.defer_days` | number | `0` | No | Adopt a release only after it is this many days old (0-365) |

### GeoIP

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `geoip.deny_countries` | list | `[]` | No | Block these ISO country codes |
| `geoip.allow_countries` | list | `[]` | No | Allow only these ISO country codes (wins over deny) |
| `geoip.unknown_behavior` | string | `allow` | No | `allow` or `block` for a request whose successful lookup finds no country (`UNKNOWN`); independent of the country allowlist, so `allow` keeps those requests unrestricted even when an allowlist is set |
| `geoip.content_restrictions` | mapping | `{}` | No | Map of ISO country code to restricted content IDs |
| `geoip.presets` | mapping | `{}` | No | Named country lists reused in allow and deny |

### Privacy

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `privacy.data.sold` | boolean | `false` | No | Declare that user data is sold (true selects the sale notice) |
| `privacy.data.stored_on_server` | boolean | `true` | No | Where is user data stored? All data on this server (not third-party cloud) |
| `privacy.data.sharing` | list | `[{condition: analytics, when: "Tracking configured (tracking.type set) AND user consents", data: "Page views, browser type, country; the provider also receives the visitor's IP address, because the visitor's browser contacts it"}, {condition: email, when: "SMTP configured for sending emails", data: "Email address, message content"}, {condition: user_initiated, when: "User explicitly shares content (social buttons, exports)", data: "Whatever user chooses to share"}]` | No | When data MAY be shared with third parties |
| `privacy.retention.period` | string | `"Account data is retained while your account is active. Upon account deletion, all personal data is permanently deleted within 30 days. Anonymized analytics data may be retained for up to 12 months."` | No | How long user data is kept (shown on privacy page) |
| `privacy.retention.export_available` | boolean | `true` | No | Can users export their data? |
| `privacy.retention.deletion_available` | boolean | `true` | No | Can users delete their account? |
| `privacy.consent.show_until_acknowledged` | boolean | `true` | No | Show the banner until the visitor acts |
| `privacy.consent.message` | string | `"In accordance with the EU GDPR law this message is being displayed. We use cookies for essential site functionality and, with your consent, for preferences and analytics. Your data is stored on our servers and is never sold."` | No | Non-essential cookies and tracking are OPT-IN |
| `privacy.consent.message_if_sold` | string | `"In accordance with the EU GDPR law this message is being displayed. We use cookies for essential site functionality and, with your consent, for preferences and analytics. Your data may be shared with or sold to third parties as described in our Privacy Policy."` | No | Banner message when `privacy.data.sold` is `true` (dynamic) |
| `privacy.consent.policy_text` | string | `"Privacy Policy"` | No | Privacy policy link |
| `privacy.consent.policy_url` | string | `"/server/privacy"` | No | Privacy policy URL |
| `privacy.consent.policy_version` | string | `"1"` | No | Policy version recorded with every consent event |
| `privacy.consent.buttons_decline` | string | `"Decline"` | No | Decline button text |
| `privacy.consent.buttons_accept` | string | `"I Agree"` | No | Accept button text |
| `privacy.consent.show_preferences` | boolean | `true` | No | Show "Manage Preferences" link for granular control |
| `privacy.consent.preferences_text` | string | `"Manage Preferences"` | No | Preferences link text |
| `privacy.cookies.preferences_enabled` | boolean | `true` | No | Offer the preferences cookie category |
| `privacy.cookies.analytics_enabled` | boolean | `true` | No | Offer the analytics cookie category |
| `privacy.third_party.services` | list | `[]` | No | Third-party services declared to visitors (list) |

### Compliance

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `compliance.gdpr` | boolean | `false` | No | All disabled by default - enable individually |
| `compliance.ccpa` | boolean | `false` | No | Declare CCPA compliance |
| `compliance.hipaa` | boolean | `false` | No | Declare HIPAA compliance |
| `compliance.soc2` | boolean | `false` | No | Declare SOC2 compliance |
| `compliance.pci_dss` | boolean | `false` | No | Declare PCI_DSS compliance |
| `compliance.iso27001` | boolean | `false` | No | Declare ISO27001 compliance |
| `compliance.fedramp` | boolean | `false` | No | Declare FEDRAMP compliance |
| `compliance.lgpd` | boolean | `false` | No | Declare LGPD compliance |
| `compliance.pipeda` | boolean | `false` | No | Declare PIPEDA compliance |
| `compliance.appi` | boolean | `false` | No | Declare APPI compliance |
| `compliance.pdpa` | boolean | `false` | No | Declare PDPA compliance |

### Tracking

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `tracking.type` | string | `""` | No | `google`, `matomo`, `piwik`, `owa`, `fathom`, `plausible`, `umami`, `simple`, `cloudflare` or `none` |
| `tracking.id` | string | `""` | No | Tracking/Site ID (format depends on type) |
| `tracking.url` | string | `""` | No | Self-hosted analytics URL (required for matomo, piwik, owa, umami) |

### Third-party services

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `third_party.maps.enabled` | boolean | `false` | No | The project's source sets the default |
| `third_party.maps.provider` | string | `openstreetmap` | No | openstreetmap or custom |
| `third_party.maps.tile_url` | string | `"https://tile.openstreetmap.org/{z}/{x}/{y}.png"` | No | Map tile URL template |
| `third_party.maps.attribution` | string | `"© OpenStreetMap contributors"` | No | Map attribution text |
| `third_party.maps.proxy` | boolean | `false` | No | `true`: the server fetches the tiles and no browser contacts the provider |
| `third_party.maps.geocoder_url` | string | `"https://nominatim.openstreetmap.org"` | No | Geocoder URL |

### Branding

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `branding.title` | string | `{app_name}` | No | The application name shown everywhere (brand, page titles, About, email `{app_name}`): the IDEA.md project variable `app_name` (the display name, for example `Jokes API`; `project_name` when `app_name` is absent), never the lowercase slug unless that is the display name; setting the key overrides it |
| `branding.tagline` | string | `""` | No | Short slogan: one string, or a map of language tag to string |
| `branding.description` | string | `""` | No | Longer description for page metadata (meta and OpenGraph description, manifest, `llms.txt`, health); it never replaces the visible About content, which comes from IDEA.md |
| `branding.favicon` | string | `""` | No | https URL, data |
| `branding.logo` | string | `""` | No | https URL, data |
| `branding.content.{name}.format` | string | `md` | No | `md` (default), `html` or `txt`; `header` and `footer` are `html` only. `{name}` is `header`, `about`, `privacy`, `terms` or `footer` ("Page Content") |
| `branding.content.{name}.body` | string | (empty) | No | One string for every language, or a map from language code to string with an optional `default` key (`{ default: ..., fr: ... }`); empty or absent means no entry: the built-in content alone |

### SEO

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `seo.keywords` | list | `[]` | No | Meta keywords (list) |
| `seo.author` | string | `""` | No | Author/organization name |
| `seo.og_image` | string | `""` | No | OpenGraph image URL for social sharing |
| `seo.twitter_handle` | string | `""` | No | Twitter @handle for cards |
| `seo.title_separator` | string | `" - "` | No | Separator between the title and the tagline in <title> |
| `seo.meta_tags` | mapping | `{}` | No | Extra <meta name="..." content="..."> tags |
| `seo.canonical` | string | `""` | No | Absolute https URL that replaces the request origin in canonical and og:url links |
| `seo.noindex` | boolean | `false` | No | true = every page is marked noindex,nofollow (a private instance) |
| `seo.opengraph.enabled` | boolean | `true` | No | false = no og:* tags |
| `seo.opengraph.type` | string | `website` | No | og:type |
| `seo.opengraph.site_name` | string | `""` | No | og:site_name |
| `seo.twitter.enabled` | boolean | `true` | No | false = no twitter:* tags |
| `seo.twitter.card` | string | `summary_large_image` | No | summary or summary_large_image |
| `seo.twitter.creator` | string | `""` | No | @handle of the content creator |
| `seo.verification.google` | string | `""` | No | Google Search Console verification code |
| `seo.verification.bing` | string | `""` | No | Bing Webmaster Tools |
| `seo.verification.yandex` | string | `""` | No | Yandex Webmaster |
| `seo.verification.baidu` | string | `""` | No | Baidu Webmaster |
| `seo.verification.pinterest` | string | `""` | No | Pinterest verification |
| `seo.verification.facebook` | string | `""` | No | Facebook domain verification |
| `seo.verification.custom` | list | `[]` | No | Custom meta tags (see below) |
| `seo.sitemap.max_urls` | number | `50000` | No | Sitemap protocol limit |
| `seo.sitemap.include_images` | boolean | `false` | No | Add <image:image> entries for each page's images (see "Sitemap images") |
| `seo.feed.max_items` | number | `50` | No | Entries per feed |
| `seo.feed.title` | string | `""` | No | Channel/feed title |

### Pages

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `page.contact.enabled` | boolean | `true` | No | Enable the report form (security, abuse, DMCA, privacy) |
| `page.contact.captcha` | string | `simple` | No | Captcha type: `simple`, `recaptcha` or `hcaptcha` |
| `page.contact.captcha_site_key` | string | `""` | No | Provider keys, required only for recaptcha and hcaptcha (ignored for simple) |
| `page.contact.captcha_secret_key` | string | `""` | No | Captcha secret (secret) |
| `page.contact.success_message` | string | `"Thank you for your message. We'll respond soon."` | No | Success message after form submission |
| `page.help.content` | string | `""` | No | Help page content (markdown supported) Project-specific - must be defined per application |
| `page.help.mcp` | string | `""` | No | MCP help section (#project), appended after the base MCP help sections |

### Languages

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `i18n.default_language` | string | `en` | No | Language used when the visitor has no preference |
| `i18n.available_languages` | list | `[en, es, fr, de, it, ar]` | No | Languages offered in the language picker (enabled languages); the shown default is the required minimum, and every extra locale the project embeds and registers is added to it |

### Debug

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `debug.log_queries` | boolean | `true` | No | Log SQL queries in debug mode |
| `debug.log_cache` | boolean | `true` | No | Log cache operations in debug mode |
| `debug.log_bodies` | boolean | `false` | No | Log request and response bodies in debug mode |
| `debug.max_body_log_size` | string | `10KB` | No | Largest body logged |
| `debug.runtime_endpoints` | boolean | `true` | No | Serve runtime endpoints in debug mode |
| `debug.profiling` | boolean | `true` | No | Serve the profiling endpoints (flamegraph, tokio-console) in debug mode |

### Health

| Key | Type | Default | Restart | Meaning |
|---|---|---|---|---|
| `healthz.root.enabled` | boolean | `false` | No | Also mount `/healthz` on the same handler as `/server/healthz` |
