# Navigation refinement: a clear way back from every screen

Status: **approved by Wiki on 2026-12-26 ("Yes to all, add #300"), all six picks taken as written.** Milestone branch `milestone/ux-nav`. Parent #300; tasks N1 #301, N2 #302, N3 #303, N4 #304.

## What Wiki asked

1. Hide the floating sprout button when the active field has one sprout on.
2. Settings, New Field and other pages replace the main view, and it's unclear how to get back.
3. Refine the UX around it.

## What the shell does today (packages/shell, read on `milestone/tend-needs`)

| Screen | How it replaces the main view | Way back today |
|---|---|---|
| **Settings** (12 pages, incl. Sprouts) | `settingsPage` set: `croft-settings` is drawn instead of the stage | a ghost **Close** button at the far right of the page header. No Esc, no Back, no hint of where you came from. Clicking a sprout in the dock also closes it, silently. |
| **First run / Set up a field / Add sprouts / Review / Open a project** (`flow` = first, new) | full takeover (`takeover`) | Back and Cancel buttons at the bottom, in different places per step; Cancel only on some steps; no Esc |
| **New Field…** | the same takeover, from step 2 | as above; Cancel only on step 2 |
| Install review (`flow` = install) | dialog over the field | Cancel button (fine, it's a dialog) |
| Sprout configure, permission prompt, palette | dialogs / overlays | their own close; unchanged |
| Full screen sprout | host exit hint | Esc already works; unchanged |

The title bar, the dock and the project chips stay on screen the whole time, so nothing says "you are in Settings, here is how to leave".

## The refined navigation (one pattern)

**A page header, the same on every screen that replaces the main view:**

- **← Back to <where you were>** at the top left (e.g. "← Back to Tend", "← Back to Graft"; "← Back" when there was none). The label names the place so it's never a guess.
- The screen's **title** next to it; Settings shows **Settings › Sprouts** so the page is clear.
- **Esc** does the same as Back, unless a text field, menu or dialog has it first.
- Back returns to **what was on screen before**: the sprout (and its project) that was focused. Opening Settings from a sprout and pressing Back lands there, not on the first sprout.
- **Settings pages** are not a back stack: the left list switches pages; Back always leaves Settings in one step.
- **Flows** (New Field, Add sprouts, Review, Open a project): the header has **Back** (previous step) and **Cancel** (leave the flow, always shown, except on the first-run welcome where there is nothing to go back to). Same positions on every step. Cancel makes no field (this already holds: the field is made when needed).
- Clicking a **sprout in the dock** or a **project chip** while a page is open still leaves it (as today), and now lands on that sprout.
- The old **Close** button goes away (Back replaces it).

## The floating button

Hidden when the active field has **one sprout on** (one dock item). It shows again at two or more. Nothing else changes: `mod+shift+D` does nothing while it's hidden, and the focus cycle skips it (the region list already comes from what is drawn).

Because the button's picker also held **Add Sprout**, that stays reachable: Settings › Sprouts (Add), the app menu entry, and the palette. (Pick below.)

## Tasks (parent: see issue)

| # | Task | Done when |
|---|---|---|
| N1 | Hide the sprout button with one sprout on | button absent at 0 and 1 dock items, present at 2+; focus cycle and shortcut checked; e2e; Add Sprout still reachable |
| N2 | A shared page header with Back and Esc, used by Settings | Settings shows ← Back to <sprout>, title and trail; Esc and Back return to the previous sprout; Close removed; unit + e2e |
| N3 | Same header and Back/Cancel positions on New Field and the other flows | every step has Back and Cancel in one place; Esc cancels; first-run welcome has neither; e2e for new field |
| N4 | Docs and the screens list | Host Screens and Container notes say how to leave every full-page screen (proposed to the vault notes; docs/design is synced, not hand-edited) |

Order: N1 any time; N2 first of the pattern; N3 uses it; N4 last. Each is a task branch from `milestone/ux-nav`, a squash PR into it, as usual.

## Decisions for Wiki (picks first)

1. **Back label.** Pick: name the place ("← Back to Tend"). Alternative: always "← Back".
2. **Esc.** Pick: Esc leaves a page, unless something inside has it. Alternative: no Esc (button only).
3. **After Back from Settings.** Pick: the previously focused sprout and project. Alternative: always the field's first sprout.
4. **Add Sprout with one sprout on.** Pick: keep it in Settings › Sprouts and the app menu (and palette). Alternative: show the button when there is one sprout but nothing to switch to, only as "Add" (not what you asked).
5. **What counts as "one sprout on".** Pick: dock items (enabled, with a workbench); companions don't count. Alternative: count companions too.
6. **Title bar.** Pick: no change. Alternative: mark the title bar's Settings entry as active while Settings is open.

Not touched: dialogs, the palette, permission prompts, full-screen sprouts.
