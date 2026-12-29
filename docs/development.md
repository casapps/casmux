# Development guide

## Prerequisites

- Git
- Make
- Docker Engine with Buildx

Rust tooling runs in `casjaysdev/rust:latest` through the repository Makefile;
there is no host-Cargo workflow. Test and build output, including Cargo's
target directory, is stored in the project-scoped temporary directory outside
the checkout.

## Build

From the repository root:

```bash
make build
make release
```

`make build` builds debug binaries and `make release` builds release artifacts,
checksums, and a source archive for the Makefile's target matrix. `make docker`
builds and health-checks the current-platform runtime image locally; it does
not publish the image.

## Verification

The repository test target runs its Rust and static checks in the configured
Docker toolchain:

```bash
make test
```

This runs formatting, Clippy, dependency and license-policy checks, license
attribution drift comparison, the workspace tests and coverage gate, build and
documentation generation, then CLI help/version/list smoke checks. Shell test
scripts are linted when present. Browser E2E and database-driver compatibility
tests are manual acceptance checks and are not part of `make test`.

Run the browser suite on demand before a release or after major frontend work:

```bash
./tests/e2e.sh
```

It starts a disposable Chromium WebDriver sidecar and runs the SSR,
JavaScript-disabled, and full-browser tiers in Docker. Browser artifacts and
temporary server data stay under the project-scoped temporary directory.
`./tests/incus.sh` separately runs the full server service lifecycle under
systemd and OpenRC containers.

The docs site can be built with the files in `docs/requirements.txt` and
`mkdocs.yml`. Build it in a Python container with output outside the checkout:

```bash
PROJECT_TMP_DIR="${TMPDIR:-$HOME/.local/tmp}/casapps/casmux"
mkdir -p "$PROJECT_TMP_DIR/docs-site"
docker run --rm \
  -v "$PWD":/work:ro \
  -v "$PROJECT_TMP_DIR/docs-site":/site \
  -w /work \
  python:3.12-slim \
  sh -ec 'python -m pip install --no-cache-dir -r docs/requirements.txt && python -m mkdocs build --site-dir /site'
```

The generated site is under the project-scoped temporary directory.

## GUI smoke checks

The GUI uses the Rust `gui` feature. Run the GUI inside the Rust toolchain
container and forward the display connection from the host. These commands
use the project temporary directory for Cargo artifacts.

### X11 or XWayland

Grant the local container user access to the current display, then revoke it
after the smoke check:

```bash
XAUTHORITY_FILE=${XAUTHORITY:-$HOME/.Xauthority}
if [ ! -r "$XAUTHORITY_FILE" ]; then
  printf '%s\n' 'No readable X11 authority file; set XAUTHORITY and retry.' >&2
  exit 1
fi
xhost +SI:localuser:$(id -un)
trap 'xhost -SI:localuser:$(id -un)' EXIT
PROJECT_TMP_DIR="${TMPDIR:-$HOME/.local/tmp}/casapps/casmux"
mkdir -p "$PROJECT_TMP_DIR/rust/target"
docker run --rm \
  --user "$(id -u):$(id -g)" \
  -e DISPLAY="$DISPLAY" \
  -e XAUTHORITY=/tmp/.docker.xauth \
  -v /tmp/.X11-unix:/tmp/.X11-unix:rw \
  -v "$XAUTHORITY_FILE":/tmp/.docker.xauth:ro \
  -v /dev/dri:/dev/dri \
  -v "$PWD":/work \
  -v "$PROJECT_TMP_DIR/rust/target":/target \
  -e CARGO_TARGET_DIR=/target \
  -w /work \
  casjaysdev/rust:latest cargo run --features gui
```

### Wayland

Run this from a Wayland session with `WAYLAND_DISPLAY` and
`XDG_RUNTIME_DIR` set:

```bash
PROJECT_TMP_DIR="${TMPDIR:-$HOME/.local/tmp}/casapps/casmux"
mkdir -p "$PROJECT_TMP_DIR/rust/target"
docker run --rm \
  --user "$(id -u):$(id -g)" \
  -e WAYLAND_DISPLAY="$WAYLAND_DISPLAY" \
  -e XDG_RUNTIME_DIR=/tmp/xdg \
  -e QT_QPA_PLATFORM=wayland \
  -e GDK_BACKEND=wayland \
  -v "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY":"/tmp/xdg/$WAYLAND_DISPLAY" \
  -v /dev/dri:/dev/dri \
  -v "$PWD":/work \
  -v "$PROJECT_TMP_DIR/rust/target":/target \
  -e CARGO_TARGET_DIR=/target \
  -w /work \
  casjaysdev/rust:latest cargo run --features gui
```

Both checks must use a real host display. X11 access is granted only to the
local container user and is revoked after the X11 session. Do not use an
unscoped `xhost +` grant.

## Contributing

Read the current `AI.md`, `IDEA.md`, and `SPEC.md` before changing behavior.
Update the CLI, server, and user documentation with observable interface
changes. Add a focused test for each new behavior and keep generated build
output outside the repository.

## Code style

Use `cargo fmt` and Clippy through the Docker-based Makefile workflow. Keep
Rust tests with their modules and integration tests under `tests/`.
