# License

<!-- HAND-WRITTEN: project license, upstream notices, and embedded asset notices -->

## Project license

MIT License

Copyright (c) 2025 casjay <git-admin@casjaysdev.pro>

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## Embedded assets

The GUI embeds unmodified fonts supplied by `epaint_default_fonts` 0.33.3:
Hack, Noto Emoji, Ubuntu, and emoji-icon-font. Their MIT, OFL-1.1, and
Ubuntu-font-1.0 license notices are included below.

The app-rendered terminal and GUI also embed Nerd Fonts v3.5.1 assets
retrieved on 2026-12-28. The exact files, upstream family versions, icon-set
attributions, licenses, and SHA-256 digests are listed in
[`docs/fonts.md`](docs/fonts.md). The upstream OFL and MIT notices are kept in
`assets/fonts/licenses/`; the Ubuntu Font Licence 1.0 notice is preserved at
`assets/licenses/epaint_default_fonts/UFL.txt` and included below. Font Logos
glyphs are absent from the five selected font binaries.

| Embedded file | Upstream and version | Applicable license |
| --- | --- | --- |
| `assets/fonts/SourceCodeProNerdFontMono-Regular.ttf` | Adobe Source Code Pro 2.042 / 1.062, patched as SauceCodePro; Nerd Fonts v3.5.1 | SIL OFL 1.1; Reserved Font Name `Source` |
| `assets/fonts/SpaceMonoNerdFontMono-Regular.ttf` | Google Space Mono 1.003; Nerd Fonts v3.5.1 | SIL OFL 1.1 |
| `assets/fonts/UbuntuMonoNerdFontMono-Regular.ttf` | Ubuntu Mono 0.80; Nerd Fonts v3.5.1 | Ubuntu Font Licence 1.0 |
| `assets/fonts/NotoSansMNerdFontMono-Regular.ttf` | Noto Sans Mono 2.014; Nerd Fonts v3.5.1 | SIL OFL 1.1 |
| `assets/fonts/SymbolsNerdFontMono-Regular.ttf` | Nerd Fonts Symbols Only v3.5.1 | MIT plus each patched icon set's license |

The patched icon glyphs are from Codicons 0.0.45 (Microsoft; CC BY 4.0),
Devicons 2.17.0 (MIT), Hack extra glyphs (MIT), Font Awesome 6.5.1
(Fonticons, Inc.; CC BY 4.0), Font Awesome Extension 0.0.3 (MIT), Material
Design (Apache 2.0), Octicons 18.3.0 (MIT), Seti 0.8.1 (MIT), Pomicons 1.001
(SIL OFL 1.1), Powerline Extra 1.200 (MIT), Powerline Symbols 1.000 (MIT),
IEC Power Symbols (MIT), and Weather Icons 2.0.10 / 1.100 (SIL OFL 1.1).
Their upstream repositories and the exact hashes of every embedded font are
recorded in [`docs/fonts.md`](docs/fonts.md). CC BY 4.0 terms are at
<https://creativecommons.org/licenses/by/4.0/legalcode>; Apache 2.0 terms are
included in the generated third-party license region below. Nerd Fonts' v3.5.1
release README lists the source repositories and versions. Font Logos 1.3.0
is unlicensed and is excluded from these font files.

The web interface embeds `@xterm/xterm` 6.0.0 and `@xterm/addon-fit` 0.11.0
from their npm package archives. Both packages are licensed under MIT. Their
source archives, SHA-512 digests, included files, and file sizes are listed in
`src/server/static/vendor/terminal/VENDOR.md`. The two upstream license files
are preserved there as `LICENSE.xterm` and `LICENSE.addon-fit`.

## Upstream notices

No upstream NOTICE or COPYING files are currently required.

### Vendored browser terminal licenses

The following MIT license text is included by both `@xterm/xterm` and
`@xterm/addon-fit`:

