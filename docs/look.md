# How komorebi draws borders and tabs

The preview on the pages for borders, the stackbar, transparency and themes follows these rules. They were measured with komorebi 0.1.41 in Windows Sandbox, from screenshots with invented windows. komorebi's code was not read for them.

## Borders

- A window gives up `border_width` plus `border_offset` pixels on each side. The border is drawn in this space.
- The border is `border_width` wide and starts twice the offset away from the window. What reaches out of the space is cut off, and what is below the window is hidden.
- So with a width of 20 and an offset of 10, only 10 pixels can be seen. When the offset is as large as the width, or below minus half of it, nothing can be seen. The page says so.
- `border_implementation: "Windows"` draws a line of one pixel at the edge of the window. The window still gives up the same space. With `border: false` the line stays, and only the space is gone.
- With `System` and `Rounded`, the corners are round on Windows 11.

## Tabs

- They are at the top of the place of a window, and `container_padding` is between them and below them. With the mode `Always`, every window gets smaller by the height of the tabs and this padding. The preview of a workspace shows this too.
- Only the text shows which window is on top. The colour behind it is the same.
- `font_size: 0` is the same as no size.
- With `border: false`, the tabs are a few pixels further up and left than the window. The preview leaves this out.

## What counts when nothing is set

| Setting | Value |
| --- | --- |
| `border_colours` | single `#42a5f5`, stack `#00a542`, monocle `#ff3399`, floating `#f5f5a5`, unfocused `#808080` |
| `stackbar` | height 40, label `Process` |
| `stackbar.tabs` | width 200, background `#333333`, text `#ffffff` on top and `#b3b3b3` for the others, bold Arial |

The colours were read from a screenshot through the shadow of a window, so a value can be off by one.

## Themes

A theme replaces the single colours of borders and tabs. The colours of Catppuccin come from its own package, those of an own palette from the settings file. For Base16, komorebi only tells the names, so the preview is grey and says why.
