# Settings and their schema

Dapple has no list of komorebi's settings. It asks the installed version with `komorebic static-config-schema`, so a newer version brings its new settings along. The schema is read when it is needed and never stored, see [development.md](development.md#komorebi-and-its-license).

`crates/schema` turns it into descriptions: name, explanation, default and the kind of value. It knows only JSON Schema and nothing about komorebi. A part that it doesn't understand can still be edited as JSON.

The same descriptions check values. Saving only looks at problems. The page "Settings file" also has hints, such as names that komorebi ignores, see `crates/schema/src/hint.rs`. The address in `$schema` is never loaded. It is only compared with the installed version.

`komorebic check` then reads the finished file as well, before it replaces the old one.

## Corrections

In some places komorebi reads the file differently from what its schema says. `crates/komorebi/src/corrections.rs` changes these parts. All of them were found by trying values with komorebi 0.1.41.

| Setting | Schema | What komorebi does |
| --- | --- | --- |
| `column_ratios`, `row_ratios` | Exactly 5 numbers | Takes fewer, and changes ratios to 0.1 to 0.9 |
| `grid.rows` | From 0 on | Crashes with 0 |
| `scrolling.columns` | From 0 on | Stops arranging the workspace with 0 |
| `animation.fps` | From 0 on | Crashes with 0 as soon as a window moves |
| An own curve for an animation | An object with the name `CubicBezier` | Takes only a plain list of 4 numbers |

## Good to know

- A whole number can't be written as `4.0` or `1e3`. komorebi refuses the whole file then.
- A colour needs `#` and 3, 6 or 8 digits, or an object with `r`, `g` and `b`.
- `null` is the same as leaving a setting out, but only where the schema allows it.
- komorebi ignores names that it doesn't know. It says nothing about spelling mistakes.

## Old values that stay

komorebi reads the file again by itself when it changes, after about 2 seconds. New values count at once. But some old ones stay until komorebi is restarted. The app says so before and after saving, see `crates/komorebi/src/restart.rs`. All of this was measured with komorebi 0.1.41.

- These settings don't go back to their default when they, or a part of them, are removed: `animation`, `border`, `border_colours`, `border_offset`, `border_width`, `stackbar`, `transparency`, `transparency_alpha`, `window_hiding_behaviour`, `display_index_preferences`, `monitor_index_preferences`. The same is true for `work_area_offset` of a monitor, and for `layout` and `work_area_offset_rules` of a workspace.
- Rules only add up. A rule that was removed or changed goes on in its old form, in `ignore_rules`, `manage_rules`, `layered_applications`, `object_name_change_applications`, `transparency_ignore_rules` and `tray_and_multi_window_applications`. For a workspace, `workspace_rules` follow the file.
- One value for all animations also stays for a kind that is left out when the setting gets one value for each kind. If animations were on for all, `false` for one kind changes nothing until the restart.
- Some settings don't show up in what `komorebic state` and `komorebic global-state` print, for example `floating_applications` and `theme`. Nobody measured these.

## The invented schema

`tests/fixtures/schema.json` is written for the tests. It has the names and the form of komorebi's schema, but other texts. The stand-in for `komorebic` prints it.
