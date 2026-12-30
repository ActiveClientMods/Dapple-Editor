# Using Dapple

## Open your settings

Dapple asks komorebi where its settings file is and opens it. The path is always at the lower edge. If komorebi isn't installed or the file has another place, "Choose a file" opens it. "Settings file" lets you choose another one.

If you start komorebi with `--config`, choose that file once. Then set "File at the start" on the page "Preferences" to "The last one".

## Change something

The pages are on the left, and Ctrl+F searches all settings. Each setting has its name, the name in the file, an explanation from komorebi and its default. When the file has another value, a round arrow next to the field takes the setting out of the file, so that the default counts again.

A dot marks what you changed, and the page has the number of its changes. Ctrl+Z takes back one step, Ctrl+Y does it again.

- **Monitors** shows your monitors. Choose one, then a workspace, then a layout. The slider sets how many windows the preview has. Without a running komorebi, Dapple can only guess which monitor uses which settings, and says so.
- **Rules** says which windows are treated differently. A rule is a sentence, such as "Program is player.exe". "Pick a window" shows the windows that komorebi arranges. A window that it leaves alone isn't in this list, so its rule has to be typed.
- **Borders**, **Stackbar**, **Transparency** and **Theme** share a preview. Choose there what has the focus.
- **Animations** has a preview that plays when you ask for it. With "Own curve", you can drag two handles.
- **More** has everything that has no place on another page, also names that komorebi doesn't know. They are often spelling mistakes.

## Change your hotkeys

The page "Hotkeys" shows the keys in your script for AutoHotkey 2 or in your `whkdrc` for whkd. Dapple takes the file of the one that runs. If none runs, it looks for `komorebi.ahk` in the folder of your settings and in your user folder, and then for `whkdrc` in the folder `.config`. "Choose another file" opens any other one, and Dapple remembers it.

The hotkeys are in the order of the file and below its headings, such as `; --- Focus ---` or `# --- Focus ---`. Click a hotkey to change it:

- **Keys:** write them, such as "Alt + H", `!h` or `alt + h`. Or click "Record" and press them. Other programs don't notice the keys while Dapple records, so nothing else happens.
- **Action:** choose a command of komorebi. A few letters are enough to find it, and Dapple shows what it needs. "Own code" takes everything else: code for AutoHotkey, or one line for the shell that whkd uses.

"Add hotkey" adds one at the end of its group, and the cross removes one.

The lower edge belongs to this file while you are on this page. Undo, "Review" and "Save" work as they do for the settings, and the backups of the file are at the end of the page. Dapple changes only the lines of the hotkeys that you edit.

### With AutoHotkey

Some hotkeys only work while a condition from `#HotIf` is true. Then the page says which one. "The same as the next one" means that two hotkeys share their code.

AutoHotkey reads the script before it is saved. If it finds a mistake, nothing is saved. If the script is running, it then starts again with the new hotkeys, so what its variables held is gone.

Dapple doesn't show:

- hotkeys that the code makes while it runs, with `Hotkey()`
- hotkeys in other files that the script includes
- texts that are replaced while you write, such as `::btw::by the way`

They all stay as they are. Scripts for AutoHotkey 1 can't be edited.

### With whkd

With "By program", the same keys do something else in each program. Write one line for each: the name of the program as the Task Manager shows it, a colon and a command. "Default" is for all others. "Ignore" leaves the keys to the program. whkd reads such hotkeys only above all others, so Dapple moves them there.

whkd can't check a file without using it. So Dapple refuses what whkd is known to stumble over, such as a line without a command or a quote that isn't closed. If whkd is running, saving starts it again with the new hotkeys. Programs that it started end with the old one. If whkd doesn't accept the new file, the old one goes on with the old hotkeys, and Dapple says so.

whkd says nothing about a line that it can't read. It ignores all hotkeys below it, and with a name of a key that it doesn't know, it doesn't start at all. Dapple lists these lines above your hotkeys and says what is wrong with each. Correct them there or remove them. If only the name of a key is wrong, such as `enter` instead of `return`, one click corrects it.

## See it in komorebi

komorebi shows some changes while you edit, before you save: borders, the mode of the stackbar, transparency, offsets, and the layout and paddings of the workspaces that you see. The settings file stays as it is until you save.

Undo, "Discard" and closing Dapple without saving bring the old look back. If Dapple can't find out what the old value was, the change waits until you save. Should Dapple ever crash in between, restart komorebi or save something, and your file counts again.

"Show changes in komorebi" on the page "Preferences" turns this off.

## Save

"Review" shows each change and the lines that will differ in the file. You can discard a single change there or go to its setting.

"Save" checks the settings first. If komorebi would refuse them, nothing is saved, and you see where the problem is. Otherwise the file is saved. What komorebi already shows stays. The rest follows after about 3 seconds, when komorebi reads the file by itself.

komorebi goes on using some old values until it is restarted, for example rules that you removed. The review says which ones.

## Go back

"Bring the old version back" appears after saving and undoes it. "Backups" has the version from before your first change and the last 10. "Preferences" sets how many there are. Each opens to show what restoring it changes, and "Restore" brings it back. The version until then becomes a backup too, so this can be undone as well.

The first backup stays, however often you save. You can delete each one, or all of them at once. Dapple asks before, as nothing brings them back. After you deleted all, the next save makes a first one again.

## Switch between profiles

A profile keeps all your settings under a name, for example one for work and one for games. "Profiles" has them. Write a name and click "Add profile". It gets a copy of your settings file as it is on the disk, so save first if changes wait.

"Use" replaces your settings by those of the profile. Each profile opens to show what that changes. Dapple checks a profile like any other change, and makes a backup. "Bring the old version back" takes the switch back.

When you save later, the profile stays as it was, and the list says that your file has changed since. "Update" puts your settings as they are now into it. Dapple asks before, as nothing brings the old content back.

Hotkeys don't belong to a profile. They are in another file and stay the same.

"Open the folder" shows the files. Each profile is a usual settings file, so you can copy one to give it away, or put one there. Dapple lists it when you open the page again.

## Change Dapple itself

"Preferences" at the lower left has what isn't about komorebi:

- **Light or dark** follows Windows, unless you choose one.
- **Theme** changes the colours of Dapple. Plain has only greys, and colours in the text of files. Others are Blue, Leaf, Everforest, Tokyo Night, Catppuccin, Gruvbox, Nord and Rosé Pine, each with a light and a dark side.
- **Show changes in komorebi** lets you see changes before you save.
- **Names in the file** hides names such as `border_width` next to the settings.
- **File at the start** is komorebi's file or the one that was open last.
- **Backups to keep** goes from 1 to 100.

These choices count at once and never get into your settings file.

## Check the whole file

"Settings file" shows the text with all your changes. Above it is a list of what doesn't fit, and each entry leads to its line:

- A **problem** is a value that komorebi would refuse.
- A **hint** is about something that komorebi accepts, but probably does nothing with. That can be a misspelled name or an outdated setting.

The installed komorebi says what is allowed, so this also works without a network. The address in `$schema` is only for text editors. If it belongs to another version than the installed one, Dapple gives a hint.

## When another program changes the file

Dapple notices this when you come back to its window, and before it saves. If you have no changes, it just shows the new content. Otherwise you choose: load it and apply your changes again, load it and drop them, or keep editing.

## When something goes wrong

If the file has a mistake, Dapple shows the line and can't edit it until it is corrected. For everything else, "Open log" on the page "Preferences" helps. It holds no settings and no hotkeys, so you can attach it to an [issue](https://github.com/ActiveClientMods/Dapple-Editor/issues).
