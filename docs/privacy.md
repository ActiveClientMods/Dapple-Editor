# Privacy

Dapple edits a file on your computer. It sends nothing, asks for no account, counts no use and doesn't look for updates.

- It reads and changes the settings file of komorebi, and only when you save. Then it also tells the running komorebi what changed, through its command line.
- Backups of this file stay in `%LOCALAPPDATA%\io.github.activeclientmods.dapple\backups`. You can delete them in the app.
- What you choose under "Preferences", and the path of the last open file, are in `preferences.json` in the same folder.
- When you pick an open window for a rule, Dapple asks komorebi for their titles. They are only shown and never stored. What you put into a rule is in your settings file.
- The [log](logging.md) holds no settings and no titles of windows.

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
