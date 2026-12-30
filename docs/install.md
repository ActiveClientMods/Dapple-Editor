# Installing Dapple

Dapple needs Windows 11, on a computer with an Intel or AMD processor, and [komorebi](https://github.com/LGUG2Z/komorebi). It was tested with komorebi 0.1.41.

1. Download `Dapple-<version>-setup.exe` from the [releases](https://github.com/ActiveClientMods/Dapple-Editor/releases).
2. Open it. It installs the app for your user and needs no administrator.

The app is in the start menu then. [Using Dapple](usage.md) explains the rest.

## When Windows warns

The app isn't signed, so Windows doesn't know who made it. When you open the installer, Windows can say "Windows protected your PC". [Check the download](#check-the-download) first. Then choose "More info" and "Run anyway".

Smart App Control and the rules of some companies block apps that aren't signed. Then Dapple can't be installed on this computer.

## Check the download

Both ways show whether the file was changed. The second one also proves that GitHub built it from the code in this repository.

**With the checksum:** the release has a file `SHA256SUMS`. Compare it with what PowerShell prints:

```powershell
(Get-FileHash Dapple-<version>-setup.exe).Hash.ToLower()
```

**With the proof of origin:** this needs the [GitHub CLI](https://cli.github.com).

```powershell
gh attestation verify Dapple-<version>-setup.exe --repo ActiveClientMods/Dapple-Editor
```

## Update

Dapple never looks for updates. Watch the releases on GitHub to hear about them: choose "Watch", "Custom" and "Releases". Install a new version over the old one.

## Uninstall

Open the settings of Windows, choose "Apps", "Installed apps" and "Dapple", and uninstall it. Your `komorebi.json` stays as it is.

The backups, your profiles, your preferences and the log stay in `%LOCALAPPDATA%\io.github.activeclientmods.dapple`, unless you choose to delete the data of the app. That also deletes the backups and the profiles.

## What is installed

The app is in `%LOCALAPPDATA%\Dapple`. The file `licenses.txt` there has the licences of all libraries in it.