Copyright (c) 2017-2019, The xterm.js authors (https://github.com/xtermjs/xterm.js)
Copyright (c) 2014-2016, SourceLair Private Company (https://www.sourcelair.com)
Copyright (c) 2012-2013, Christopher Jeffrey (https://github.com/chjj/)
Copyright (c) 2019, The xterm.js authors (https://github.com/xtermjs/xterm.js)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.



### Bundled font notices

#### Hack-Regular.txt

The work in the Hack project is Copyright 2018 Source Foundry Authors and licensed under the MIT License

The work in the DejaVu project was committed to the public domain.

Bitstream Vera Sans Mono Copyright 2003 Bitstream Inc. and licensed under the Bitstream Vera License with Reserved Font Names "Bitstream" and "Vera"
MIT License

Copyright (c) 2018 Source Foundry Authors

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
BITSTREAM VERA LICENSE

Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. Bitstream Vera is a trademark of Bitstream, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy of the fonts accompanying this license ("Fonts") and associated documentation files (the "Font Software"), to reproduce and distribute the Font Software, including without limitation the rights to use, copy, merge, publish, distribute, and/or sell copies of the Font Software, and to permit persons to whom the Font Software is furnished to do so, subject to the following conditions:

The above copyright and trademark notices and this permission notice shall be included in all copies of one or more of the Font Software typefaces.

The Font Software may be modified, altered, or added to, and in particular the designs of glyphs or characters in the Fonts may be modified and additional glyphs or characters may be added to the Fonts, only if the fonts are renamed to names not containing either the words "Bitstream" or the word "Vera".

This License becomes null and void to the extent applicable to Fonts or Font Software that has been modified and is distributed under the "Bitstream Vera" names.

The Font Software may be sold as part of a larger software package but no copy of one or more of the Font Software typefaces may be sold by itself.

THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL BITSTREAM OR THE GNOME FOUNDATION BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER DEALINGS IN THE FONT SOFTWARE.

Except as contained in this notice, the names of Gnome, the Gnome Foundation, and Bitstream Inc., shall not be used in advertising or otherwise to promote the sale, use or other dealings in this Font Software without prior written authorization from the Gnome Foundation or Bitstream Inc., respectively. For further information, contact: fonts at gnome dot org.


#### OFL.txt

This Font Software is licensed under the SIL Open Font License,
Version 1.1.

This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL

-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font
creation efforts of academic and linguistic communities, and to
provide a free and open framework in which fonts may be shared and
improved in partnership with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply to
any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software
components as distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to,
deleting, or substituting -- in part or in whole -- any of the
components of the Original Version, by changing formats or by porting
the Font Software to a new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed,
modify, redistribute, and sell modified and unmodified copies of the
Font Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components, in
Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the
corresponding Copyright Holder. This restriction only applies to the
primary font name as presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created using
the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.


#### UFL.txt

-------------------------------
UBUNTU FONT LICENCE Version 1.0
-------------------------------

PREAMBLE
This licence allows the licensed fonts to be used, studied, modified and
redistributed freely. The fonts, including any derivative works, can be
bundled, embedded, and redistributed provided the terms of this licence
are met. The fonts and derivatives, however, cannot be released under
any other licence. The requirement for fonts to remain under this
licence does not require any document created using the fonts or their
derivatives to be published under this licence, as long as the primary
purpose of the document is not to be a vehicle for the distribution of
the fonts.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this licence and clearly marked as such. This may
include source files, build scripts and documentation.

"Original Version" refers to the collection of Font Software components
as received under this licence.

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to
a new environment.

"Copyright Holder(s)" refers to all individuals and companies who have a
copyright ownership of the Font Software.

"Substantially Changed" refers to Modified Versions which can be easily
identified as dissimilar to the Font Software by users of the Font
Software comparing the Original Version with the Modified Version.

To "Propagate" a work means to do anything with it that, without
permission, would make you directly or secondarily liable for
infringement under applicable copyright law, except executing it on a
computer or modifying a private copy. Propagation includes copying,
distribution (with or without modification and with or without charging
a redistribution fee), making available to the public, and in some
countries other activities as well.

PERMISSION & CONDITIONS
This licence does not grant any rights under trademark law and all such
rights are reserved.

Permission is hereby granted, free of charge, to any person obtaining a
copy of the Font Software, to propagate the Font Software, subject to
the below conditions:

1) Each copy of the Font Software must contain the above copyright
notice and this licence. These can be included either as stand-alone
text files, human-readable headers or in the appropriate machine-
readable metadata fields within text or binary files as long as those
fields can be easily viewed by the user.

2) The font name complies with the following:
(a) The Original Version must retain its name, unmodified.
(b) Modified Versions which are Substantially Changed must be renamed to
avoid use of the name of the Original Version or similar names entirely.
(c) Modified Versions which are not Substantially Changed must be
renamed to both (i) retain the name of the Original Version and (ii) add
additional naming elements to distinguish the Modified Version from the
Original Version. The name of such Modified Versions must be the name of
the Original Version, with "derivative X" where X represents the name of
the new work, appended to that name.

3) The name(s) of the Copyright Holder(s) and any contributor to the
Font Software shall not be used to promote, endorse or advertise any
Modified Version, except (i) as required by this licence, (ii) to
acknowledge the contribution(s) of the Copyright Holder(s) or (iii) with
their explicit written permission.

4) The Font Software, modified or unmodified, in part or in whole, must
be distributed entirely under this licence, and must not be distributed
under any other licence. The requirement for fonts to remain under this
licence does not affect any document created using the Font Software,
except any version of the Font Software extracted from a document
created using the Font Software may only be distributed under this
licence.

TERMINATION
This licence becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER
DEALINGS IN THE FONT SOFTWARE.


#### emoji-icon-font-mit-license.txt

MIT License

Copyright (c) 2014 John Slegers

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.


<!-- GENERATED: third-party crate attributions -->
<!-- Generated by cargo-about; Cargo.lock sha256: bb19a5dd27a6293a5b27783264014be062cb02a81a36bef75983fffd6cb86a38 — do not edit by hand -->

# Third-Party Crate Attributions

## Apache License 2.0

- moxcms 0.8.2 — BSD-3-Clause OR Apache-2.0
- pxfm 0.2.3 — BSD-3-Clause OR Apache-2.0
## Apache License 2.0

- gethostname 1.1.0 — Apache-2.0
## Apache License 2.0

- glutin 0.32.3 — Apache-2.0
- glutin_egl_sys 0.7.1 — Apache-2.0
- glutin_glx_sys 0.6.1 — Apache-2.0
- glutin_wgl_sys 0.6.1 — Apache-2.0
## Apache License 2.0

