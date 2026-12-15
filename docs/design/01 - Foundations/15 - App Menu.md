---
tags: [croft, foundations, ux, menu]
status: seedling
---
<!-- Generated from the Croft design notes by scripts/sync-design-docs.py. Edit the notes, not this file. -->

# 15 - App Menu

Croft is a desktop app, so it has a real app menu: the macOS menu bar, and a menu in the title bar on Windows and Linux. The **host owns the menu**, and it **changes with the focused sprout**: the sprout gets its own menu and adds items to File, Edit, View and Help. Focus Graft and the menu bar shows Graft's menu; focus Farmhand and it shows Farmhand's ([ADR-51](../03%20-%20Project/02%20-%20Decisions.md)).

## The menu bar

```
 Croft   File   Edit   View   Go   [Farmhand]   Window   Help
                                    └ the focused sprout's menu, named after it
```

| Menu | The host puts | The focused sprout adds |
|---|---|---|
| **Croft** (macOS app menu) | About Croft, Settings… `⌘,`, Sprouts…, Check for updates, Services, Hide, Quit | nothing |
| **File** | New Window with Field…, Open Folder…, Open Recent ▸, Close Project, Export Field…, Import… | a section: Farmhand's New Chat; Tend's New File, Save; Pollen's New Request |
| **Edit** | Undo, Redo, Cut, Copy, Paste, Select All, Find (sent to the focused view) | a section: Tend's Go to Line; Farmhand's Edit Last Prompt |
| **View** | Command Palette `⇧⌘P`, File Tree, Dock ▸, Status Bar, Notifications ▸, Appearance ▸, zoom, Enter Full Screen | a section: Farmhand's Session Panel; Graft's Graph |
| **Go** | Back and Forward, Sprouts ▸ (each with `⌘1…9`), Next, Previous and Last Sprout, Projects… `⌘P`, Fields… `⌥⌘S` | nothing |
| **<Sprout>** | the menu itself, named after the sprout, placed after Go | everything else it offers, plus its **switchers** as submenus (Farmhand › Profile ▸ Personal, Work, with a check on the current one) |
| **Window** | Minimize, Zoom, Move Project to New Window, the open windows (with their fields) | nothing |
| **Help** | Croft Help, Keyboard Shortcuts, Show Logs, Report a Problem | "<Sprout> Help", linking to the sprout's own docs |

## What's in each menu

Keys are the defaults on macOS (Ctrl for ⌘ on Windows and Linux); every one can be changed in Keymap. **[sprout]** marks where the focused sprout's section goes. Items in *italics* are greyed out when they don't apply.

### Croft (macOS only)

