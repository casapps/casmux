# E2E accessibility asset

`axe.min.js` is the minified browser accessibility engine from the official
`axe-core` npm package, version 4.14.1. The package tarball came from
`https://registry.npmjs.org/axe-core/-/axe-core-4.14.1.tgz` and its SHA-512
SRI value was verified as
`sha512-FHfa+lmNjQZfJz1q8wKqIDwC6DExcHt/pkjNQb09a3NPjCKg2rhu5qb2S4r76ASyFNNtuFooJpZe37OgudVGtQ==`.

The upstream package is licensed under MPL-2.0; its license text is included
in `LICENSE.axe-core.txt`. The test suite injects this pinned file into its
local browser session and makes no external request for axe-core.
