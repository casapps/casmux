# Installation

## Build from source

The project has no published release binary. Build with Docker and Make from
the repository root:

```bash
git clone https://github.com/casapps/casmux.git
cd casmux
make build
```

`make build` builds the default debug binary and the supported target matrix.
The outputs and Rust caches are stored outside the checkout under
`${TMPDIR:-$HOME/.local/tmp}/casapps/casmux/rust/`. See the
[development guide](development.md) for the Docker toolchain and verification
targets.

For release-mode artifacts, run:

```bash
make release
```

Release binaries, checksums, and the source archive are placed in the
project-scoped temporary directory under `rust/release/`. The build target
list is declared in the [Makefile](https://github.com/casapps/casmux/blob/main/Makefile).

## Docker image

`make docker` builds and health-checks the current-platform image locally; it
does not publish it. The repository's Compose file uses the same `latest` tag
and mounts `./volumes/config` and `./volumes/data` for persistent configuration
and data. The example listener is bound to the Docker bridge gateway at
`172.17.0.1:64580`; change `PORT` if that host port is occupied.

```bash
make docker
docker compose -f docker/docker-compose.yml up -d
```

Check the container logs and health status with the Docker commands used by
your platform. Stop the service with `docker compose -f
docker/docker-compose.yml down`; the bind-mounted configuration and data
remain in the repository's `docker/volumes/` directory.

## Server service

The binary includes user and system service management on supported platforms.
At the target machine, install and start a per-user service with:

```bash
casmux --server user --service --install
```

For a system service, run the same command with `--server system` and the
privileges required by that platform. Service actions include `start`, `stop`,
`restart`, `reload`, `--disable`, and `--uninstall`:

```bash
casmux --server user --service start
casmux --server user --service --disable
```

System-service installation changes the target machine's service and account
configuration. It is an operator action and is not part of the repository
build or test workflow.

## Configuration

The client and server use separate configuration files and data directories.
See [Configuration](configuration.md) for server files, precedence, and
settings, and the [CLI reference](cli.md) for client preferences.