- dpi 0.1.2 — Apache-2.0 AND MIT
- winit 0.30.13 — Apache-2.0
## Apache License 2.0

- ab_glyph 0.2.33 — Apache-2.0
- ab_glyph_rasterizer 0.1.10 — Apache-2.0
- aws-lc-sys 0.48.0 — ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)
- dunce 1.0.5 — CC0-1.0 OR MIT-0 OR Apache-2.0
- gl_generator 0.14.0 — Apache-2.0
- khronos_api 3.1.0 — Apache-2.0
- owned_ttf_parser 0.25.3 — Apache-2.0
- ryu 1.0.23 — Apache-2.0 OR BSL-1.0
- serial2 0.2.41 — BSD-2-Clause OR Apache-2.0
- sync_wrapper 1.0.3 — Apache-2.0
## BSD 3-Clause &quot;New&quot; or &quot;Revised&quot; License

- matchit 0.8.4 — MIT AND BSD-3-Clause
## BSD 3-Clause &quot;New&quot; or &quot;Revised&quot; License

- subtle 2.6.1 — BSD-3-Clause
## BSD 3-Clause &quot;New&quot; or &quot;Revised&quot; License

- aws-lc-sys 0.48.0 — ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)
## Boost Software License 1.0

- error-code 3.4.0 — BSL-1.0
## Boost Software License 1.0

- clipboard-win 5.5.1 — BSL-1.0
## Community Data License Agreement Permissive 2.0

- webpki-roots 1.0.12 — CDLA-Permissive-2.0
## ISC License

- untrusted 0.9.0 — ISC
## ISC License

- libloading 0.8.9 — ISC
## ISC License

- rustls-webpki 0.103.17 — ISC
## ISC License

- aws-lc-rs 1.20.0 — ISC AND (Apache-2.0 OR ISC)
- aws-lc-sys 0.48.0 — ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)
## MIT License

- cfg_aliases 0.1.1 — MIT
- cfg_aliases 0.2.2 — MIT
## MIT License

- instability 0.3.14 — MIT
## MIT License

- atomic-waker 1.1.2 — Apache-2.0 OR MIT
## MIT License

- sqlx-core 0.9.1 — MIT OR Apache-2.0
- sqlx-sqlite 0.9.1 — MIT OR Apache-2.0
- sqlx 0.9.1 — MIT OR Apache-2.0
## MIT License

- sha1 0.10.7 — MIT OR Apache-2.0
## MIT License

- cgl 0.3.2 — MIT  OR  Apache-2.0
- core-foundation-sys 0.8.7 — MIT OR Apache-2.0
- core-foundation 0.9.4 — MIT OR Apache-2.0
- core-graphics-types 0.1.3 — MIT OR Apache-2.0
- core-graphics 0.23.2 — MIT OR Apache-2.0
## MIT License

- form_urlencoded 1.2.3 — MIT OR Apache-2.0
## MIT License

- idna 1.1.0 — MIT OR Apache-2.0
- percent-encoding 2.3.2 — MIT OR Apache-2.0
- url 2.5.9 — MIT OR Apache-2.0
## MIT License

- cc 1.15.0 — MIT OR Apache-2.0
- cfg-if 1.0.5 — MIT OR Apache-2.0
- cmake 0.1.58 — MIT OR Apache-2.0
- find-msvc-tools 0.1.18 — MIT OR Apache-2.0
- jobserver 0.1.36 — MIT OR Apache-2.0
- js-sys 0.3.108 — MIT OR Apache-2.0
- pkg-config 0.3.34 — MIT OR Apache-2.0
- scoped-tls 1.0.1 — MIT OR Apache-2.0
- socket2 0.6.7 — MIT OR Apache-2.0
- wasm-bindgen-futures 0.4.81 — MIT OR Apache-2.0
- wasm-bindgen-macro-support 0.2.131 — MIT OR Apache-2.0
- wasm-bindgen-macro 0.2.131 — MIT OR Apache-2.0
- wasm-bindgen-shared 0.2.131 — MIT OR Apache-2.0
- wasm-bindgen 0.2.131 — MIT OR Apache-2.0
- web-sys 0.3.108 — MIT OR Apache-2.0
## MIT License

- mio 1.2.6 — MIT
## MIT License

- errno 0.3.15 — MIT OR Apache-2.0
## MIT License

- mime 0.3.18 — MIT OR Apache-2.0
## MIT License

- bitflags 1.3.2 — MIT OR Apache-2.0
- bitflags 2.13.2 — MIT OR Apache-2.0
- log 0.4.35 — MIT OR Apache-2.0
- num-traits 0.2.19 — MIT OR Apache-2.0
- regex-automata 0.4.19 — MIT OR Apache-2.0
- regex-syntax 0.8.12 — MIT OR Apache-2.0
## MIT License

- uuid 1.30.0 — Apache-2.0 OR MIT
## MIT License

- libsqlite3-sys 0.40.0 — MIT
## MIT License

- flate2 1.1.11 — MIT OR Apache-2.0
## MIT License

- hyper 1.13.1 — MIT
## MIT License

- unicase 2.10.0 — MIT OR Apache-2.0
## MIT License

- either 1.19.0 — MIT OR Apache-2.0
- itertools 0.14.0 — MIT OR Apache-2.0
## MIT License

