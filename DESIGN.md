# Design

Dapple shows how a desktop is divided, so it is drawn like a plan: quiet paper, thin lines, one ink. People open it to change one thing and see what that does. They should find the setting at once, see its effect before they save, and know what will change in their file.

It is a relative of [Share Check](https://github.com/ActiveClientMods/Share-Check). Both have the same type, spacing and lines. Share Check has one ink. Here the person chooses it with a theme, and the first one has only greys.

The values are in `src/styles/tokens.css`, and the colours in `src/styles/themes.css`. Components use only these tokens and never their own numbers. A new value needs a token first.

## Principles

1. **Show it, then explain it.** A layout, a border or a curve is drawn. The words next to it are short.
2. **Changes are always visible.** A changed setting has a mark, its page in the navigation has a number, and the lower edge says how many changes wait. Nothing is saved without the person asking for it.
3. **The file belongs to the person.** Its path is always in view. "Review" shows the exact lines that change.
4. **One sheet for what belongs together.** Settings lie on sheets, with thin lines between them. A sheet never lies on another one. What is inside of a setting lies a little deeper, on the colour of the page.
5. **One ink.** One colour of the theme marks what can be done, what is chosen and what was changed. Nothing else uses it.
6. **Nothing moves under the pointer.** Changing a value never moves the fields and buttons around it. What comes and goes has its place already, or floats above the page.
7. **Say where the app guesses.** If komorebi doesn't run or has another version, the preview says so.

## Logo

A leaf, cut into three tiles like windows on a desktop. Light falls on one of them. `scripts/icon.ts` draws it for each size on whole pixels. Its greens are fixed, as they have to work on a light and a dark taskbar.

## Colours

A theme is a set of colours for the whole window. Each has a light and a dark side, written as pairs in OKLCH with `light-dark()` in `src/styles/themes.css`. The window follows Windows between the two, unless someone chooses one. All themes use the same tokens, so a component never knows which one is on.

| Theme | What it is |
| --- | --- |
| Plain | Black, white and greys. Only warnings, problems and the text of files have a colour. It is the first one that people see. |
| Blue | The same greys with a blue ink |
| Leaf | The green of the logo |
| Everforest, Tokyo Night, Catppuccin, Gruvbox, Nord, Rosé Pine | The palettes that many people use for their editor and desktop |

The palettes keep their hues. Where a text was too faint to read, only its brightness was changed. A unit test checks that each theme has every colour, and enough contrast on both sides. A new theme needs its colours in `themes.css`, its name in `ColourTheme` and a line in `ThemePicker.svelte`.

| Role | Token | Used for |
| --- | --- | --- |
| Background | `--paper` | The page |
| | `--side` | The navigation and the lower edge |
| | `--sheet` | Sheets with settings, and fields |
| | `--raised` | Things that float |
| | `--hover`, `--selected` | Rows under the pointer, and the chosen one |
| Lines | `--rule` | Between rows and parts |
| | `--control-rule` | The edge of buttons and fields |
| Text | `--text` | Headings, names of settings |
| | `--text-muted` | Explanations, defaults, labels |
| Ink | `--action`, `--action-hover`, `--on-action` | The main button, focus, the chosen page, the mark of a change |
| Settings file | `--code-name`, `--code-text`, `--code-number`, `--code-word` | Names and values in the text of the file. Plain, Blue and Leaf share theirs, and each other theme has the ones that people know from their editor. The four kinds always look different |
| Problem | `--danger` | Something can't be saved or done |
| Warning | `--warning` | Something works, but not as expected |

The text of the settings file is the only place with more than one ink, as its parts are found faster by colour. In the plain theme they are shades of grey. Signs and comments stay muted there.

Problems and warnings always come with an icon and a sentence, so nobody needs to tell colours apart. Text has a contrast of at least 4.5 to 1 on every surface, the edge of a control 3 to 1. A unit test checks each pair in both modes.

The colours of someone's borders and theme are content. They appear only in previews and in the fields that set them, always with a thin line around them, so that a colour close to the background can still be seen.

## Type

Segoe UI Variable, the font of Windows 11. Cascadia Mono only for text from the settings file, such as names, values and paths, so it is never taken for a text of the app.

| Token | Size and line | Used for |
| --- | --- | --- |
| `--type-title` | 22 / 28 px | The title of a page |
| `--type-heading` | 16 / 22 px | Groups of settings |
| `--type-body` | 14 / 20 px | Everything else |
| `--type-control` | 14 / 20 px, bold | Buttons, names of settings |
| `--type-file` | 13 / 20 px | Text from the settings file |
| `--type-small` | 12 / 16 px | Labels, the lower edge |

Sizes are in `rem`, so they follow the text size of the user.

## Space and shape

- Distances are multiples of 4 px, from `--space-1` to `--space-12`. The space between groups is at least twice the space inside one.
- Corners have 8 px. An inner corner is the outer one minus the distance between them, but at least 4 px.
- Only things that float have a shadow. The knob of a slider and the chosen one of a few choices have a small one.
- Every button and field is `--control` high. On a page, all fields are `--field` wide and end at the same line. Numbers are shorter.

## Fields

Dapple draws all fields itself, as those of the browser have their own colours, sizes and steps.

- **Numbers** have two arrows. One step is what a person would notice: 1 for whole numbers, 10 for milliseconds, 0.01 for parts. Shift takes ten steps at once. The file gets the number when the arrow is let go, so undoing goes back to where it started.
- **Menus** show what each value means. The closed field shows only the chosen one.
- **A few choices** that show something else, but change no setting, lie next to each other in a groove.
- **Keys** can be written or pressed. While Dapple waits for them, the field says so, and the same button cancels.
- **Colours** can be written, or picked with the small square in the field.

## Layout

The navigation is on the left, the page on the right. The lower edge has the path of the file, the changes that wait, and the buttons to review and save them. In a narrow window the navigation moves above the page.

The search is above the navigation, and Ctrl+F leads to it. While someone looks for something, the results take the place of the page. Afterwards the page is as it was. A result says where its setting is and leads right to its field.

When another program changed the file, a strip between the page and the lower edge says so and asks what to do. There it neither covers the page nor moves it, so the person can look at their changes first.

A page of settings is a sheet with rows. Each has the name of the setting on the left, with its explanation below, and the field on the right. All fields of a page end at the same place, so the eye can follow them down. A changed setting has a dot in the ink in the margin before its name. The row always names the default. If the file has another value, a round arrow beside the field brings the default back, and its place stays free when it isn't needed. A setting that holds others opens below its row.

Each page has an icon in the navigation, so that it is found again without reading. The page for Dapple itself is apart from the others at the lower edge. Its rows look like those of settings, but have no dot and no arrow, as a change there counts at once.

The monitors are drawn to scale, as they stand on the desk, with a strip where the taskbar is. Choosing one shows its settings below. Settings of a monitor that isn't connected have a button next to the drawing.

A preview stands next to the settings it shows and stays there while they scroll by. In a narrow window it stands above them. Choices that have a shape, such as layouts, are chosen by their picture.

Borders, tabs, transparency and themes share one preview, a part of a desktop to scale. Only there, colours come from the settings and not from the tokens. The stripes behind the windows show how transparent they are.

A rule is a sentence, such as "Program is player.exe". It opens to change its parts. A new one only gets into the file when it has a text, because an empty one could fit every window. An open window can be picked instead of writing the text.

Hotkeys are rows with their keys drawn as caps, and next to them what they do. A row opens to change both. The groups and their titles come from the script, so that people find their own order again. On this page, the lower edge belongs to the script. A command is found by writing a part of it, as there are too many for a menu. It only counts when everything that it needs is there.

### What comes and goes

Someone who clicks an arrow ten times should not have to follow it with the mouse. So these keep their place:

- A problem with a value floats below its field, above the next rows. It grows into the page and never over the navigation.
- A note about a preview lies on the lower edge of the picture.
- A button whose words change, such as "Review 3 changes", is as wide as its longest form.
- The dot of a change hangs in the margin, and the round arrow has its own column.
- The names in the navigation are as wide as when they are chosen.
- Pages keep the place of the scrollbar.

Only what someone opens, adds or removes on purpose moves what is below it.

## Motion

Motion shows where something came from. In the layout preview, windows glide to their new place, as this is what komorebi will do. It takes 120, 180 or 240 ms with `cubic-bezier(0.4, 0, 0.2, 1)`, can be interrupted and never makes anyone wait. With reduced motion it takes no time.

Only `transform` and `opacity` move, as this never slows the window down. The few windows in the layout preview also change their size, because scaling them would distort their edges.

The preview of an animation is the exception. It lasts as long as the setting says, and it only plays when someone asks for it. Two windows change their places or pass the focus on, while a dot runs along the curve below them. An own curve has two handles in this picture, and its numbers stand among the settings.

## Keyboard and screen readers

Everything works with the keyboard, also what can be dragged. When a button goes away with what it did, the focus moves to what is closest to it, if possible to a button like it. A way to a setting opens everything around it and puts the focus into its field. The focus is a 2 px line in the ink with a gap of 2 px. A problem is announced when it appears.

## Words

Short and plain. A setting has a readable name and, in Cascadia Mono, the name it has in the file. A message about a problem says what happened and what to do next. The app never promises more than it knows: "Saved" means the file is written, and only komorebi can say that it uses the file.
