## What's new in Rust Desktop Icons 1.4.1

### New

- **Automatic height for side-bar fences:** the fence grows and shrinks with its icons, you only set its width. If you already used it, check the width of these fences after the update (issue #6).

### Improvements

- **Missing folders shown:** a fence showing a folder that is unplugged or offline says so, then reloads by itself when it is back.
- **Clear messages:** the app tells you when something cannot work (shortcut already taken, clipboard, automatic sorting…) instead of failing silently.
- **Faster and safer:** smoother drawing and better protected updates.

### Fixes

- **Repairing the app works again** after an automatic update (error 1603, issue #5).
- **No more useless scrollbar** on side-bar fences (issue #6).
- **The mouse wheel scrolls the right way** on fences whose bar is at the bottom.
- **Your files are better protected:** automatic sorting and renaming no longer move or overwrite anything by mistake.
- **Privacy mode hides everything,** search included.
- **Undo (Ctrl+Z) works for more actions.**
- **Several small fixes:** missing thumbnails, "&" missing from menus, a filter that stayed on, fences stuck loading.
