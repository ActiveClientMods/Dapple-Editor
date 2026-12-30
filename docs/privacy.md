# Privacy

Dapple edits files on your computer. It sends nothing, asks for no account, counts no use and doesn't look for updates.

- It reads and changes the settings file of komorebi, and only when you save. Then it also tells the running komorebi what changed, through its command line.
- It reads your AutoHotkey script or your `whkdrc` when you open the page "Hotkeys", and changes it only when you save. To find it, it looks at which scripts run and whether whkd runs. Before saving, AutoHotkey reads the new script without running it. A running script or whkd then starts again.
- It only listens to the keyboard after you click "Record", and stops after the first keys, after 15 seconds, or when you leave the window. The keys get into the field and nowhere else.
- Backups of both files stay in `%LOCALAPPDATA%\io.github.activeclientmods.dapple\backups`. You can delete them in the app.
- Your profiles are copies of the settings file in the folder `profiles` next to it. You can delete them in the app.
- What you choose under "Preferences", the name of the profile that you used last, and the paths of the last settings file and of a file with hotkeys that you chose, are in `preferences.json` in the same folder.
- When you pick an open window for a rule, Dapple asks komorebi for their titles. They are only shown and never stored. What you put into a rule is in your settings file.
- The [log](logging.md) holds no settings, no hotkeys and no titles of windows.

## What Windows sends

The window is shown by WebView2, a part of Windows made by Microsoft. WebView2 connects to Microsoft when the app starts and sends diagnostic data about itself. Microsoft calls it required, and [no app can turn it off](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy). Optional data follows the setting "Diagnostics & feedback" of Windows.

Dapple turns off what it can:

| What | Why |
| --- | --- |
| Crash reports to Microsoft | They hold parts of the memory, so they could hold your settings |
| SmartScreen | It sends addresses to Microsoft. The window only opens its own pages |
| Loading new parts of the browser, looking for a proxy | The window needs nothing from the network |

When WebView2 crashes, its report stays in `%LOCALAPPDATA%\io.github.activeclientmods.dapple\EBWebView\Crashpad`. You can delete it.

Dapple works without a network connection.
