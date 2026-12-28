# Vendored terminal emulator

This directory contains the browser terminal runtime served by `/` from
`src/server/templates/pages/home.html`. The assets are embedded in the
application and do not require a CDN or a network request at page load.

| Package | Version | Source archive | License | Archive SHA-512 SRI |
|---|---:|---|---|---|
| `@xterm/xterm` | `6.0.0` | `https://registry.npmjs.org/@xterm/xterm/-/xterm-6.0.0.tgz` | MIT | `sha512-TQwDdQGtwwDt+2cgKDLn0IRaSxYu1tSUjgKarSDkUM0ZNiSRXFpjxEsvc/Zgc5kq5omJ+V0a8/kIM2WD3sMOYg==` |
| `@xterm/addon-fit` | `0.11.0` | `https://registry.npmjs.org/@xterm/addon-fit/-/addon-fit-0.11.0.tgz` | MIT | `sha512-jYcgT6xtVYhnhgxh3QgYDnnNMYTcf8ElbxxFzX0IZo+vabQqSPAjC3c1wJrKB5E19VwQei89QCiZZP86DCPF7g==` |

| Served file | Upstream archive path | Size |
|---|---|---:|
| `xterm.js` | `@xterm/xterm/package/lib/xterm.js` | 488,663 bytes |
| `xterm.css` | `@xterm/xterm/package/css/xterm.css` | 7,112 bytes |
| `addon-fit.js` | `@xterm/addon-fit/package/lib/addon-fit.js` | 1,521 bytes |
| `LICENSE.xterm` | `@xterm/xterm/package/LICENSE` | 1,261 bytes |
| `LICENSE.addon-fit` | `@xterm/addon-fit/package/LICENSE` | 1,103 bytes |

## Included files

- `xterm.js` is the xterm browser bundle, including its screen-reader mode.
- `xterm.css` is the matching xterm stylesheet.
- `addon-fit.js` provides terminal fitting and resize support.
- `LICENSE.xterm` and `LICENSE.addon-fit` contain the respective upstream MIT
  license texts.

The archives were downloaded from the npm registry and the files above were
copied from the package paths listed in the file table. Optional addons
for clipboard access and clickable links are not included.
