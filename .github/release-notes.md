## What's new in Rust Desktop Icons 1.4.1

### New

- **Automatic height on side bars:** a fence with its title bar on the side now gets a real automatic height. Drag its left or right edge to set the width, and the height follows the icons. Fences of this kind that already had Automatic height on take a new width once, so check them after the update (issue #6).

### Improvements

- **Portals show when their folder is missing:** a portal fence whose folder is gone (unplugged drive, network folder offline) now shows "Folder unavailable" and reloads by itself within 10 seconds once the folder is back.
- **No more silent failures:** you are now told when a shortcut is already used by another action or taken by another program, when the clipboard, drag and drop or automatic sorting cannot work, when a fence already has 64 tabs, and when the system icons or the start with Windows option cannot be saved.
- **Safer updates and hidden icons:** the update installer and the helper loaded into File Explorer stay locked from the moment they are checked until they are used, so nothing can swap them in between.
- **Faster drawing:** the icon cache grows with the icon size, thumbnails are copied less often, and a tab switch no longer draws the fence twice.

### Fixes

- **Repair works after an automatic update:** the update installer is now kept in the app's folder instead of being deleted, so repairing or reinstalling the app from Apps & features or the MSI no longer fails with error 1603 (issue #5).
- **Side bars sized to whole rows no longer show a scrollbar** (issue #6).
- **The mouse wheel scrolls the right way** on fences whose title bar is at the bottom.
- **A rolled fence keeps the size you give it** when you resize it while it is open.
- **Sorting rules of a deleted fence or tab are deleted with it:** they no longer send files to the next fence you create.
- **Automatic sorting never sorts the whole desktop** when the Desktop folder cannot be read for a moment (OneDrive, network).
- **Renaming an icon never overwrites a file** that appeared with the same name meanwhile.
- **Import only accepts backups:** another JSON file is refused, and for a backup made before 1.3 you are asked whether it comes from this PC.
- **"&" shows in menus** again, in fence titles and entries like "Apps & shortcuts".
- **Undo covers more actions:** rolling a fence with a double-click, creating one from the desktop right-click and setting a shortcut can be undone, and a later Ctrl+Z no longer undoes them silently.
- **Privacy mode hides more:** names stay masked after hovering a fence in Chameleon mode, a folder opened in a fence no longer shows its name, and search keeps them masked when "Show them" is set to Never.
- **Thumbnails come back** after Reset to default, Reset all fences to these settings or a switch to the List view.
- **Updates:** a check made while an update installs no longer starts a second install.
- **Keep files on the desktop:** turning it off no longer freezes the app for 2 seconds every 3 seconds, and icons no longer stay hidden for up to a minute.
- **Filter:** opening a folder clears the filter, and clicking or hovering the bar while typing a filter no longer switches tabs.
- **Fences without a title area:** the bar no longer stays invisible when it is shown during a fade.
- **Loading:** a fence can no longer stay stuck while loading, and files with very long paths get their name.