- wayland-backend 0.3.17 — MIT
- wayland-client 0.31.15 — MIT
- wayland-cursor 0.31.14 — MIT
- wayland-protocols-experimental 20250721.0.1 — MIT
- wayland-protocols-misc 0.3.12 — MIT
- wayland-protocols-plasma 0.3.12 — MIT
- wayland-protocols-wlr 0.3.12 — MIT
- wayland-protocols 0.32.13 — MIT
- wayland-scanner 0.31.11 — MIT
- wayland-sys 0.31.11 — MIT
## MIT License

- winreg 0.10.1 — MIT
## MIT License

- tempfile 3.27.0 — MIT OR Apache-2.0
## MIT License

- fs2 0.4.3 — MIT OR Apache-2.0
- heck 0.5.0 — MIT OR Apache-2.0
- unicode-segmentation 1.14.0 — MIT OR Apache-2.0
- unicode-width 0.2.3 — MIT OR Apache-2.0
## MIT License

- quick-error 2.0.1 — MIT OR Apache-2.0
## MIT License

- jni-sys 0.3.1 — MIT OR Apache-2.0
- jni-sys 0.4.1 — MIT OR Apache-2.0
## MIT License

- dlib 0.5.3 — MIT
## MIT License

- png 0.18.1 — MIT OR Apache-2.0
## MIT License

- winapi 0.3.9 — MIT OR Apache-2.0
## MIT License

- httparse 1.10.1 — MIT OR Apache-2.0
## MIT License

- futures-channel 0.3.34 — MIT OR Apache-2.0
- futures-core 0.3.34 — MIT OR Apache-2.0
- futures-executor 0.3.34 — MIT OR Apache-2.0
- futures-io 0.3.34 — MIT OR Apache-2.0
- futures-sink 0.3.34 — MIT OR Apache-2.0
- futures-task 0.3.34 — MIT OR Apache-2.0
- futures-util 0.3.34 — MIT OR Apache-2.0
## MIT License

- hashbrown 0.16.1 — MIT OR Apache-2.0
- hashbrown 0.17.2 — MIT OR Apache-2.0
## MIT License

- serde_urlencoded 0.7.1 — MIT OR Apache-2.0
## MIT License

- utf8parse 0.2.2 — Apache-2.0 OR MIT
## MIT License

- rustls 0.23.49 — Apache-2.0 OR ISC OR MIT
## MIT License

- httpdate 1.0.4 — MIT OR Apache-2.0
## MIT License

- lock_api 0.4.14 — MIT OR Apache-2.0
- parking_lot 0.12.5 — MIT OR Apache-2.0
- parking_lot_core 0.9.12 — MIT OR Apache-2.0
- rustc_version 0.4.1 — MIT OR Apache-2.0
## MIT License

- shell-words 1.1.1 — MIT OR Apache-2.0
## MIT License

- indexmap 2.15.0 — Apache-2.0 OR MIT
## MIT License

- equivalent 1.0.3 — Apache-2.0 OR MIT
## MIT License

- scopeguard 1.2.0 — MIT OR Apache-2.0
## MIT License

- sha2 0.11.3 — MIT OR Apache-2.0
## MIT License

- tungstenite 0.29.0 — MIT OR Apache-2.0
## MIT License

- digest 0.10.7 — MIT OR Apache-2.0
## MIT License

- tokio-tungstenite 0.29.0 — MIT
## MIT License

- memoffset 0.9.1 — MIT
## MIT License

- vcpkg 0.2.15 — MIT OR Apache-2.0
## MIT License

- shared_library 0.1.9 — Apache-2.0 OR MIT
## MIT License

- plain 0.2.3 — MIT OR Apache-2.0
## MIT License

- redox_syscall 0.4.1 — MIT
- redox_syscall 0.5.18 — MIT
- redox_syscall 0.9.5 — MIT
## MIT License

- stable_deref_trait 1.2.1 — MIT OR Apache-2.0
## MIT License

- foreign-types-macros 0.2.4 — MIT OR Apache-2.0
- foreign-types-shared 0.3.1 — MIT OR Apache-2.0
- foreign-types 0.5.0 — MIT OR Apache-2.0
## MIT License

- http 1.6.0 — MIT OR Apache-2.0
## MIT License

- signal-hook-mio 0.2.5 — MIT OR Apache-2.0
- signal-hook-registry 1.4.9 — MIT OR Apache-2.0
- signal-hook 0.3.18 — Apache-2.0 OR MIT
## MIT License

- askama 0.14.0 — MIT OR Apache-2.0
- askama_derive 0.14.0 — MIT OR Apache-2.0
- askama_parser 0.14.0 — MIT OR Apache-2.0
## MIT License

- digest 0.11.3 — MIT OR Apache-2.0
## MIT License

- bytes 1.12.2 — MIT
## MIT License

- autocfg 1.5.2 — Apache-2.0 OR MIT
## MIT License

- smithay-clipboard 0.7.3 — MIT
## MIT License

- smallvec 1.16.7 — MIT OR Apache-2.0
## MIT License

- ahash 0.8.17 — MIT OR Apache-2.0
## MIT License

- smithay-client-toolkit 0.19.2 — MIT
- smithay-client-toolkit 0.20.0 — MIT
## MIT License

- calloop 0.13.0 — MIT
- calloop 0.14.5 — MIT
## MIT License

