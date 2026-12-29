# Translating

## Source and supported locales

`src/common/i18n/locales/en.json` is the source for translation keys, values,
and key order. Translators edit a target locale file and never edit `en.json`.
The application currently ships six complete locales:

| Code | Language | Native name | Direction |
|---|---|---|---|
| `en` | English | English | LTR |
| `es` | Spanish | Español | LTR |
| `fr` | French | Français | LTR |
| `de` | German | Deutsch | LTR |
| `it` | Italian | Italiano | LTR |
| `ar` | Arabic | العربية | RTL |

The locale registry and files are the source of the supported set. Keep the
language count in the README equal to the number of locale JSON files.

## Translation workflow

AI drafts translations for languages it can translate reliably, and human
translators refine them. A human may also make or correct a translation
directly. Open a pull request with one existing locale file; for a new
language, include its locale file and the registry/configuration changes from
the new-language checklist in AI.md PART 26. The maintainer updates the README
language list and the human translator credits when the change is merged.

## Editing rules

- Use UTF-8 JSON, two-space indentation, no comments, and no trailing commas.
- Keep every English key and its order. Translate values only; do not omit
  entries.
- Preserve every placeholder exactly, including its braces and name. A
  placeholder may move to fit the sentence in the target language.
- Include every CLDR plural category required by the language. Keep each value
  a complete phrase instead of relying on string fragments.
- Use one consistent, neutral register. Follow the language's punctuation,
  quotation, and typography rules.
- Keep product and brand names, protocol and technology terms, code, file
  names, configuration keys, URLs, and literal user-entered values unchanged.
- Do not copy machine-translated catalogues or other third-party translation
  content into the project. Project translations are maintained as project
  work; outside translation material requires provenance and a license review.

## Glossary

Reuse these terms consistently. `token` is a technical term and stays
`token` in every locale.

| English concept | German | Spanish | French | Italian | Arabic |
|---|---|---|---|---|---|
| workspace | Arbeitsbereich | espacio de trabajo | espace de travail | area di lavoro | مساحة العمل |
| pane | Bereich | panel | volet | riquadro | جزء |
| socket | socket | socket | socket | socket | socket |
| clone | klonen | clonar | cloner | clonare | استنساخ |
| paste | einfügen | pegar | coller | incolla | لصق |
| token rotation | Token erneuern | rotar token | renouveler le token | ruotare il token | تدوير token |
| revoke | widerrufen | revocar | révoquer | revocare | إبطال |

## Review and credits

Review changes with the test suite so key parity, placeholders, and plural
categories are checked. Open the application at 320, 768, and 1280 pixels and
check for clipped or overflowing text; check Arabic with the layout mirrored
for right-to-left reading. Native-speaker review is welcome but is not a merge
gate.

Human translators and reviewers may add their chosen names or handles to the
locale file's `meta.translators` list. No human translator credits are
currently declared. The credits shown here and in the locale metadata refer
only to human contributors.
