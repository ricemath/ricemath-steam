# Bibliography register

The register shows, for each public function, where its method comes from and how it works inside.
A gap stays visible until it is closed.

Files:

- `works.toml`: one table for each work, named by first author (or body) and year. Keys: `kind` (paper,
  book, standard, report, dataset, web, code), `authors`, `title`, `year`; when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked
  and the date, or "no".
- `functions.toml`: one table for each public function (`["name"]` or `["Type::method"]`; `["Type::*"]` covers
  the plain accessors of a type). Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs` = list
  of `{work, locator, read, via, role}`, `note`. `read` is direct, via (then `via` is the key of the work that
  was read) or none. `role` is formula, algorithm, constants, range or see-also. `kind` is published, textbook,
  derived, definition, algorithm, constants or same-as (then `of` is the plain function and there are no refs).
- `modules.txt`: the modules of `src/` whose public functions need an entry. A module is added when its
  functions are entered.
- `first-gaps.txt`: the gap names at the start. It only gets shorter.
- `../missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `../methods/<module>.md`: one `##` section for each function that is not same-as.
- `works.bib` and `../pages/bibliography.md` are written by `python3 -I tools/bibliography.py --write`.

A function is complete when it is: definition or derived, with the word "Definition" or "Derivation" and the
definition or full derivation in its section; or another kind with a ref that has a locator and `read` direct
or via; or same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has
`read: none` and `locator: "missing"`, and its function stays in the gap list.

`python3 -I tools/bibliography.py --check` is in the gate. A new public function comes with its entry and its
method section.
