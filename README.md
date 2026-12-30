<div align="center">

<img src="assets/logo.svg" width="88" height="88" alt="">

# Dapple

**A visual settings editor for komorebi. It changes only what you edit.**

[Install](docs/install.md) · [Using it](docs/usage.md) · [Privacy](docs/privacy.md) · [Development](docs/development.md) · [Releases](docs/releases.md)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/window-dark.png">
  <img alt="Dapple with the settings of a workspace. All layouts are shown as small pictures, and Vertical Stack is chosen. A larger preview next to them shows where five windows would be." src="docs/images/window-light.png">
</picture>

[komorebi](https://github.com/LGUG2Z/komorebi) is a tiling window manager for Windows. It keeps more than 50 settings in one file, `komorebi.json`. Dapple shows them as pictures, lists and fields with an explanation, and writes them back into the same file.

[Installing Dapple](docs/install.md) says how to get it.

## What you can do with it

- **Monitors and workspaces:** see your monitors as they stand on the desk, choose a layout by its picture, and try it with 1 to 8 windows
- **Borders, tabs, transparency and themes:** see them in a preview while you change them
- **Live changes:** komorebi shows many changes before you save, and goes back if you don't
- **Animations:** play them before you save, or draw your own curve
- **Rules:** read them as sentences, and pick an open window instead of typing its name
- **Hotkeys:** change, add and remove the keys in your AutoHotkey 2 script or in the `whkdrc` of whkd. Type them or press them, and pick the command from a list
- **Everything else:** the other settings come from the komorebi that you have installed, so a newer version brings its new ones along
- **Profiles:** keep all your settings under a name, and switch between them with one click
- **Themes for Dapple itself,** from plain greys to Tokyo Night, each light and dark
- **Search** all settings with Ctrl+F, and undo every step with Ctrl+Z

## What it does with your files

- Only the places that you edit change. Comments, the order, the indentation and settings that nobody knows stay as they are.
- Opening it changes nothing, and it only changes when you save. "Review" shows the exact lines before you save.
- The version from before your first change is kept, and the last 10 after it, or as many as you choose. One click brings one of them back.
- If another program changed the file in the meantime, Dapple asks what to do. It never overwrites it silently.
- Settings that komorebi would refuse are not saved, and Dapple shows where the problem is. The same goes for a script in which AutoHotkey finds a mistake, and for lines that whkd couldn't read.

## What it can't do

- You see changes of borders, transparency, paddings and layouts while you edit. The others follow about 3 seconds after saving. Some settings only change completely when komorebi is restarted. The review says which ones.
- The previews were measured with komorebi 0.1.41. A newer version can draw something differently.
- komorebi only tells the names of the Base16 themes and not their colours, so there is no preview for them.
- It edits hotkeys only for AutoHotkey 2 and for whkd, not for AutoHotkey 1. What it knows about whkd was measured with version 0.2.10.
- It doesn't edit `applications.json` or the bar of komorebi.

## Dapple and komorebi

Dapple is not made by the author of komorebi and contains nothing of it. It needs an installed komorebi and talks to it through its command line. komorebi has its [own license](https://github.com/LGUG2Z/komorebi/blob/master/LICENSE.md), which only allows personal use. To use komorebi at work, you need its [paid license](https://lgug2z.com/software/komorebi).

## License

[MIT](LICENSE). It only covers Dapple and not komorebi. The icons are from [Lucide](https://lucide.dev) ([ISC](https://lucide.dev/license)).

Six themes use colours of others, adjusted where a text was hard to read: [Everforest](https://github.com/sainnhe/everforest), [Tokyo Night](https://github.com/folke/tokyonight.nvim), [Catppuccin](https://github.com/catppuccin/catppuccin), [Gruvbox](https://github.com/morhetz/gruvbox), [Nord](https://github.com/nordtheme/nord) and [Rosé Pine](https://github.com/rose-pine/rose-pine-theme). None of them made or checked these themes.
