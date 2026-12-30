; Invented hotkeys for development and tests. Nobody uses them.
#Requires AutoHotkey v2.0
#SingleInstance Force

isResizing := false

Komorebic(command) {
    RunWait(Format("komorebic.exe {}", command), , "Hide")
}

; --- Windows ---
!q:: Komorebic("close")
!m:: Komorebic("minimize")
!o:: Reload ; Starts this script again
!Enter:: Run("invented-terminal.exe")

; --- Focus ---
!h::
!Left:: Komorebic("focus left")
!l:: Komorebic("focus right")

; --- Resize ---
!r:: {
    global isResizing := !isResizing ; { is no bracket here
    ToolTip(isResizing ? "Resize {on}" : "")
}

#HotIf isResizing
h:: Komorebic("resize-axis horizontal decrease")
l:: Komorebic("resize-axis horizontal increase")
Esc::
{
    global isResizing := false
}
#HotIf

/*
!x:: Komorebic("stop")
*/
::btw::by the way (or "so
~*F5:: SoundBeep(
    750,
    200
)
