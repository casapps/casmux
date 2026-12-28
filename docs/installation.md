# Installation

casmux has no published release, installer or supported runtime image yet.
Builds currently run through the repository's Docker toolchain.

## Build from source

Install Docker and Make, clone the repository, and build from its root:

```bash
git clone https://github.com/casapps/casmux.git
cd casmux
make build
```

The Makefile places outputs and Rust build data in a project-scoped temporary
directory outside the checkout. See [Development](development.md) for the
toolchain details.

## Binary

There is no release binary to download yet. `make build` creates binaries for
the target list in the Makefile; the output directory is under the configured
project temporary root, not `./target` or `./binaries`.

## Docker runtime

The repository contains runtime image scaffolding. The current per-user HTTP
server can be started from a built binary with `casmux --server user`, but the
image does not yet provide the complete authenticated terminal application.

## System service

System service installation is not implemented. Do not configure a systemd
unit for casmux based on the current scaffold.

## Configuration

See [Configuration](configuration.md) for the current config file paths and
settings.