- ttf-parser 0.25.1 — MIT OR Apache-2.0
## MIT License

- block-buffer 0.10.4 — MIT OR Apache-2.0
## MIT License

- block-buffer 0.12.3 — MIT OR Apache-2.0
## MIT License

- getrandom 0.3.4 — MIT OR Apache-2.0
## MIT License

- zeroize 1.9.2 — Apache-2.0 OR MIT
## MIT License

- getrandom 0.4.4 — MIT OR Apache-2.0
## MIT License

- unicode-truncate 2.0.1 — MIT OR Apache-2.0
## MIT License

- slab 0.4.12 — MIT
## MIT License

- futures-intrusive 0.5.0 — MIT OR Apache-2.0
## MIT License

- bumpalo 3.20.4 — MIT OR Apache-2.0
## MIT License

- ppv-lite86 0.2.21 — MIT OR Apache-2.0
## MIT License

- tracing-attributes 0.1.32 — MIT
- tracing-core 0.1.37 — MIT
- tracing 0.1.45 — MIT
## MIT License

- tower-layer 0.3.3 — MIT
- tower-service 0.3.3 — MIT
- tower 0.5.3 — MIT
## MIT License

- axum 0.8.9 — MIT
## MIT License

- tower-http 0.7.1 — MIT
## MIT License

- http-body-util 0.1.5 — MIT
- http-body 1.1.0 — MIT
## MIT License

- downcast-rs 1.2.1 — MIT OR Apache-2.0
## MIT License

- document-features 0.2.12 — MIT OR Apache-2.0
## MIT License

- litrs 1.1.0 — MIT OR Apache-2.0
## MIT License

- memmap2 0.9.12 — MIT OR Apache-2.0
## MIT License

- cpufeatures 0.2.17 — MIT OR Apache-2.0
## MIT License

- const-oid 0.10.3 — Apache-2.0 OR MIT
- cpufeatures 0.3.2 — MIT OR Apache-2.0
## MIT License

- crypto-common 0.1.7 — MIT OR Apache-2.0
## MIT License

- crypto-common 0.2.2 — MIT OR Apache-2.0
## MIT License

- xkeysym 0.2.1 — MIT OR Apache-2.0 OR Zlib
## MIT License

- hybrid-array 0.4.16 — MIT OR Apache-2.0
## MIT License

- rustls-pki-types 1.16.0 — MIT OR Apache-2.0
## MIT License

- calloop-wayland-source 0.3.0 — MIT
- calloop-wayland-source 0.4.2 — MIT
## MIT License

- cursor-icon 1.2.0 — MIT OR Apache-2.0 OR Zlib
- wayland-csd-frame 0.3.0 — MIT
## MIT License

- hyper-util 0.1.22 — MIT
## MIT License

- anstream 1.0.1 — MIT OR Apache-2.0
- anstyle-parse 1.0.1 — MIT OR Apache-2.0
- anstyle-query 1.1.6 — MIT OR Apache-2.0
- anstyle-wincon 3.0.12 — MIT OR Apache-2.0
- anstyle 1.0.15 — MIT OR Apache-2.0
- clap 4.6.10 — MIT OR Apache-2.0
- clap_builder 4.6.10 — MIT OR Apache-2.0
- clap_complete 4.6.12 — MIT OR Apache-2.0
- clap_derive 4.6.9 — MIT OR Apache-2.0
- clap_lex 1.1.2 — MIT OR Apache-2.0
- colorchoice 1.0.6 — MIT OR Apache-2.0
- is_terminal_polyfill 1.70.2 — MIT OR Apache-2.0
- once_cell_polyfill 1.70.2 — MIT OR Apache-2.0
- toml_datetime 1.1.3+spec-1.1.0 — MIT OR Apache-2.0
- toml_edit 0.25.22+spec-1.1.0 — MIT OR Apache-2.0
- toml_parser 1.1.7+spec-1.1.0 — MIT OR Apache-2.0
## MIT License

- libc 0.2.192 — MIT OR Apache-2.0
## MIT License

- idna_adapter 1.2.2 — Apache-2.0 OR MIT
## MIT License

- synstructure 0.14.0 — MIT
## MIT License

- rand 0.9.5 — MIT OR Apache-2.0
- rand_chacha 0.9.0 — MIT OR Apache-2.0
- rand_core 0.9.5 — MIT OR Apache-2.0
## MIT License

- nohash-hasher 0.2.0 — Apache-2.0 OR MIT
## MIT License

- as-raw-xcb-connection 1.0.1 — MIT OR Apache-2.0
## MIT License

- x11rb-protocol 0.13.2 — MIT OR Apache-2.0
- x11rb 0.13.2 — MIT OR Apache-2.0
## MIT License

- axum-macros 0.5.1 — MIT
## MIT License

- zerocopy-derive 0.8.66 — BSD-2-Clause OR Apache-2.0 OR MIT
- zerocopy 0.8.66 — BSD-2-Clause OR Apache-2.0 OR MIT
## MIT License

- utf8_iter 1.1.0 — Apache-2.0 OR MIT
- utf_types 1.0.0 — Apache-2.0 OR MIT
## MIT License

- wayland-protocols 0.32.13 — MIT
## MIT License

- fax 0.2.7 — MIT
## MIT License

- glutin-winit 0.5.0 — MIT
## MIT License

