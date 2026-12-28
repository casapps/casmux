# Bundled fonts and attribution

casmux embeds the five Nerd Fonts v3.5.1 files listed below for native GUI
text and app-rendered terminal content. The files were downloaded from the
official [Nerd Fonts v3.5.1 release](https://github.com/ryanoasis/nerd-fonts/releases/tag/v3.5.1)
on 2026-12-28. The Nerd Fonts release archives and their font license files
are available from the upstream project. SHA-256 values identify the exact
files embedded by this source tree.

| Embedded asset | Upstream family and version | Upstream source | License | SHA-256 |
| --- | --- | --- | --- | --- |
| `assets/fonts/SourceCodeProNerdFontMono-Regular.ttf` | Source Code Pro 2.042 / 1.062, patched as SauceCodePro | [Adobe Source Code Pro](https://github.com/adobe-fonts/source-code-pro) | SIL OFL 1.1; reserved font name `Source` | `cbfe6a91123b9d78a1b593cb2efa10a806a704490e3cea6b894078b86d67c0b1` |
| `assets/fonts/SpaceMonoNerdFontMono-Regular.ttf` | Space Mono 1.003 | [Google Fonts: Space Mono](https://fonts.google.com/specimen/Space+Mono) | SIL OFL 1.1 | `193a8f8864bb1ca515ce86018e547ce2b3ac7d66a868f3afe425c002a9dec1de` |
| `assets/fonts/UbuntuMonoNerdFontMono-Regular.ttf` | Ubuntu Mono 0.80 | [Ubuntu Font Family](https://font.ubuntu.com/) | Ubuntu Font Licence 1.0 | `6ac1e06816ef535f4d28f564a855032783784731ff8c7c8ec62955a08bb83932` |
| `assets/fonts/NotoSansMNerdFontMono-Regular.ttf` | Noto Sans Mono 2.014 | [Google Fonts: Noto](https://fonts.google.com/noto) | SIL OFL 1.1 | `93066c7f2bd7b31807b6eb47f8e9b432a4f23b359c605328b5a3919d3dccc448` |
| `assets/fonts/SymbolsNerdFontMono-Regular.ttf` | Nerd Fonts Symbols Only v3.5.1 | [Nerd Fonts](https://github.com/ryanoasis/nerd-fonts) | MIT for the Symbols Only font; icon glyphs retain their source licenses | `fe471e538392f51910faab985fa8e192a39dd3426125edd15b71b3680df0e749` |

The patched glyph sets in the embedded font files retain their respective
licenses and attributions:

| Glyph set and version | Upstream source | License |
| --- | --- | --- |
| Codicons 0.0.45 | [Microsoft VS Code Codicons](https://github.com/microsoft/vscode-codicons) | CC BY 4.0 |
| Devicons 2.17.0 | [Devicon](https://github.com/devicons/devicon) | MIT |
| Hack extra glyphs | [Hack](https://github.com/source-foundry/Hack) | MIT |
| Font Awesome 6.5.1 | [Font Awesome](https://github.com/FortAwesome/Font-Awesome) | CC BY 4.0 |
| Font Awesome Extension 0.0.3 | [Font Awesome Extension](https://github.com/AndreLZGava/font-awesome-extension) | MIT |
| Material Design, 2022-10-06 | [Material Design Icons](https://github.com/Templarian/MaterialDesign-Font) | Apache 2.0 |
| Octicons 18.3.0 | [Primer Octicons](https://github.com/primer/octicons) | MIT |
| Seti 0.8.1 | [Seti UI](https://github.com/jesseweed/seti-ui) | MIT |
| Pomicons 1.001 | [Pomicons](https://github.com/gabrielelana/pomicons) | SIL OFL 1.1 |
| Powerline Extra 1.200 | [Powerline Extra Symbols](https://github.com/ryanoasis/powerline-extra-symbols) | MIT |
| Powerline Symbols 1.000 | [Powerline](https://github.com/powerline/powerline) | MIT |
| IEC Power Symbols, 2015-02 | [Unicode Power Symbols](https://github.com/jloughry/Unicode) | MIT |
| Weather Icons 2.0.10 / 1.100 | [Weather Icons](https://github.com/erikflowers/weather-icons) | SIL OFL 1.1 |

The [Nerd Fonts release README](../assets/fonts/licenses/nerd-fonts-release-README.md)
is preserved with the source tree. Font Logos 1.3.0 is unlicensed and is not
included: the selected binaries were checked for its codepoint range, which is
absent.

The applicable license texts are preserved in
[`assets/fonts/licenses`](../assets/fonts/licenses/). Ubuntu Mono uses the
Ubuntu Font Licence text already preserved at
[`assets/licenses/epaint_default_fonts/UFL.txt`](../assets/licenses/epaint_default_fonts/UFL.txt).
The complete SIL OFL 1.1 and Ubuntu Font Licence 1.0 texts are also present in
[`LICENSE.md`](../LICENSE.md). Each embedded file is distributed under its
own applicable upstream license; the project license does not replace those
terms.
