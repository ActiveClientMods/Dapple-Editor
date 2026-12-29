# Settings and their schema

Dapple has no list of komorebi's settings. It asks the installed version with `komorebic static-config-schema`, so a newer version brings its new settings along. The schema is read when it is needed and never stored, see [development.md](development.md#komorebi-and-its-license).

`crates/schema` turns it into descriptions: name, explanation, default and the kind of value. It knows only JSON Schema and nothing about komorebi. A part that it doesn't understand can still be edited as JSON.

The same descriptions check values. `komorebic check` then reads the finished file as well, before it replaces the old one.

## Corrections

In some places komorebi reads the file differently from what its schema says. `crates/komorebi/src/corrections.rs` changes these parts. All of them were found by trying values with komorebi 0.1.41.

| Setting | Schema | What komorebi does |
| --- | --- | --- |
| `column_ratios`, `row_ratios` | Exactly 5 numbers | Takes fewer, and changes ratios to 0.1 to 0.9 |
| `grid.rows` | From 0 on | Crashes with 0 |
| `scrolling.columns` | From 0 on | Stops arranging the workspace with 0 |
| An own curve for an animation | An object with the name `CubicBezier` | Takes only a plain list of 4 numbers |

## Good to know

- A whole number can't be written as `4.0` or `1e3`. komorebi refuses the whole file then.
- A colour needs `#` and 3, 6 or 8 digits, or an object with `r`, `g` and `b`.
- `null` is the same as leaving a setting out, but only where the schema allows it.
- komorebi ignores names that it doesn't know. It says nothing about spelling mistakes.

## The invented schema

`tests/fixtures/schema.json` is written for the tests. It has the names and the form of komorebi's schema, but other texts. The stand-in for `komorebic` prints it.