| Item | Key | Does |
|---|---|---|
| About Croft | | version, the host's license, the installed sprouts and their versions |
| Check for Updates… | | Croft and every sprout in this field; same as Settings › Updates |
| ― | | |
| Settings… | `⌘,` | opens Settings as a tab, on the page last used |
| Sprouts in This Field… | | Settings › Sprouts |
| Keymap… | | Settings › Keymap |
| ― | | |
| Install a Sprout… | | a file picker for `.sprout` files (dropping one on the window does the same) |
| Find Sprouts on the Website | | opens the sprouts website in the browser |
| ― | | |
| Services ▸, Hide Croft, Hide Others, Show All | `⌘H`, `⌥⌘H` | the usual macOS items |
| ― | | |
| Quit Croft | `⌘Q` | asks first if a sprout has running work (a chat that's still working, a request being sent) |

### File

| Item | Key | Does |
|---|---|---|
| New Window with Field… | `⇧⌘N` | a second window, for another field |
| New Field… | `⌥⌘N` | the Set up a field dialog |
| ― | | |
| Open Folder… | `⌘O` | opens a folder as a project in this field |
| Open Recent ▸ | | this field's recent projects, then Clear Recent |
| ― | | |
| **[sprout]** | | Farmhand: New Chat; Tend: New File, Save, Save All; Pollen: New Request; Graft: Clone… |
| ― | | |
| *Close Tab* | `⌘W` | the tab in the main area |
| *Close Project* | | the active project chip |
| ― | | |
| Export Field… | | the export dialog |
| Import… | | a `.croft-field` or a `.sprout` file |

On Windows and Linux, File also gets the Croft menu's items: Settings… `Ctrl+,`, Sprouts in This Field…, Install a Sprout…, and Exit `Alt+F4` at the bottom.

### Edit

| Item | Key | Does |
|---|---|---|
| *Undo*, *Redo* | `⌘Z`, `⇧⌘Z` | sent to the focused view; greyed out if it has nothing to undo |
| ― | | |
| *Cut*, *Copy*, *Paste*, *Delete*, Select All | `⌘X`, `⌘C`, `⌘V`, , `⌘A` | sent to the focused view |
| ― | | |
| Find ▸ | | *Find* `⌘F`, *Find Next* `⌘G`, *Find Previous* `⇧⌘G`, *Replace* `⌥⌘F`, each greyed out where the view doesn't support it |
| ― | | |
| **[sprout]** | | Tend: Go to Line, Comment Line; Farmhand: Edit Last Prompt |

macOS adds Start Dictation and Emoji & Symbols itself.

### View

| Item | Key | Does |
|---|---|---|
| Command Palette… | `⇧⌘P` | commands with `>`, files with no prefix, `@` projects, `#` fields |
| ― | | |
| File Tree | | show or hide (checked when shown); greyed out when the sprout replaces it |
| Dock ▸ | `⇧⌘D` shows a hidden floating dock | Pinned, Floating, Auto-hide (radio and check) |
| Status Bar | | show or hide |
| Companion ▸ | `⌥⌘K` toggles the last one | each companion in the rail (Greenhouse › Devices), Keep Open, Pop Out, Show Companion Rail |
| Notifications ▸ | | Show Notification Center, Do Not Disturb |
| ― | | |
| **[sprout]** | | Farmhand: Session Panel; Graft: Graph, Changes; Tend: Terminal, Problems |
| ― | | |
| Appearance ▸ | | One Dark, One Light, Follow the System; Density ▸ Compact, Comfortable (for this field) |
| Zoom In, Zoom Out, Actual Size | `⌘=`, `⌘-`, `⌘0` | the whole window |
| ― | | |
| Enter Full Screen | `⌃⌘F` | the window; a sprout's own full screen (Bloom's `F`) goes through `ui.setFullScreen`, and `Esc` leaves it |

### Go

| Item | Key | Does |
|---|---|---|
| *Back*, *Forward* | `⌘[`, `⌘]` | through places you moved between, across sprouts: from a Farmhand chat to a diff in Graft, Back returns to the chat |
| ― | | |
| Sprouts ▸ | `⌘1…9` | each sprout in the dock, with a check on the focused one |
| Next Sprout, Previous Sprout | `⌥⌘]`, `⌥⌘[` | in dock order |
| Last Sprout | `⌥⌘;` | the one used before |
| ― | | |
| Projects… | `⌘P` | quick switch with search |
| Next Project, Previous Project | `⌃Tab`, `⌃⇧Tab` | through the chips |
| ― | | |
| Fields… | `⌥⌘S` | the field switcher; fields open in another window are marked |

### <Sprout>