- casmux 0.1.0 — MIT
- epaint_default_fonts 0.33.3 — (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0
## MIT License

- lru 0.18.5 — MIT
## MIT License

- atoi 2.0.0 — MIT
## MIT License

- static_assertions 1.1.0 — MIT OR Apache-2.0
## MIT License

- darling 0.24.1 — MIT
- darling_core 0.24.1 — MIT
- darling_macro 0.24.1 — MIT
## MIT License

- crc 3.4.0 — MIT OR Apache-2.0
## MIT License

- tiff 0.11.3 — MIT
## MIT License

- crc32fast 1.5.6 — MIT OR Apache-2.0
## MIT License

- filedescriptor 0.8.3 — MIT
- portable-pty 0.9.0 — MIT
## MIT License

- crc-catalog 2.5.0 — MIT OR Apache-2.0
## MIT License

- bytemuck 1.25.2 — Zlib OR Apache-2.0 OR MIT
- bytemuck_derive 1.12.1 — Zlib OR Apache-2.0 OR MIT
## MIT License

- raw-window-handle 0.6.2 — MIT OR Apache-2.0 OR Zlib
## MIT License

- strum 0.28.0 — MIT
- strum_macros 0.28.0 — MIT
## MIT License

- tokio-macros 2.7.2 — MIT
## MIT License

- axum-core 0.5.6 — MIT
## MIT License

- cfg_aliases 0.1.1 — MIT
- cfg_aliases 0.2.2 — MIT
## MIT License

- xcursor 0.3.12 — MIT
## MIT License

- tui-input 0.15.6 — MIT
## MIT License

- http-range-header 0.4.2 — MIT
## MIT License

- compact_str 0.9.1 — MIT
## MIT License

- castaway 0.2.4 — MIT
## MIT License

- matchit 0.8.4 — MIT AND BSD-3-Clause
## MIT License

- arboard 3.7.0 — MIT OR Apache-2.0
## MIT License

- libredox 0.1.25 — MIT
## MIT License

- web-time 1.1.0 — MIT OR Apache-2.0
## MIT License

- line-clipping 0.3.9 — MIT OR Apache-2.0
## MIT License

- convert_case 0.10.0 — MIT
## MIT License

- block2 0.5.1 — MIT
- dispatch2 0.3.1 — Zlib OR Apache-2.0 OR MIT
- dispatch 0.2.0 — MIT
- dpi 0.1.2 — Apache-2.0 AND MIT
- ecolor 0.33.3 — MIT OR Apache-2.0
- eframe 0.33.3 — MIT OR Apache-2.0
- egui-winit 0.33.3 — MIT OR Apache-2.0
- egui 0.33.3 — MIT OR Apache-2.0
- egui_glow 0.33.3 — MIT OR Apache-2.0
- emath 0.33.3 — MIT OR Apache-2.0
- epaint 0.33.3 — MIT OR Apache-2.0
- jni-macros 0.22.5 — MIT OR Apache-2.0
- jni-sys-macros 0.4.1 — MIT OR Apache-2.0
- jni 0.22.5 — MIT OR Apache-2.0
- ndk-context 0.1.1 — MIT OR Apache-2.0
- ndk-sys 0.6.0+11769913 — MIT OR Apache-2.0
- ndk 0.9.0 — MIT OR Apache-2.0
- objc-sys 0.3.5 — MIT
- objc2-app-kit 0.2.2 — MIT
- objc2-app-kit 0.3.2 — Zlib OR Apache-2.0 OR MIT
- objc2-core-foundation 0.3.2 — Zlib OR Apache-2.0 OR MIT
- objc2-core-graphics 0.3.2 — Zlib OR Apache-2.0 OR MIT
- objc2-encode 4.1.0 — MIT
- objc2-foundation 0.2.2 — MIT
- objc2-foundation 0.3.2 — MIT
- objc2-ui-kit 0.2.2 — MIT
- objc2 0.5.3 — MIT
- objc2 0.6.5 — MIT
- profiling 1.0.18 — MIT OR Apache-2.0
- r-efi 5.3.0 — MIT OR Apache-2.0 OR LGPL-2.1-or-later
- r-efi 7.2.0 — MIT OR Apache-2.0 OR LGPL-2.1-or-later
- winapi-i686-pc-windows-gnu 0.4.0 — MIT OR Apache-2.0
- winapi-x86_64-pc-windows-gnu 0.4.0 — MIT OR Apache-2.0
- windows-link 0.100.0 — MIT OR Apache-2.0
- windows-link 0.101.0 — MIT OR Apache-2.0
- windows-link 0.2.1 — MIT OR Apache-2.0
- windows-sys 0.101.0 — MIT OR Apache-2.0
- windows-sys 0.52.0 — MIT OR Apache-2.0
- windows-sys 0.59.0 — MIT OR Apache-2.0
- windows-sys 0.61.2 — MIT OR Apache-2.0
- windows-targets 0.52.6 — MIT OR Apache-2.0
- windows_aarch64_gnullvm 0.52.6 — MIT OR Apache-2.0
- windows_aarch64_msvc 0.52.6 — MIT OR Apache-2.0
- windows_i686_gnu 0.52.6 — MIT OR Apache-2.0
- windows_i686_gnullvm 0.52.6 — MIT OR Apache-2.0
- windows_i686_msvc 0.52.6 — MIT OR Apache-2.0
- windows_x86_64_gnu 0.52.6 — MIT OR Apache-2.0
- windows_x86_64_gnullvm 0.52.6 — MIT OR Apache-2.0
- windows_x86_64_msvc 0.52.6 — MIT OR Apache-2.0
## MIT License

- casmux 0.1.0 — MIT
## MIT License

- casmux 0.1.0 — MIT
- casmux 0.1.0 — MIT
## MIT License

- tokio-stream 0.1.19 — MIT
- tokio-util 0.7.20 — MIT
- tokio 1.55.0 — MIT
## MIT License

- simd-adler32 0.3.10 — MIT
## MIT License

- zune-core 0.5.6 — MIT OR Apache-2.0 OR Zlib
- zune-jpeg 0.5.19 — MIT OR Apache-2.0 OR Zlib
## MIT License

- miniz_oxide 0.8.9 — MIT OR Zlib OR Apache-2.0
- miniz_oxide 0.9.1 — MIT OR Zlib OR Apache-2.0
## MIT License

- miniz_oxide 0.8.9 — MIT OR Zlib OR Apache-2.0
- miniz_oxide 0.9.1 — MIT OR Zlib OR Apache-2.0
## MIT License

- fdeflate 0.3.7 — MIT OR Apache-2.0
- image 0.25.10 — MIT OR Apache-2.0
## MIT License

- simdutf8 0.1.5 — MIT OR Apache-2.0
## MIT License

- android-activity 0.6.2 — MIT OR Apache-2.0
- half 2.7.1 — MIT OR Apache-2.0
- ident_case 1.0.1 — MIT OR Apache-2.0
## MIT License

- crossterm 0.29.0 — MIT
- crossterm_winapi 0.9.1 — MIT
## MIT License

- wayland-protocols-plasma 0.3.12 — MIT
## MIT License

- flume 0.12.0 — Apache-2.0 OR MIT
- rustc-hash 2.1.5 — Apache-2.0 OR MIT
## MIT License

- adler2 2.0.1 — 0BSD OR MIT OR Apache-2.0
- anyhow 1.0.105 — MIT OR Apache-2.0
- async-trait 0.1.95 — MIT OR Apache-2.0
- atomic-waker 1.1.2 — Apache-2.0 OR MIT
- basic-toml 0.1.10 — MIT OR Apache-2.0
- concurrent-queue 2.5.0 — Apache-2.0 OR MIT
- displaydoc 0.2.7 — MIT OR Apache-2.0
- dtoa 1.0.11 — MIT OR Apache-2.0
- event-listener 5.4.2 — Apache-2.0 OR MIT
- fastrand 2.5.0 — Apache-2.0 OR MIT
- hermit-abi 0.5.3 — MIT OR Apache-2.0
- indoc 2.0.9 — MIT OR Apache-2.0
- itoa 1.0.19 — MIT OR Apache-2.0
- lazy_static 1.5.1 — MIT OR Apache-2.0
- linux-raw-sys 0.12.1 — Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- linux-raw-sys 0.4.15 — Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- num_enum 0.7.6 — BSD-3-Clause OR MIT OR Apache-2.0
- num_enum_derive 0.7.6 — BSD-3-Clause OR MIT OR Apache-2.0
- once_cell 1.21.4 — MIT OR Apache-2.0
- parking 2.2.1 — Apache-2.0 OR MIT
- pin-project-internal 1.2.0 — Apache-2.0 OR MIT
- pin-project-lite 0.2.19 — Apache-2.0 OR MIT
- pin-project 1.2.0 — Apache-2.0 OR MIT
- polling 3.12.0 — Apache-2.0 OR MIT
- proc-macro-crate 3.5.0 — MIT OR Apache-2.0
- proc-macro2 1.0.107 — MIT OR Apache-2.0
- quote 1.0.47 — MIT OR Apache-2.0
- rustix 0.38.44 — Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- rustix 1.1.7 — Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- rustversion 1.0.23 — MIT OR Apache-2.0
- semver 1.0.28 — MIT OR Apache-2.0
- serde 1.0.230 — MIT OR Apache-2.0
- serde_core 1.0.230 — MIT OR Apache-2.0
- serde_derive 1.0.230 — MIT OR Apache-2.0
- serde_json 1.0.157 — MIT OR Apache-2.0
- serde_path_to_error 0.1.20 — MIT OR Apache-2.0
- serde_yaml 0.9.34+deprecated — MIT OR Apache-2.0
- simd_cesu8 1.2.1 — Apache-2.0 OR MIT
- smol_str 0.2.2 — MIT OR Apache-2.0
- syn 2.0.119 — MIT OR Apache-2.0
- syn 3.0.10 — MIT OR Apache-2.0
- thiserror-impl 1.0.69 — MIT OR Apache-2.0
- thiserror-impl 2.0.24 — MIT OR Apache-2.0
- thiserror 1.0.69 — MIT OR Apache-2.0
- thiserror 2.0.24 — MIT OR Apache-2.0
- unicode-ident 1.0.27 — (MIT OR Apache-2.0) AND Unicode-3.0
- unsafe-libyaml 0.2.11 — MIT
- wasi 0.11.1+wasi-snapshot-preview1 — Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- wasip2 1.0.4+wasi-0.2.12 — Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- wit-bindgen 0.57.1 — Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- x11-dl 2.21.0 — MIT
- zmij 1.0.23 — MIT
## MIT License

- glow 0.16.0 — MIT OR Apache-2.0 OR Zlib
## MIT License

- allocator-api2 0.2.22 — MIT OR Apache-2.0
## MIT License

- winnow 0.7.15 — MIT
- winnow 1.0.5 — MIT
## MIT License

- siphasher 1.0.6 — MIT OR Apache-2.0
## MIT License

- android_system_properties 0.1.7 — MIT OR Apache-2.0
## MIT License

- spin 0.9.9 — MIT
## MIT License

- tracing-core 0.1.37 — MIT
## MIT License

- typenum 1.20.1 — MIT OR Apache-2.0
## MIT License

- xml-rs 0.8.29 — MIT
## MIT License

- phf 0.13.1 — MIT
- phf_generator 0.13.1 — MIT
- phf_macros 0.13.1 — MIT
- phf_shared 0.13.1 — MIT
## MIT License

- base64 0.22.1 — MIT OR Apache-2.0
## MIT License

- aho-corasick 1.1.5 — Unlicense OR MIT
- byteorder-lite 0.1.0 — Unlicense OR MIT
- globset 0.4.22 — Unlicense OR MIT
- memchr 2.8.4 — Unlicense OR MIT
- walkdir 2.5.1 — Unlicense OR MIT
## MIT License

- nix 0.28.0 — MIT
## MIT License

- strsim 0.11.1 — MIT
## MIT License

- shlex 2.0.1 — MIT OR Apache-2.0
## MIT License

- orbclient 0.3.55 — MIT
## MIT License

- data-encoding 2.11.1 — MIT
## MIT License

- aws-lc-sys 0.48.0 — ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)
## MIT License

