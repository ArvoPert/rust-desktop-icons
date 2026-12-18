# User guide

Everything is also in the app: right-click a fence for its menu, or open **Settings** from the tray icon (every option has
a short explanation). Settings apply to every fence; a change made from one fence's menu stays specific to that fence,
and **Appearance → Reset to default** makes it follow Settings again.

## Fences

| Action | How |
| --- | --- |
| Create a fence | Tray icon → **New fence**, right-click the desktop → **Create an RDI fence**, or right-click a fence |
| Portal fence (shows a folder) | Tray icon → **New portal fence…**, or right-click the desktop → **Create an RDI portal fence…**; if the folder goes missing, the fence says **Folder unavailable** and reloads once it is back |
| Rename | Right-click the title |
| Move / resize | Drag the title bar (on a fence without a title area, touch its top edge to show it) / an edge; fences snap to each other and to whole rows of icons (hold **Alt** to move freely) |
| Roll up / down | Double-click the title bar, use the ▲/▼ button on the title bar, or right-click → **Roll up / down**: a rolled fence shows only its title and opens on hover |
| Vertical fence | Right-click → **Behavior** → **Vertical title**, then park it on a screen edge |
| Automatic height | Settings → Behavior, or right-click → **Behavior** → **Automatic height**: the fence grows and shrinks with its icons; drag its side edges to set the width. With a vertical title, both width and height fit the icons and their labels, without a fixed minimum height; long titles end with an ellipsis instead of increasing the height. The manually set width is the maximum before icons wrap onto another row. Disable this option to keep a fixed size. |
| Reserve a screen edge | Move the fence to the intended monitor, then right-click → **Behavior → Reserve screen edge (AppBar)** and choose a side. Unless compact, the fence keeps its length, while Windows reserves a strip across that whole monitor edge for maximized windows. Select **None** to release it. Hidden fences release their strip; full-screen apps may cover the bar. |
| Quick launch bar | In the same AppBar menu, enable **Hide title bar**, **Compact icons**, and optionally **Open with one click**. Compact bars have one row at the top/bottom or one column at the left/right. Their length automatically fits the icons, up to the available screen edge; use the mouse wheel when items overflow. Icon spacing scales with icon size, with a small inset at the start and a little space above the icons. The inset is relative to the fence, not the Windows Start button. Icon size includes 12, 14, 16 and 20 px. With the title hidden, Shift+right-click or right-click an icon → **Fence menu…** to change settings; hold Alt and drag to move the bar. Ctrl+Tab switches tabs. Note tabs temporarily use their normal layout. |
| Note | Tray icon → **New note**, or right-click a fence → **Tabs → New note tab**: the fence holds text instead of icons; the formatting toolbar (color swatches, then a full-width opacity slider with a roll-up ▲/▼ at the end of that row) stays visible while the note tab is open; links render blue (a manual color still wins); **Ctrl+C** / **Ctrl+V** keep bold, color and other markup inside notes; click a link to open it in the browser (**Ctrl+click** places the caret on the URL to edit it); **Escape** or **Ctrl+Enter** saves |
| Notes without icons | Tray icon → **New note** creates an independent note-only window; no icon fence is needed. Add more **New note tab** tabs to that window as needed. The default note font is Arial; explicitly chosen fonts are kept. |
| Trilium notes | On a note tab, right-click → **Tabs → Trilium: connect existing note...**. Enter the server's HTTPS address, then enter the Trilium **note ID** as the user name and an **ETAPI token** as the password, not your Trilium login password. The token is stored in Windows Credential Manager, not in the settings or exports. See the details below before linking an existing note. |
| Tabs | Right-click → **Tabs**; **Ctrl+Tab** switches; **Filter files…** turns a portal tab into `*.pdf; *.jpg` only |
| Duplicate | Right-click → **Duplicate**: same look, size and tabs, without the files |
| Group fences | Right-click → **Behavior** → **Group with**: they move together |
| Virtual desktops | Right-click → **Behavior** → **Show on** → all desktops or one |
| Delete | Right-click → **Delete fence**: its items go back to the desktop |

## Icons

| Action | How |
| --- | --- |
| Add | Drag them onto a fence from the desktop, the Start menu or File Explorer |
| Open | Double-click; a folder opens inside the fence (title-bar arrow or **Backspace** to go back, **Ctrl+double-click** for File Explorer) |
| Move elsewhere | Drag it out, or right-click → **Move to** → a fence, a tab or the desktop |
| Delete | Select it and press **Delete** (Recycle Bin) |
| Keyboard | Arrow keys, Home/End, Page Up/Down, Shift to extend the selection |
| Undo | **Ctrl+Z**, or **Undo** at the top of a fence's or the tray icon's menu (last 20 actions) |
| Icon size | **Ctrl + mouse wheel** over a fence |
| Sort | Right-click → **Sort by** (name, type, dates, size or your own order) |
| Free placement | Icons view: Right-click → **Sort by** → **Free placement (drag to any cell)**, then drag an icon to any cell, leaving empty cells where you like (e.g. 1 icon in the first row, 3 in the second). Works at the fence root and inside folders opened in the fence; positions are saved per location and kept after rename |
| Views | Right-click → **View** → Icons, List, Details, Tiles or Content (per tab, and per folder opened inside the fence); going back restores that level’s view; Settings → **List view by default** only affects new tabs; in Details, click a column title to sort, drag its edge to resize |
| System icons | Right-click → **System icons** (Recycle Bin, This PC, Network…) |

