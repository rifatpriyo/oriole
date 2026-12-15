# oriole design rules

oriole is calm, quiet and warm: soft ivory on warm charcoal, rounded corners, ivory as the only accent, depth from 1 px edges and small surface steps rather than shadows, and short ease-out motion. When in doubt, choose the quieter option.

The name is always **oriole**, in lowercase, even at the start of a sentence. Never capitalise it in code or CSS.

These rules keep new work in that style. Most of them come from two design skills, adapted to a Windows app with its own identity:

- **Apple Design Skill** by dickwu ([github.com/dickwu/apple-design-skill](https://github.com/dickwu/apple-design-skill), MIT), which reviews a UI through Apple's Human Interface Guidelines.
- **Emil Kowalski's skills** ([github.com/emilkowalski/skills](https://github.com/emilkowalski/skills), MIT), design-engineering rules that are mostly about motion.

`src/lib/design.test.ts` fails the build on the mechanical ones: `transition: all`, ease-in curves, scaling from zero, spinners, the pointing-hand cursor on buttons, and blur.

## Where oriole parts ways with the skills

Both skills were written for other products. Where they clash with oriole or with Windows, oriole wins.

| The skill says | oriole does instead | Why |
| --- | --- | --- |
| Apple: system colours, SF Pro, 17 pt body text, 44 pt targets, title-case labels | oriole's tokens in `app.css`, Segoe UI Variable, 14 px body text, Windows sentence case, targets of at least 32 px | A Windows app with its own identity |
| Apple: no app-specific appearance setting | Keep the theme picker, with Match Windows first | People chose these themes |
| Apple: system window controls and materials (Mica, vibrancy, Liquid Glass) | oriole's own title bar on opaque charcoal. No Mica, acrylic or blur | The palette is exact, and depth comes from edges |
| Translucent bars with `backdrop-filter` | No glass anywhere | Glass never belongs in the content layer |
| Emil: soft shadows instead of borders | 1 px `--border` edges. The dropdown menu is the only surface with a shadow | Thin edges are part of the brand |
| Emil: springs, an animation library, drag gestures, floating toasts | CSS transitions, CSS keyframes, Svelte's own transitions and `flip`, and a few short Web Animations through `play` in `motion.ts` | The Do not disturb dial is the only thing that is dragged, and a floating toast would hide under the native service page |
| Emil: staggered entrances and delight in rare moments | No staggers, apart from the lock screen's first appearance after a launch, the find bar, the notification history, the update popup, the Do not disturb dial, the command palette and the coffee button's card. The welcome grid appears at once | The start screen is seen often, and calm beats lively |
| Apple: spend boldness on one signature element | Loading is shown two ways only: a service's icon **fills with its colour**, and the **ring**, the icon's chat bubble, marks files being saved and update checks | The icon itself says what is loading. Everything else stays quiet |

## Motion

### Tokens (`src/app.css`)

| Token | Value | Use |
| --- | --- | --- |
| `--ease-out` | `cubic-bezier(0.23, 1, 0.32, 1)` | Anything entering, leaving or pressed |
| `--ease-in-out` | `cubic-bezier(0.77, 0, 0.175, 1)` | Something moving from one place on screen to another (rare) |
| `--duration-fast` | 120 ms | Hover, press, and every exit |
| `--duration` | 160 ms | Enters |
| `--duration-theme` | 200 ms | The light/dark crossfade |
| `--duration-fill` | 2000 ms | A service icon filling with its colour on its first load |
| `--duration-hop` | 360 ms | The bounce of a service icon under the pointer |

`--ease-out` shares its name with Tailwind's theme variable. The `:root` value is unlayered, so it wins, and the `ease-out` utility uses the same curve.

### When to animate

- **Never** for rail navigation, switching services or panes, moving the rail to another side, opening or closing Settings and Downloads, or anything else done from the keyboard. These stay instant. The find bar and the notification history are the exceptions, described below. There is no sliding selection marker on the rail. The command palette has one, because its rows are moved through.
- **Hover:** colour only, with plain `ease`. The one exception is a service's icon, on the rail and the start screen. It bounces once when the pointer enters its tile: up 4 px at 106 %, then 1 px past rest at 98 %, then still. Only the icon moves, never the tile, badge or marker. It never loops, and never plays on keyboard focus. Do not disturb, Downloads and Settings are not services, so on hover they keep colour only.
- **Notices, menus and badges:** 120 to 160 ms, ease-out, opacity and at most a few pixels of movement.
- **Rare moments may move more:** unlocking, and turning Do not disturb on or off. Each plays once, when it happens, and never just because the rail appeared. See the two sections below.
- **Theme changes:** a 200 ms crossfade, only when the brightness flips (Paper to a dark theme or back). Dark to dark is instant, and start-up never fades.
- Never animate the size of anything beside or above a service page: the notice strip, the find bar, the history panel. Each frame would resize the native page. Space is taken and released in one step, and only what is inside it moves.

### How

- Exits are faster than enters.
- List the properties you transition. Never `transition: all`.
- Nothing grows from `scale(0)`. Menus start at 95 %.
- Never use `ease-in`. It starts slowly, at the moment people are watching.
- The Do not disturb dial is the one control that is turned, so its knob follows the pointer at once, with no easing.
- Press feedback: tiles scale to 0.97, theme cards to 0.98, buttons to 0.97. Caption buttons only change colour, as Windows' do.
- Hover styles apply only under `@media (hover: hover) and (pointer: fine)`, so a tapped tile doesn't stay lit on a touch screen. Tailwind's `hover:` variant already does this.
- Under reduced motion nothing scales, slides or spins. Opacity changes stay, including the crossfade.

## Loading a service

`src/lib/components/shell/ServiceIconFill.svelte` shows a service opening for the first time, on its rail tile and beside "Opening…" on the start screen.

- It starts on the click, with no delay. The icon turns black and white at 70 % opacity, and a coloured copy rises over it from bottom to top in 2 s.
- The fill is a fixed 2 s, not real progress. It always finishes, even if the service is ready sooner. If loading takes longer, the coloured icon breathes between 100 % and 65 % opacity, and settles at the end of a breath.
- A service that is already loaded, opened before or preloaded, switches at once with no fill. Rust answers that through `is_service_loaded`.
- A failure or a newer click puts the icon back to normal at once.
- Under reduced motion the colour fades in over the same 2 s and then holds still. In a Windows contrast theme the icon keeps its colour.

## The ring

`src/lib/components/brand/ProgressRing.svelte` marks files being saved, on the Downloads tile and in the Downloads list, and an update being checked or installed, in About and in the update popup. Service tiles never use it. It is a round-capped arc travelling around a faint track, in `--primary`. It is always `aria-hidden`; the text or `aria-busy` beside it carries the meaning.

- It fades in after 200 ms, so work that finishes sooner shows nothing.
- Under reduced motion it holds still and pulses its opacity over 1.6 s, so it never looks stalled.
- In a Windows contrast theme it draws in `Highlight`.

## The lock screen

`src/lib/components/lock/LockScreen.svelte` fills the area under the title bar while oriole is locked, and while the first PIN is made. Nothing else is mounted then: no rail, no start screen, no notices. Rust has already hidden every service page before it appears, and shows one again only after it has gone.

**Layout**

- One centred column, at most 320 px wide: the mark at 56 px in a soft halo, a heading with one line of help, four 14 px dots 18 px apart, the keypad, and **Forgot PIN?**
- Behind it, two radial gradients of `--primary` at 10 % and 6 %. They are the only glow in oriole. The second drifts a few percent over 20 s.
- Keys are 64 px circles with a 1 px `--border` and light 24 px digits. Below 610 px of height, keys are 52 px and the mark 40 px, so everything fits a 520 × 440 window without scrolling.
- Say "privacy", never "secure" or "encrypted". It keeps people out of the window, not out of the files.

**Motion**

| Moment | What moves |
| --- | --- |
| First appearance after a launch | The mark rises 8 px over 400 ms, then the heading, dots and rows of keys follow 40 ms apart. Under 700 ms in all |
| Locking again | A 200 ms fade, with the dots rising 6 px |
| A digit | Its dot fills from 0.4 to 1.15 to 1 over 220 ms, and empties in 140 ms. The key flashes `--primary` for 300 ms |
| A wrong PIN | The dots turn `--destructive`, shake for 420 ms, then empty from the right, 40 ms apart |
| A wait | The keypad dims to 40 %. A ring around the mark drains once a second |
| Create to Confirm | The heading and dots slide 24 px over 240 ms. The keypad stays where it is, under the finger |
| The right PIN | The dots merge (260 ms, `--ease-in-out`), a ring leaves the mark (500 ms) as it lifts to 1.06, and the screen clears over 320 ms |
| Hold to reset | `--destructive` sweeps across for 1.5 s, and drains in 200 ms if it is let go |

Under reduced motion there are only fades and colour changes: no shake, slide, ring or lift, and the glow is still. In a Windows contrast theme the glow is gone, and dots and keys use system colours.

## The title bar

`src/lib/components/shell/TitleBar.svelte` is always at the top, in three columns:

- **Left:** the mark, the name and the open pane.
- **Centre:** the search bar.
- **Right:** the Do not disturb countdown, update, history, coffee, a 1 px line, then the window buttons. What comes before the line belongs to oriole, and what comes after it to the window. oriole's own buttons have the caption buttons' size, hover and press, and never their close red.

The sides share what is left, so the search bar sits in the centre of the **window**, not of the gap. It moves over only when the buttons need more than half, as they do in a narrow window with all of them showing.

**The search bar**

- It is a button, 28 px tall and 34 % of the window wide, between 240 and 440 px. It opens the palette, and its own field is never typed in.
- The pane's name shortens first. When the whole bar still doesn't fit, it becomes a 28 px icon button. It never disappears while oriole is unlocked, because it is the only way into the palette. `titleBar.ts` decides, and only when something changes width.
- It shows no keycap, because no shortcut opens it.
- While the palette is open its edge is `--primary` at 40 % and its words fade, because the palette's field has taken over. Pressing it again closes the palette.

Everything but the window buttons is away while oriole is locked.

### Shortcuts

There are two: **Ctrl+F** finds in a page, and **Ctrl+Shift+L** locks oriole. Both work from inside a service's page too, and the page never sees them. Without a PIN, or while oriole is locked, the page keeps Ctrl+Shift+L.

Everything else belongs to the services. Ctrl+K is the quick switcher in Slack and Discord, so the palette has no shortcut on purpose. Don't add one, nor Ctrl+1 to Ctrl+9.

A shortcut is shown as keycaps where its action is: in the palette, beside Lock now in Settings, and as text in the tray menu.

## Cards over everything

The palette, the coffee button's card, the Do not disturb dial and the update popup lie over the rail and the content area, never over the title bar. They work alike (`src/lib/cards.svelte.ts` and `App.svelte`):

- None can float over a service page, because the native page would lie on top. Rust hides the page first, then the card fades in. It fades out first, then the page comes back. The page's bounds never change.
- What was open under it, be it Settings, Downloads, the history or the find bar, stays as it was.
- There is one at a time. Another one's button replaces the card that is there. The first leaves, the second opens, and Rust keeps the page hidden in between, so it never flashes.
- The update popup never replaces a card by itself. It waits until the card has gone.
- Esc closes it, also when the keyboard is still in a page. The keyboard then goes back to where it was, or to the card's button.
- Locking takes it away at once, without a fade, before the lock screen comes.
- The card is at most as tall as the window allows. Its edge is `--border`, it has no shadow, and a 1 px line of `--primary` at 18 % lights its top. The dial has no such line.

## The command palette

`src/lib/components/search/CommandPalette.svelte` goes to any service or account and runs any action. `src/lib/palette.ts` says what it lists and in which order, and is plain functions with tests.

**What it lists**

- Only what oriole has, and only what can be used right now. Each row calls the same function as its button or menu.
- With nothing typed: the services in the rail's order with their unread counts, then the actions. Settings sections, themes, lengths for Do not disturb, adding an account, the bug report, the coffee, update checks, clearing the history and Quit are found by typing.
- The coffee appears only when someone types a word for it, never in the list by itself.
- Unread counts change in place. Rows don't change order under someone's hand, and when the selected one goes away the nearest takes over.

**Ranking**, best first: the label starts with what was typed, a word in it does, its initials match, all the letters appear in order, a keyword matches. Within a rank, what was chosen lately comes first. That is kept in memory until oriole quits.

**Layout**

- 640 px wide at most, in the centre of the window. Its top is 12 % down, between 16 and 96 px.
- A 56 px field, rows of 44 px with a 28 px icon tile, and a 32 px footer that names the keys. Only the list scrolls.
- The matched letters are semibold. In a contrast theme they are underlined.
- One highlight moves between the rows, instead of each row lighting up.
- The pointer selects a row only when it really moves, so a list that scrolls under it doesn't take the selection.

**Motion**

| Moment | What moves |
| --- | --- |
| Opening | The scrim fades in over 160 ms. The card comes 6 px down from the search bar, from 98 %, in 200 ms. The first eight rows rise 4 px, 16 ms apart, and the highlight fades in last |
| Moving | The highlight glides to its row in 140 ms, `--ease-in-out` |
| Typing | The list changes at once. New rows fade in over 120 ms and the card takes its new height in 160 ms. This is the one height that may be animated, because no page is on screen |
| Choosing | The row flashes `--primary` at 10 % for 120 ms, then the card leaves and the action runs |
| Closing | The card fades to 99 % in 120 ms and the scrim in 160 ms |

Under reduced motion everything only fades, and the highlight and the height jump.

## The coffee button

`src/lib/components/support/` draws the button and the card that hangs from it: a bug report, and under it one quiet line about buying a coffee. The report is the main part. It uses the same code as Report a problem in About (`src/lib/report.svelte.ts`).

- At rest the button is a still cup: no badge, no dot, no movement. Its card never opens by itself. The steam drifts up once when the pointer comes, and once in the card after it opens.
- The card is 360 px wide. It hangs 8 px under the title bar, its right edge on the button's, and a small caret points at the button. In a narrow window the card moves in and the caret stays with the button.
- GitHub and email are two equal tiles, and each says whether it needs an account. Lucide has no GitHub icon, so that tile has the bug.
- Once a link opens, the tiles make way for a line that says so, for 1.6 s.
- What was typed isn't lost to a stray click. The first click beside the card only nudges it 2 px, and a second one closes it. Esc always closes it.
- Say exactly what a report includes. When a fact is added in `outside.rs`, the words under the tiles change too.

**Motion:** the card grows from its caret, from 96 % and 4 px up, in 220 ms. Its lit edge draws out from the button. The parts rise 4 px, 30 ms apart, and the coffee follows 60 ms later. It leaves to 98 % in 120 ms. Under reduced motion it only fades, and the steam stays still.

## Accounts

Discord, WhatsApp, Classroom, Slack, Gmail and Outlook can have up to four accounts. Each is a tile of its own with a profile of its own. Someone with one account of everything sees nothing new.

**The chip**

- `src/lib/components/shell/AccountChip.svelte` is a number in a 14 px circle on the lower right of the service's icon, cut out of the logo in the colour behind it. It is muted, and `--primary` on the open tile: it tells accounts apart, and an unread badge must stay louder.
- It shows only while the service has more than one account, then on all of them. It counts positions, so there are no gaps after one is removed.
- It is on the rail, in the notification history and in Settings. Elsewhere the account's name says it: "Gmail 2", or the name people gave it.
- An account has no colour or logo of its own.

**The right-click menu**

- Right-clicking one of those tiles opens a native Windows menu: add another account, and once there is more than one, rename, Outlook's account type and, on the extra ones, remove. It is native because an HTML menu would lie behind the service page. It opens toward the content, like the tooltip. Other services have no menu, and a right click on them does nothing.
- It only starts things. Naming and removing happen in Settings, where there is room to type and to say what will be deleted.

**Settings → Accounts**

- One group per service with a row per account: the icon and chip, the name field, Outlook's account type, and Remove on the extra ones. Add account sits under the rows, and says so when four is the most.
- Removing asks in place, says that the account is signed out and its data deleted, and puts the keyboard on Cancel.
- Coming from the menu, Settings scrolls to the row and puts the keyboard in its name or on its question.

## Do not disturb

`src/lib/components/shell/DndIcon.svelte` draws the rail button. A click opens the dial. A right click opens the quick menu, which is a native Windows menu for the same reason as the accounts'.

- Off is a bell in the muted colour. On is a moon in `--primary` on a 10 % tint, with three small stars at 40 %.
- **Turning on:** the bell swings once and fades (360 ms) as the moon rises 4 px and turns upright (420 ms). The stars appear 60 ms apart, and one ring leaves the tile (500 ms). **Turning off:** the moon sets (240 ms) and the bell settles back.
- A timed one has a 2 px arc around it that drains clockwise, updated once a second through SVG attributes. With no end there is no arc. In the last minute the arc and the moon breathe between 100 % and 60 %.
- None of it plays when the rail first appears, only when it changes.
- Under reduced motion the two icons crossfade and nothing breathes. The arc still drains, because it is information. In a contrast theme the moon and the arc use `Highlight`.

### The dial

`src/lib/components/dnd/` draws it: `DndDial.svelte` is the dial, `DndControls.svelte` adds its buttons, and `DndCard.svelte` is the card. The scale is in `src/lib/dndDial.ts`.

**The scale**

- One turn is everything from 5 minutes to 12 hours, and it isn't even. The first hour takes 40 % of the ring in steps of 5 minutes, up to 4 hours the next 35 % in steps of 15, and up to 12 hours the last 25 % in steps of 30. Short times are the common ones, and they get the room.
- The knob never passes 12 o'clock. At either end it gives 4 px and springs back when it is let go.
- Off, it starts at the last length someone chose. On, it shows the time left and drains. Turning it then takes over, and Update sets the new length. Without an end the ring is full and the centre says On. A time beyond 12 hours, as until tomorrow morning can be, fills the ring too, and the centre says the real time.

**Covering the page**

- It follows the rules for [cards over everything](#cards-over-everything).
- The card takes the corner of the content area nearest to the bell, 16 px from the edges, on every side of the rail. The scrim is `--background` at 55 %, over the content area only. A click beside the card closes it, because nothing is lost.
- The card is 320 px of `--card` with a `--border` edge and no shadow, as the update popup is. Only the knob has a small one, because it is the part to take hold of. In a low window the dial and its buttons lie side by side, so it fits 520 × 440.
- Settings shows the same dial at 176 px, with no card.

**Motion**

| Moment | What moves |
| --- | --- |
| Opening | The scrim fades in over 200 ms as the card rises 8 px from 97 % over 260 ms. The track draws itself in 420 ms, then the arc sweeps to its length in 520 ms with the knob on it. The ticks follow round the clock, 12 ms apart |
| Dragging | The knob grows to 115 % and jumps from step to step, with no delay. A labelled tick brightens for 220 ms as it is passed |
| A press on the ring | The knob comes to the pointer in 180 ms |
| A quick length | Knob, arc and number sweep there together in 360 ms, `--ease-in-out` |
| A choice | The arc brightens, and the card steps back to 98 % in 200 ms. The rail's moon rises as it goes |
| Closing without one | The card sinks 4 px and fades in 180 ms |

Under reduced motion the card and scrim crossfade in 120 ms, and the dial is simply there. In a contrast theme the track is `GrayText`, the arc and the knob's ring are `Highlight` and the labels are `CanvasText`.

### The countdown

`DndCountdown.svelte` is a 26 px pill in the title bar while Do not disturb is on: the moon in a 1.5 px ring, and the time left. Without an end it says On and has no ring. It opens the dial.

- It opens from the window buttons' side in 240 ms and closes in 200 ms. After that it holds still. The digits change every second **without any animation**, because it is always in view. In the last minute they turn `--foreground`.
- It ticks with the wall clock, together with the rail's arc and the dial, and counts from the end time instead of counting down a number. While the window is minimised or in the tray it stops, and it is right again as soon as it is seen.
- Like the caption, it dims while oriole is in the background. It isn't there while oriole is locked.

## The find bar

`src/lib/components/shell/FindBar.svelte` opens with Ctrl+F above the page of the open service. `src-tauri/src/find.rs` does the searching with WebView2's own find.

**Layout**

- A strip 44 px tall on `--card` with a `--border` edge below, or 40 px when the window is under 600 px tall. It sits under the title bar and any notice, and beside the rail.
- From left to right: the service's icon, the search field (160 to 420 px), the count, Match case and Whole word, previous and next, and close at the far end. Below 520 px of its own width, the two options fold behind one button and open inline.
- It **pushes the page down** instead of floating. A service page is a native window in front of everything the shell draws, so anything over it would be hidden. The strip is a grid row above the measured area in `ContentArea.svelte`, so the page's bounds follow by themselves.
- Messages take the count's place, in words: "Waiting for Slack to load…". There is never a dialog.
- The highlight colours belong to the browser engine. oriole doesn't change them, and adds nothing to the page.
- It is hidden while Settings, Downloads or the start screen shows, and comes back with the same term.

**Motion**

| Moment | What moves |
| --- | --- |
| Opening | The contents settle from 6 px above, 24 ms apart. The search icon tilts 6° once, and the edge draws out from its centre over 240 ms |
| A new count | The old number leaves upwards and the new one comes from below, 4 px in 120 ms |
| Nothing found any more | "No matches" fades in and the field nudges sideways once, not on every keystroke |
| Next or previous | The chevron leans 2 px its way, and the field's edge flashes `--primary` |
| Another service | The icon and the placeholder crossfade |
| Closing | The contents fade in 120 ms, then the page moves back up in one step |

## The notification history

`src/lib/components/history/` draws the last 50 notifications. `src-tauri/src/history.rs` keeps them, in memory only.

**The button**

- It shows two chat bubbles (Lucide's MessagesSquare), and the empty panel shows the same. It isn't a bell, because the bell is Do not disturb's.
- The count is a `--primary` pill that stops at 9+. It pops in, then rolls as it changes, and the bubbles swing 6° once from the front one's tail, like a nudge. Do not disturb keeps them still. Opening the panel lifts them 2 px and sets them down in 300 ms.

**The panel**

- 360 px on the right of the content area, full height, on `--card` with a `--border` edge on its left. Like the find bar, it takes its space from the page. With the rail on the right it sits between the page and the rail. The find bar spans only the part to its left.
- If that would leave the page less than 420 px, the panel covers the content area instead and Rust hides the page, as it does for Settings. Opening a service, Settings or Downloads then closes the panel.
- A row is at least 56 px: the service's icon with a 6 px unread dot, the sender and the time, then two lines of the message. Without previews it names the service and says "New message" or "New email". A small moon or crossed-out bell says why there was no banner.
- It isn't modal. The arrow keys, Home and End move between rows, Delete dismisses one, and Esc closes it and goes back to the button.
- Say what is true: the last 50, cleared when oriole quits. Never call them private or encrypted.

**Motion**

| Moment | What moves |
| --- | --- |
| Opening | The header settles from 6 px, then the first eight rows from 12 px, 28 ms apart. Under 420 ms in all. The edge draws from top to bottom |
| A new entry | It opens from its top edge over 220 ms while the rows below glide down, and its dot pops once |
| Dismissing | The row slides 24 px to the right in 180 ms, then the gap closes |
| Clear all | Rows leave from the bottom up, 20 ms apart, then the empty state fades in |
| Another filter | The list crossfades in 120 ms, and the tint slides to the new pill |
| Closing | The contents fade in 120 ms, then the page gets its width back in one step |

Under reduced motion both have only fades and colour changes. In a contrast theme they use system colours, with `Highlight` for the dot, the count, pressed options and the chosen filter.

## The update popup

`src/lib/components/updates/UpdateDialog.svelte` shows what's new in a version that is ready, and is the only place that installs it. `src-tauri/src/updates.rs` checks for it and decides when it may open.

**Covering the page**

- It follows the rules for [cards over everything](#cards-over-everything). When oriole locks, it comes back after unlocking.

**A calm moment**

- It never interrupts. It opens only when someone comes back to oriole: the window becomes active or returns from the tray, then 600 ms pass.
- Not while oriole is locked or asking for a new PIN, not during Do not disturb, not while another card is open, not for a skipped version, and not again after Later until the next weekly check.
- An update found while oriole is in use shows only the title bar's button. Found while oriole is in the tray, it raises one banner per version.
- A check that finds nothing, or fails, shows nothing at all.

**Layout**

- The scrim is `--background` at 72 %, flat, without blur. Clicking it does nothing, because a stray click is not an answer.
- The card is `--card` with a `--border` edge and no shadow, at most 460 px wide. A 1 px line of `--primary` at 18 % lights its top edge.
- The mark, the version and the date come first, then New, Improved, Fixed and anything else. Only the notes scroll, under 16 px fades that appear where there is more. The buttons never move.
- In a low window the header lies on its side, so the notes keep their room at 520 × 440.
- The download takes the buttons' place, at the same height. From then on Later, Skip and Esc do nothing.
- Release notes are data, never HTML. `releaseNotes.ts` turns Markdown into plain words.

**Motion**

| Moment | What moves |
| --- | --- |
| Opening | The scrim fades in over 200 ms. The card follows 40 ms later from 12 px and 97 %, over 280 ms. The mark hops once and its sparkle turns 12°. The header settles 40 ms apart, then the first eight lines of the notes 28 ms apart. All of it takes about 600 ms |
| Update now | The buttons and the progress crossfade in 160 ms |
| Closing | The card fades to 98 % in 120 ms and the scrim in 160 ms, then the page comes back |

Under reduced motion everything only fades. In a contrast theme the card is `Canvas` with a `CanvasText` edge, and the version, the dots and the progress are `Highlight`.

**The title bar's button**

- It is there only while an update is waiting, isn't skipped, and oriole is unlocked.
- It opens from 0 to 46 px wide once, its icon rises 4 px and its dot pops. After that it holds still: no pulse, no loop, nothing that asks again. Only the title bar is HTML all the way across, so this and the countdown are the only widths that may animate.

## The support link

- It is in two places: the last thing in About, and the lower part of the coffee button's card. People see it **only when they ask for it**.
- It never opens by itself, and never shows a badge or moves at rest. It never appears on the rail, the start screen, the lock screen, the update popup, What's new, the first run, a banner or the tray.
- It stays quiet: a sentence or two, a ghost button, and a line that says it is optional. No badge, heart, exclamation mark or amount. The button is never `--primary`. In the card, the cup and a 5 % tint may be.
- Its one flourish is the cup. In About it rises 2 px when the pointer is on it, and in the title bar its steam drifts.
- Don't make it louder.

## The rail

The order is Discord, WhatsApp, Classroom, Slack, Microsoft Teams, Gmail, Outlook, then Messenger if it was added, and Telegram always last. Outlook can be removed in Settings. `Service::ALL` in `services.rs` is its only source. The group at the end is Do not disturb, Downloads, Settings. A service that was just added fades in from 90 % over 160 ms.

The rail sits on the left, top, right or bottom of the window, chosen in Settings and applied through `data-rail` on `<html>`. The title bar is always at the top.

- Its contents, their order and its place in the DOM are the same on every side, so Tab order never changes.
- Its 1 px edge always faces the content. The selected marker sits in the outer gutter, on the window's edge. Tooltips open toward the content.
- On the top and bottom the services scroll sideways, with an ordinary mouse wheel too, and Do not disturb, Downloads and Settings stay at the far end.
- Moving the rail is instant. The content area can move without changing size, so `App.svelte` reports its bounds again for the native service page.

## The unread dot

While any service has something unread, a dot sits on the lower right of the taskbar icon and on the corner of the tray icon.

- It is amber, `#F5A524`, with a thin charcoal outline, `#1C1916`, so it shows on light and dark taskbars. It is the same in every theme, because the taskbar follows Windows, not oriole.
- It is drawn in Rust (`src-tauri/src/taskbar.rs`), not from a token or an image file. Windows takes the overlay as an icon from native code, so nothing in the page can draw it.
- It says only that something is new. Counts stay on the rail and in the tray tooltip. It never blinks, and the taskbar button never flashes.

## Pointer and shape

- Buttons use the arrow cursor, as Windows does. The pointing hand is for links only. A busy tile shows `progress`.
- **Concentric corners:** when a rounded shape sits 8 px or less inside another, its radius is the outer radius minus the gap. Theme previews use `calc(var(--radius) - 8px)` inside 8 px of card padding; menu items use `--radius-lg` minus the menu's 4 px padding.
- Icons are Lucide at `strokeWidth` 1.75 above 16 px and 2 at 16 px and below.

## Type

| Token | Size | Use |
| --- | --- | --- |
| `--text-title` | 30 px | Pane titles |
| `--text-display` | 24 px | The welcome heading |
| `--text-wordmark` | 20 px | The name in About |
| `--text-heading` | 16 px | Section headings |
| `--text-body` | 14 px | Body text, labels, the title bar name |
| `--text-secondary` | 13 px | Help text, group headings |
| `--text-caption` | 12 px | Meta lines, column labels |
| `--text-badge` | 11 px | Unread counts |

- Tracking: −0.02em at 20 px and above, 0 below.
- Line height: 1.2 for headings, 1.45 for body text.
- `h1` and `h2` use `text-wrap: balance`. Help paragraphs use `text-wrap: pretty` and stop at `65ch`.
- Sentence case everywhere, including group headings. No uppercase labels.
- A long file name loses the middle of its stem and keeps its extension.

## Colour

- Use tokens only. The Windows close-button red in `TitleBar.svelte` is the one raw colour in a component.
- Small muted text (12 to 13 px) reaches 7:1 on the background and on cards in oriole and Paper. `themes.test.ts` checks it.
- When oriole is in the background, the title bar dims to `--muted-foreground`, as Windows' own captions do.

## Behaviour

- A switch changes on the click and its save is queued (`src/lib/saveQueue.ts`). Clicks are never ignored. A failed save rolls back only that switch.
- A successful download's toast leaves after 8 s, paused while it is hovered or focused, and while oriole is not the active window. A failure stays until it is dismissed.
- oriole's own links are fixed in Rust (`src-tauri/src/outside.rs`). The shell asks for one by name and never passes a URL.
- The first automatic update check comes 90 seconds after the first launch of the version that adds it, then every 7 days.
- Errors say what went wrong and how to fix it, using names people see on screen. A failed load offers Try again.
- Nothing the shell draws may float over a visible service page. Anything new near the content area must **take space** from it, as a row or column beside the measured area in `ContentArea.svelte`, or cover it while Rust hides the page.