- webbrowser 1.2.8 — MIT OR Apache-2.0
## MIT License

- kasuari 0.4.13 — MIT OR Apache-2.0
## MIT License

- derive_more-impl 2.1.1 — MIT
- derive_more 2.1.1 — MIT
## MIT License

- ratatui-core 0.1.2 — MIT
- ratatui-crossterm 0.1.2 — MIT
- ratatui-widgets 0.3.2 — MIT
- ratatui 0.30.2 — MIT
## MIT License

- same-file 1.0.6 — Unlicense OR MIT
- winapi-util 0.1.11 — Unlicense OR MIT
## MIT License

- rust-embed-impl 8.14.0 — MIT
- rust-embed-utils 8.14.0 — MIT
- rust-embed 8.14.0 — MIT
## MIT License

- async-compression 0.4.55 — MIT OR Apache-2.0
- compression-codecs 0.4.50 — MIT OR Apache-2.0
- compression-core 0.4.34 — MIT OR Apache-2.0
## MIT License

- bstr 1.14.0 — MIT OR Apache-2.0
## MIT License

- crossbeam-queue 0.3.14 — MIT OR Apache-2.0
- crossbeam-utils 0.8.23 — MIT OR Apache-2.0
## MIT License

- xkbcommon-dl 0.4.2 — MIT
## MIT License