## Look

| Action | How |
| --- | --- |
| Theme | Settings → Default appearance → **Theme**: Default or **Glass** (frosted glass); per fence: right-click → **Appearance** → **Theme** |
| Dark / light | Settings → Default appearance → **Mode**: Dark, Light or Automatic (follows Windows) |
| Color, opacity (10 to 100 %), corners | Settings → Default appearance: Color and Tint, then the opacity slider; or right-click → **Appearance**; **Alt + mouse wheel** over a fence also steps opacity; **Color from the wallpaper** picks it for you |
| Names, spacing, alignment | Settings → Icons, or right-click → **Appearance** |
| Title bar | Settings → **Title bar** (alignment, size, color, show on hover, **No title area**: the icons start at the top edge, touch it to show the bar) |
| Title bar thickness | Right-click → **Appearance → Title bar → Bar thickness**: 100%, 75%, 50%, 25%, or 10%, per fence. This changes the bar thickness, not its length; the title text scales to fit and may be difficult to read at the smallest sizes. |
| Thumbnails | Pictures, videos and PDFs show a preview; turn off in Settings → Icons |

## Find and hide

| Action | How |
| --- | --- |
| Peek | **Ctrl+Alt+Space** brings every fence above your windows; **Esc** or a click outside ends it |
| Search every fence | Type while peeking, **Ctrl+Alt+F**, or tray icon → **Search…**; **Enter** opens the item |
| Filter one fence | **Ctrl+F** in it; **Esc** closes the filter |
| Hide everything | Settings → Desktop → **Hide all on desktop double-click**, then double-click an empty spot of the desktop |
| Privacy mode | Tray icon → **Privacy mode**: names, icons and titles are masked until you hover a fence |
| Shortcuts | Settings → **Keyboard shortcuts** |

## Organize automatically

| Action | How |
| --- | --- |
| Sorting rules | Right-click → **Sorting rules**: new desktop files of that kind (apps, games, images, documents…) go to this fence |
| Inbox | Right-click → **Sorting rules** → **Everything else** |
| Rules by name / age | Settings → **Sorting rules**: `invoice*.pdf` to a fence; items not modified for N days to an archive |

## Screens, layouts and backups

| Action | How |
| --- | --- |
| Screen changes | Each monitor setup keeps its own layout; a new setup is scaled automatically |
| Layouts | Tray icon → **Layouts** → **Save current layout**, then restore, rename or delete |
| Export / import | Settings → **General** → **Export the configuration…** / **Import a configuration…** (never your files) |

## Where your files are

By default, files from your desktop are **moved** into `%LOCALAPPDATA%\RustDesktopIcons\fences\<id>` (never deleted);
anything else gets a **shortcut**. Deleting a fence or uninstalling moves its items back to the desktop. If the
configuration is ever damaged, the files left in `fences\<id>` come back at the next start in a **Recovered files** fence.

With **Settings → Keep files on the desktop**, fenced files stay in your Desktop folder (visible in File Explorer) and
only their desktop icons are hidden. Turning it on or off moves the existing files accordingly.

## Trilium synchronization

This custom build connects to a user-specified HTTPS server using TriliumNext ETAPI.
Create a token in Trilium **Options → ETAPI** and copy the ID of an existing
unprotected text note. Do not use the Trilium login password in the connection dialog.
The token remains in this Windows user's Credential Manager and is not included in exports.
Each server has its own entry named `RustDesktopIcons/Trilium/` followed by a hash of
the server address. The server address and note ID are included in exported settings;
the token is not. Entries can be removed in Windows Credential Manager.

Create a separate note window with **New note** from the tray, then choose
**Tabs → Trilium: connect existing note...**. Enter the server's base HTTPS address
(for example `https://notes.example.com`) and press Enter. In the credential dialog,
**User name** means the Trilium note ID and **Password** means the ETAPI token.
An empty desktop note imports the Trilium content. If both already contain different
content, a dialog asks which version to use; Cancel pauses the link.
To change the address, choose **Trilium: connect existing note...** again and enter the
new server address and its token. Existing links created by older builds must be
connected again because their server address was not stored in the settings. Their
old credential is not deleted automatically. Changing the server starts a new
comparison; if both notes differ, you choose which version to keep.

Synchronization runs every 15 seconds while the app is running. Local edits are
saved after a short idle period. Remote changes are applied after editing finishes,
so incoming updates do not replace text being typed. Conflicts prompt for the desktop
or Trilium version; there is no automatic last-writer-wins choice. A server revision
is requested before every upload, and the remote version is checked again before writing.
ETAPI has no atomic compare-and-swap operation: avoid editing the same note in both
applications at exactly the same instant; previous content is available in Trilium revisions.

Only formatting representable by this editor is synchronized. Unsupported markup,
tables, images, links, attachments, unsupported styling, and oversized notes stop the
link with an error instead of being flattened or silently truncated. Network and
authentication failures also pause the link; after fixing the problem, choose
**Trilium: resume synchronization**. Disconnecting keeps both notes; deleting or
duplicating a desktop window does not delete or duplicate its remote Trilium note.
CKEditor-generated list-item identifiers are supported for ordinary lists and
checklists, including checked and unchecked tasks.

The Trilium-specific menu and connection messages in this custom build are in English.
