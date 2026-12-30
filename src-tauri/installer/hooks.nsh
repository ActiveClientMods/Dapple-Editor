; Tauri includes this file before the pages of the installer.

; Lets Windows scale the window on a screen with another scaling. Tauri sets PerMonitorV2, but then the
; titles of the first and the last page keep the wrong size there and are cut off
ManifestDPIAwareness System