- weezl 0.1.12 — MIT OR Apache-2.0
## MIT License

- crunchy 0.2.4 — MIT
## MIT License

- version_check 0.9.5 — MIT OR Apache-2.0
## MIT License

- mime_guess 2.0.5 — MIT
## MIT License

- generic-array 0.14.7 — MIT
## MIT License

- quick-xml 0.41.0 — MIT
## MIT License

- hashlink 0.11.1 — MIT OR Apache-2.0
## Mozilla Public License 2.0

- dtoa-short 0.3.5 — MPL-2.0
## Mozilla Public License 2.0

- cssparser-macros 0.7.1 — MPL-2.0
- cssparser 0.37.0 — MPL-2.0
## SIL Open Font License 1.1

- epaint_default_fonts 0.33.3 — (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0
## Ubuntu Font Licence v1.0

- epaint_default_fonts 0.33.3 — (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0
## Unicode License v3

- unicode-ident 1.0.27 — (MIT OR Apache-2.0) AND Unicode-3.0
## Unicode License v3

- icu_collections 2.4.0 — Unicode-3.0
- icu_locale_core 2.4.0 — Unicode-3.0
- icu_normalizer 2.4.0 — Unicode-3.0
- icu_normalizer_data 2.4.0 — Unicode-3.0
- icu_properties 2.4.0 — Unicode-3.0
- icu_properties_data 2.4.0 — Unicode-3.0
- icu_provider 2.4.0 — Unicode-3.0
- litemap 0.8.3 — Unicode-3.0
- potential_utf 0.1.6 — Unicode-3.0
- tinystr 0.8.5 — Unicode-3.0
- writeable 0.6.4 — Unicode-3.0
- yoke-derive 0.8.4 — Unicode-3.0
- yoke 0.8.4 — Unicode-3.0
- zerofrom-derive 0.1.8 — Unicode-3.0
- zerofrom 0.1.8 — Unicode-3.0
- zerotrie 0.2.5 — Unicode-3.0
- zerovec-derive 0.11.7 — Unicode-3.0
- zerovec 0.11.9 — Unicode-3.0
## zlib License

- slotmap 1.1.1 — Zlib
## zlib License

- foldhash 0.2.0 — Zlib