Everything comes from the sprout ([Farmhand's](../02%20-%20Sprouts/05%20-%20Farmhand.md) is listed below), and the host adds the same last section to every sprout's menu:

| Item | Does |
|---|---|
| <Sprout> Settings… | Settings › the sprout's own page |
| Configure Parts… | the Configure parts dialog for this sprout |
| *Restart <Sprout>* | only while one of its parts has crashed |

### Window

| Item | Key | Does |
|---|---|---|
| Minimize, Zoom | `⌘M` | (macOS also adds its tiling items) |
| ― | | |
| Move Project to New Window | | the active project gets its own window, in the same field |
| ― | | |
| Bring All to Front | | |
| the open windows | | "Software — croft", "Streaming — show", with a check on this one |
| ― | | |
| Close Window | `⇧⌘W` | |

### Help

| Item | Key | Does |
|---|---|---|
| Search | | macOS's menu search, which finds any menu item |
| Croft Help | | the docs website |
| Keyboard Shortcuts | `⌘/` | Settings › Keymap |
| What's New | | the release notes for this version |
| ― | | |
| **[sprout]** | | "<Sprout> Help", linking to the docs its manifest names |
| ― | | |
| Show Logs | | the host's and sprouts' log folder |
| Report a Problem… | | an issue form filled in with the versions and sprouts; nothing is sent until you check and send it |

On Windows and Linux, Help also gets About Croft and Check for Updates….

### With no sprout focused

During onboarding, in Settings, or with no sprout installed, there's no sprout menu and the [sprout] sections are empty. Items that need a sprout or a project are greyed out.

## Rules

- **Menu items are commands.** A sprout adds menu items by naming commands it declared ([Plugin Model](03%20-%20Plugin%20Model.md)). So each item shows the key the user set in [Keymap](14%20-%20Keymap.md), and a key changed there changes in the menu at once.
- **It follows focus.** When another sprout is focused, its menu and its sections replace the old ones. With no sprout focused (onboarding, Settings) only the host's menus show.
- **The host's items stay.** A sprout adds a section; it can't remove, rename or reorder the host's items, and it can't add to the Croft, Go or Window menus.
- **One menu per sprout**, with submenus as needed, so the bar never grows past one extra menu.
- **Enabled or not** follows the command's `when` condition: Farmhand › Stop is greyed out when no chat is running.
- **Checks and radios** come from the sprout's state: the current switcher item, a toggle such as Session Panel.
- **Frozen sprouts** keep their menu: choosing an item wakes the sprout and runs the command.

## Per platform

| Platform | How it shows |
|---|---|
| **macOS** | the native menu bar at the top of the screen, through Tauri's menu API. The host rebuilds it when focus changes. |
| **Windows and Linux** | Croft draws its own title bar, so the menu is a **≡ button** at its left. Tapping it opens a dropdown with the same menus as items (File ▸, Edit ▸ … Farmhand ▸ … Help ▸), each opening to the side. Pressing `Alt` shows them as a row in the title bar, and `Alt` plus a letter opens one. Drawn with Camouflage in Croft's look. |

## Contribution

```toml
[[contributes.menus]]
menu = "sprout"                  # sprout | file | edit | view | help
command = "farmhand.newChat"
group = "chat"                   # items in a group are kept together, groups are split by a line
order = 1

[[contributes.menus]]
menu = "sprout"
switcher = "profile"             # a submenu with every item and a check on the current one

[[contributes.menus]]
menu = "view"
command = "farmhand.toggleSessionPanel"
toggle = true                    # shows a check
```

## Farmhand's menu (example)

| Farmhand menu | Key |
|---|---|
| New Chat | `⌘N` while Farmhand is focused |
| Resume a Chat… | |
| Stop | `⌘.` |
| ― | |
| Profile ▸ Personal, ✓ Work, Add a Profile… | `⌃⌥1`, `⌃⌥2` (the user's) |
| Model ▸, Effort ▸ | |
| ― | |
| Review Changes in Graft | |
| Open the Chat in a Terminal | copies `claude --resume <id>` with the profile's folder |

## Open questions

- [x] The host owns the app menu; the focused sprout adds one menu of its own and sections in File, Edit, View and Help (2026-11-28, ADR-51).
- [ ] Should a sprout's menu stay in the bar while it's hidden but has a running task (a chat that waits for you)? For now: no; the dock badge shows it.
