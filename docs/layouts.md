# Layouts

`src/layouts` works out where komorebi puts the windows, so Dapple can draw a layout before it is saved. It is built only from measurements. Nobody looked at the layout code of komorebi for it, and nobody should, see [development.md](development.md#komorebi-and-its-license).

## How it was measured

komorebi 0.1.41 ran in Windows Sandbox and arranged up to 8 small test windows. After each change, `komorebic state` told where they were. `tests/unit/layouts/recorded-layouts.jsonl` holds the results, one arrangement per line. The unit tests compare every one of them with `src/layouts`, to the pixel.

Another version of komorebi needs a new measurement when its layouts change. Until then, the page says that it was not compared. The number of the measured version is in `crates/komorebi/src/settings_program.rs`.

## What was found

A rectangle is left, top, width and height. Sizes are rounded down, and the last column or row gets what is left.

**The area.** It is the monitor without the taskbar. The work area offset moves its left and upper edge by `left` and `top`. It takes `right` from the width and `bottom` from the height, so those two are no edges. Then the workspace padding goes off on all sides.

**The gap.** Each window is smaller than its place by the container padding on every side. If borders are on, which they are unless `border` is `false`, their width and offset are added to it.

**Ratios.** Each ratio is a share of the whole width or height. The windows without one share the rest equally. Ratios below 0.1 count as 0.1 and those above 0.9 as 0.9. A list ends before the ratio with which the sum reaches 1, so `[0.5, 0.5]` is the same as `[0.5]`.

| Layout | Where the windows go |
| --- | --- |
| Columns, Rows | Next to or below each other |
| BSP | Each window takes its share of what is left, first from the left, then from the top. Only the first ratio of each list counts, at every step |
| VerticalStack, RightMainVerticalStack | The first window on the left or right, the others stacked beside it |
| HorizontalStack | The first window on top, the others in a row below it |
| UltrawideVerticalStack | The first window in the middle, the second on its left, the others stacked on its right. The first ratio is for the middle, the second for the left. Two windows are arranged as in RightMainVerticalStack |
| Grid | As many columns as the root of the number of windows, rounded up. If there is a number of rows, as many columns as it needs. The last columns get the windows that are left over. Ratios of rows change nothing |
| Scrolling | Columns of the same width, of which some are beside the monitor. It moves only as far as the focused window needs, or keeps it in the middle if that is wanted and the number of columns is odd |

A flip mirrors the finished layout. It doesn't change Scrolling.

## Which setting counts

- Paddings of the workspace come before those of the monitor, and those before the ones for everything.
- The same goes for the work area offset. The offset by number of windows of a monitor is added to it, up to its limit of windows.
- Rules by number of windows start at their number. The highest one that fits counts and replaces the setting completely.
- `layout_defaults` only counts for a workspace without `layout_options` and without `layout_options_rules`. The two are never mixed.

`src/settings/plan-workspace.ts` puts these rules together for the preview.

## Which monitor uses which settings

`komorebic state` lists the connected monitors, and the file has a list of settings for monitors. The two orders can differ:

- `display_index_preferences` keeps a position in the file for a monitor. It has to name the `device_id` or, as it seems, the serial number. The short name in `device` doesn't work.
- Every other monitor takes the first position that isn't kept for another one, in the order of the list. A position stays free while its monitor isn't connected.
- `monitor_index_preferences` made no difference here.
- `monitor_usr_idx_map` in the state looks like the answer, but it is wrong when a position is kept for a monitor that isn't connected.

This was measured with one monitor and seven different files. Several monitors at once, and serial numbers, were not measured. `src/settings/monitors.ts` holds these rules.

In the state, areas have `right` and `bottom`, but these are the width and the height.

## Values that break komorebi

- With `0` rows in a grid, it crashes, and again at each start.
- With `0` visible columns in Scrolling, it stops arranging that workspace. Later it no longer follows the focus there until it restarts.

## Settings that stay after they are removed

komorebi reads the file again when it changes. If a setting is gone, many keep their last value until komorebi restarts. This was seen with borders, the stackbar, transparency, the global work area offset, that of a monitor, and the work area offset rules of a workspace. The other settings of a workspace go back at once.

## What can't be predicted

- Windows with a minimum size can be larger than their place.
- Windows that somebody resized by hand keep that size until the layout changes.
- What Scrolling shows depends on the windows that had the focus before. Dapple assumes that the focus came from the last one.
