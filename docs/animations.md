# How komorebi animates windows

The preview on the page for animations follows these rules. They were measured with komorebi 0.1.41 in Windows Sandbox: a program read the place of an invented window about every millisecond while it moved 760 pixels in one second. komorebi's code was not read for them. `tests/fixtures/curves.json` has a part of the recording, and a unit test compares the preview with it.

## Curves

- The named styles are the usual easing functions. All were recorded, and the preview differs by less than one percent of the way.
- Two of them are not what their name says. `EaseOutQuad` is the same as `EaseInQuad`. With `EaseInOutQuint`, a window reaches its goal after half of the time, jumps back to the middle and arrives again. The preview shows both as they are.
- An own curve is a list of four numbers: the time and the value of the first handle, then those of the second. It is the same as `cubic-bezier` in CSS. Values may lie outside of 0 to 1. With a time outside of 0 to 1 the window jumps around, so there is no preview for it.
- When a named style becomes an own curve, it starts with the handles that come closest to it. They were found by trying and are less than four percent of the way apart. Elastic and bouncing curves have no such handles.

## Duration and pictures

- An animation takes `duration` milliseconds and has `fps` pictures a second. With 1000 ms and 10 pictures, the window makes ten steps.
- A duration of 0 works and moves the window at once.
- `fps: 0` crashes komorebi as soon as a window moves, so Dapple doesn't save it.

## Values that are missing

`enabled`, `duration` and `style` have one value for everything, or one for `movement` and one for `transparency`. After a start, komorebi uses these values for everything that is left out: off, 250 ms, 60 pictures and `Linear`.

While it runs, it goes on using the old values instead, see [schema.md](schema.md#old-values-that-stay).

The fading of transparent windows wasn't recorded. The preview takes the same curve for it.
