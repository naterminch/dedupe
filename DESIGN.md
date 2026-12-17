# Design system

The GUI is a Native Shell (nsh) Rust app. It uses one visual language on every
desktop platform: **Liquid Glass** over a live ambient canvas. `nsh-base`
supplies behaviour without a look; everything visual is the app's own and lives
in two places:

- `src/ui/palette.rs` — the only file with raw colour literals, and the scales.
  Semantic colour roles (each with a light and a dark value), glass tints,
  specular and shadow constants, `text`, `faces`, `radius`, `space` and `size`
  scales.
- `src/ui/widgets.rs` — the app's `ui` layer: the only module that imports
  `nsh_base` controls or writes a colour, radius, shadow or font size. Feature
  files (`root`, `shell`, `results`, `compare`, `settings`, `history`) compose
  these and layout primitives, passing meanings (`BadgeTone`, `Decision`, `Ink`,
  enabled/active flags), never looks:
  - text roles: `heading`, `section_title`, `panel_title`, `name`, `body`,
    `amount`, `figure`, `caption`, `description`, `field_label`, `wordmark`,
    and `title_block` (a luminous accent capsule, a title and its line);
  - buttons: `primary_button`, `secondary_button`, `icon_secondary_button`,
    `ghost_button`, `danger_button`, `quiet_button`, `icon_button`,
    `icon_ghost_button`, `rail_button`, `row_button`, `row_icon_button`;
  - choices and inputs: `segmented` (and `segmented_names` for names known
    only at run time), `icon_segmented`, `radio_segmented`,
    `option_select` + `dropdown_trigger`, `number_field`, `field`,
    `toggle_switch`, `tick` (the "Delete" checkbox), `scrubber`;
  - surfaces and regions: `ground`, `side_pane`, `status_strip`, `card`,
    `notice`, `error_notice`, `tile` + `live_tile`, `list_row`, `disclosure`
    (with an optional action beside its trigger), `alert_dialog`,
    `window_sheet`, `action_bar` + `action_group`, `divider`;
  - media and status: `preview_frame`, `preview_image`, `clip_glyph`,
    `kind_preview`, `press_to_play`, `video_player`, `viewer_frame` +
    `viewer_image`, `synced_player`, `progress_bar`, `badge`
    (`BadgeTone::Kind(Kind)` for a dyed kind tag, `Overlay` for media
    readouts), `keeper_badge`, `glyph`, `logo`, `hint`, `error_caption`;
  - the luminous marks: `settled_badge`, `turning_ring` (the progress ring),
    `rail_marker` + `move_rail_marker`, `settle_transition` (the liquid
    dissolve when a clean-up ends), `theme_wave` (the light/dark ripple), and
    `register_faces`, which hands the bundled face to the text system at
    start-up;
  - motion helpers: `entering`, `fading_in`, `arriving`, `count_up`;
  - `drop_sheet`, the answer to folders dragged over the window.

## The style: Liquid Glass over an ambient canvas

The window sits on a full-bleed, slowly moving field of colour
(`assets/shaders/liquid_backdrop.wgsl`): airy sky, lilac, mint and blush pools
in light mode; deep midnight blue with saturated indigo, cyan, violet,
magenta and amber glows in dark mode. A static three-stop gradient sits beneath
it as a fallback for machines without a GPU shader. The field is decorative
(`BACKDROP_TEST_ID`), takes no pointer, is clipped to the window, and pauses
when reduced motion is on.

Every surface floats on that field as glass in one of three material tiers,
with named blur/saturation constants (`palette::glass`):

- **Sheets** — cards, side panes and the status capsule: a translucent
  semantic tint (`CARD`, `SIDEBAR`), `backdrop_blur`/`backdrop_saturate` at the
  sheet tier, `glass_effect(GlassEffect::Regular)`, `GLASS_TINT`, a hairline
  sheet edge (`BORDER`) and `rest_shadow` with a white top specular inset.
- **Floating surfaces** — dialogs, popups, menus, tooltips, toasts and the
  drop sheet: the denser `FLOATING` tint, the float tier blur, a firmer
  `CONTROL_BORDER` rim and `float_shadow`.
- **Controls** — buttons, fields, select triggers, rail slots: the control
  tier blur, native `Regular.interactive()` inside for buttons, an inset field
  tint (`FIELD`) or `PANE`, a visible `CONTROL_BORDER` edge and
  `control_shadow`. Quiet/ghost actions, tiles, rows, notices, segmented
  grooves, ticks and previews are flat translucent tints with a rim and no
  nested blur, so a control inside a card never becomes glass on glass.

Native `glass_effect` is drawn by macOS 26+; `glass_tint_color` always
receives the low-alpha `GLASS_TINT`. Windows draws the CSS backdrop blur
through DWM. Linux GTK 4 does not implement `backdropFilter` or native glass:
there the same translucent tints, hairlines, specular highlights and shadows
sit directly on the normalised ambient canvas — legible, though frosted blur
is macOS/Windows only. No platform-specific layout fork exists.

The ambient shader normalises its five colour pools before washing the canvas
and keeps the dark field under a low luminance ceiling, so text drawn directly
on it keeps contrast in both appearances. Both primary and destructive button
gradients are darkened at every stop to carry white labels at 4.5:1 or better;
hover darkens slightly (`brightness(0.96)`) instead of brightening.

The type voice is Inter (bundled, Regular/Medium/SemiBold) for every
word. Headings are semibold and tight; the answer figure is the largest,
heaviest number on screen. There is no decorative text or glyph iconography:
the app's own marks are drawn shapes.

- every page's title row starts with a small luminous blue capsule in the
  margin beside the title, drawn down as the page arrives;
- the active page's slot on the rail is a blue glass pill with a white glyph,
  and the rail edge carries a glowing blue marker that travels to the new slot;
- a running scan shows a circular progress ring turning slowly in accent blue
  beside its progress. It only ever appears turning, so an open ring always
  means work in progress;
- a clean-up that went through ends in a settled circular check badge: a blue
  gradient glass disc with a bright rim, inner ring and white tick, with a soft
  glow ripple as it lands. Round and ringed, so it never reads as a checkbox.

The marks are decorative and hidden from screen readers; the words beside them
carry every meaning. Inter is SIL OFL 1.1 (`assets/fonts/OFL.txt`).

Each screen answers one question with its largest element:

| Screen | Question | Answered by |
| --- | --- | --- |
| New scan | What will this scan look at, and how will it decide? | The setup form: folders, what to find, keep rule, similarity, where deletes go, video support; **Scan** is the one blue primary action in the title row |
| Review duplicates | How much space can I get back, and which copies go? | The **Reclaimable** figure (40 pt semibold, accent blue) beside the title — the ticked copies, the same set Delete counts, with "of N found" under it while the two differ — then one glass card per group with the keeper (a green "Keeping" badge, why it stays beside it as a caption) and the other copies with a "Delete" checkbox, ticked (amber) when marked to go. Once a delete clears every group the figure reads **Freed** for a permanent delete, **In the trash** for a trashed one (with the way to the space back under it), and a card says where the copies went, with the settled check badge beside it |
| Cleanup findings | What did the cleanup scan find, and how much space does it hold? | The same title row and figure; one toolbar (Delete N, or Remove metadata for photo metadata; Export report…); the findings as one glass list |
| Compare copies | Which of these copies should stay? | The two copies themselves, side by side at the same zoom over a details table that sets what differs in ink and names the copy with **More detail** (or the **Longer** clip); the group's share of Reclaimable is the figure, moving as the keeper and the ticks do |
| Settings | What does each default do? | Two columns: each section's title and purpose beside a glass panel of rows that say what they change |
| History | What did dedupe change, and what can come back? | One glass card of runs, newest first: what happened over when, where and what is back, its size on the right edge, and **Put back…** or the reason there is no way back. Put back… opens a confirmation that lists, file by file, what comes back and what cannot, and why |

## Tokens

| Role | Light | Dark | Used for |
| --- | --- | --- | --- |
| `BACKGROUND` / `BACKGROUND_A` / `BACKGROUND_B` / `BACKGROUND_C` | cool pearl `#dfe9f8`, sky `#d4e6ff`, lilac `#f2dff6`, mint `#d6f4ee` | midnight `#060b1c`, navy `#081a3d`, indigo `#210f46`, teal `#073447` | the static gradient under the live backdrop shader |
| `SIDEBAR` | white 36% | white 7% | floating glass panes: folder pane, settings nav, status pill, rail dock |
| `CARD` | white 47% | cool navy 44% | cards, dialogs, menus, previews and larger glass surfaces |
| `PANE` | white 33% | white 8% | member tiles, raised chips, hovered rows |
| `ELEVATED` | white 58% | white 16% | one step above a pane; active nav pill |
| `INSET` | ink blue 9% | black 28% | segmented groove, progress rail, empty preview boxes |
| `FIELD` | white 38% | deep navy 33% | text fields, number inputs, select triggers |
| `FLOATING` | white 61% | navy 64% | dialogs, popups, toasts and drop sheet |
| `BORDER` | navy 18% | white 19% | sheet hairlines, pane outlines; the inset shadow adds the specular highlight |
| `HAIRLINE` | ink blue 10% | white 9% | rules inside a card |
| `CONTROL_BORDER` | navy 38% | white 28% | firmer edge on fields, select triggers, chips and floating glass |
| `TEXT` | deep navy `#0b1224` | near-white `#f5f8ff` | reading ink |
| `PRIMARY` | `#0066d6` | `#0a84ff` | switch-on track, progress bar, scrubber fill |
| `PRIMARY_TOP` / `PRIMARY_BOTTOM` | `#1d74dc` / `#005fc9` | `#2270d2` / `#0a63cf` | primary glass gradient; both stops carry white labels at 4.5:1+ |
| `ON_PRIMARY` | white | white | label on primary and switch knobs |
| `MUTED` | slate `#45506a` | cool grey `#b3bed6` | secondary copy, 4.8:1+ even directly on the normalised canvas |
| `ACCENT` / `ON_ACCENT` | `#0066d6` / white | `#4da9ff` / white | answer figure, focus ring, luminous marks, selected rail slot |
| `KEEP` / `KEEP_WASH` / `KEEP_INK` | `#18a558` / green 17% / `#0b6436` | `#3dd68a` / green 16% / `#a7f3c4` | keeper's edge, badge and words |
| `SELECT` / `SELECT_WASH` / `SELECT_INK` / `ON_SELECT` | `#ff9500` / amber 16% / `#8a4f00` / `#3a2200` | `#ffb340` / amber 16% / `#ffd699` / `#3a2200` | ticked copy's edge, badge, words and dark check glyph |
| `DANGER` / `DANGER_TOP` / `DANGER_BOTTOM` / `ON_DANGER` / `DANGER_TEXT` | `#ff3b30` / `#d93025` / `#b91c14` / white / `#a51717` | `#ff6961` / `#d92d24` / `#b3221a` / white / `#ff8a80` | error edges, destructive gradient (4.5:1+ with white labels) and visible error copy |
| `SCRIM` | navy 30% | black 63% | behind a dialog |
| `GLASS_TINT` | white 8% | blue 6% | subtle native-glass tint passed to `glass_tint_color` |
| `OVERLAY` / `ON_OVERLAY` | dark navy 80% / white | dark navy 83% / white | media readouts such as the compare zoom badge |
| `AI` / `FUJI` / `YAMABUKI` / `ASAGI` / `SAKURA` / `NEZUMI` | translucent blue / violet / gold / teal / pink / grey wash + deep ink | same hues, dark glass washes + bright ink | file kinds and cleanup finding kinds only |
| `glass::{SHEET,FLOAT,CONTROL}_{BLUR,SATURATE}` | sheet 26/1.55, float 30/1.6, control 16/1.45 | same | the only blur/saturation pairs used by glass |

A wash is a backing, never a label colour: words on `KEEP_WASH` take
`KEEP_INK`, words on `SELECT_WASH` take `SELECT_INK`. A member tile itself is
neutral (`PANE`); only its edge and its badge carry the hue, so a group of five
reads as five tiles with two marks rather than five coloured blocks.

Scales are finite:

- `text::{CAPTION, BODY, TITLE, HEADING, FIGURE}` = 12, 14, 16, 28, 40 pt.
  One page title per screen (`heading`, Inter SemiBold, −0.6 pt tracking);
  `figure` is reserved for the answer figure (Inter SemiBold, tabular digits).
  Text is set in points and the engine applies the user's text size to all of
  it. `faces::SANS` names the family; the ground sets it for everything under
  it.
- `radius::{CARD, CONTROL, INSET}` = 24, 16, 10: glass sheets are softly
  rounded, controls are pills or near-pills, and anything inset inside a card
  or control takes the smaller concentric curve. `rounded_full` is for the
  switch, chips, progress rails, scrubber thumb and circular marks.
- `space::{XXS..XXL}` = 2, 4, 8, 12, 16, 24, 32, and `MA` = 32, the margin
  either side of the work area and a settings page.
- `size::{CONTROL, COMPACT}` = 32, 26 pt. Every button, field, select and
  segmented track in a row is `CONTROL` tall, so toolbars line up by
  construction; a member's tick and row actions are `COMPACT`.

## Surfaces

Frosted glass on a live colour field. A `card` is the shared sheet recipe:
translucent `CARD`, a hairline `BORDER` plus specular inset, continuous 24 pt
radius, the sheet tier blur, `glass_effect(Regular)`, `GLASS_TINT` and the
soft rest shadow. Dialogs, popups, tooltips, toasts and the drop sheet take the
denser `FLOATING` tint, a firmer rim and the deeper float shadow. Side panes
are free-standing glass sheets with their own border and shadow. The rail is a
narrow glass dock; the status line is a slim glass capsule with full rounding.
Tiles, rows, notices, ticks and segmented grooves are flat translucent tints
inside their parent sheet, with no blur of their own. Only `divider` rules are
flat hairlines.

Segmented controls are one glass silhouette: `segment_track` is an `INSET`
groove a control tall; the chosen segment is a translucent `CARD` pill with a
`BORDER` edge and ink label, the others sit in the groove in `MUTED`. The keep
rule, the sort, the layout and every settings choice use it. Twelve scan types
do not fit one, so "What to find" is an `option_select`.

## Layout

- Shell: the window's ambient ground is padded by 12 pt and spaces its regions
  by 12 pt. A 56 pt glass icon dock (Home, History, Settings, and the theme
  switch at its foot) sits at the leading edge; the main workspace opens with a
  264 pt glass folder pane, separated from the results by a 12 pt gutter. The
  pane opens with the product's mark and name; each folder row is the folder's
  name over its full path, cut from the front so the distinguishing end stays.
- Work area: the page keeps its own `MA` margins; every screen opens with the
  same title row — `title_block`: the luminous capsule, the `heading` and one
  `description` line under it; the screen's action or figure at the far edge —
  so starting a scan changes the content under a header that stays put.
- A slim floating glass status capsule sits under the workspace only (History
  and Settings own their whole page), showing the current phase on the left and
  scan counters on the right. Its left text exposes a `Status` role and
  truncates instead of colliding with the counters.
- New scan: a single glass card of labelled rows (148 pt label column, controls
  on one line down the card), every rule's explanation on the page rather than
  in a tooltip. The keep, similarity, delete and video rows appear only for a
  duplicate scan. At the default 1120×640 window the whole form fits at the
  default text size; larger text scrolls rather than squeezing the rows.
- Results: the title row with the Reclaimable figure; an action toolbar (Back,
  Delete / Move / Link, Clear selection, Restore from trash or Move back |
  Consolidate, Export report…, expand, collapse); a list toolbar (sort, layout);
  then one glass card per group. The keep rule and the similarity floor belong
  to the scan and live on New scan only: on this page they would re-pick every
  keeper and drop the user's ticks. With no group left only Back stays, and the
  list shows the cleared card (what went, where to, Scan again, and Restore from
  trash or Move back while that clean-up can still come back) or
  "No duplicates found" for a scan that found nothing.
- What happens to the ticked copies is chosen in the confirmation, where the
  plan is on screen: a `radio_segmented` of **Delete** (trash or permanent, per
  the setting), **Move to folder** (the CLI's `--move-dir`) and **Hard link**
  (`--hardlink`). The choice is remembered, and the toolbar button names it
  (`Delete 5 (12 MB)`, `Move 5 (12 MB)`, `Link 5 (12 MB)`), so the button and
  its dialog always make the same promise. Move asks for its folder inside the dialog, as
  Consolidate does; Hard link marks the groups it cannot link (similar, not
  identical) in the plan instead of hiding them.
- Cleanup findings: the title row, then one action bar — the act on the
  findings (Delete N per the trash setting; Remove metadata for Photo
  metadata; nothing for Duplicate folders, which stay report-only like the
  CLI) and Export report…. The act opens an `alert_dialog` that lists the
  first items, counts the rest, and names what a protected folder keeps.
- Export report… opens the system save dialog with JSON, CSV and HTML types;
  the chosen extension picks the format, the same writers as `--json`,
  `--csv` and `--html`.
- History: the title row (capsule, "History", a line counting the runs), then
  the runs as one glass card of rows split by hairlines, as the findings are.
  A row is the run in words ("Moved 12 duplicate copies to the trash") over a
  caption of when ("Today, 14:03"), the scanned folders and what is back; its
  size in `amount` on the shared right edge; then a secondary **Put back…**, or
  a caption saying why there is no way back ("Deleted for good", "Hard links
  stay", "Put back from the Trash" where the OS gives apps no trash restore).
  No figure: the blue answer belongs to a clean-up, and this page answers with
  the list. **Put back…** reads the disk and the trash first, then opens an
  `alert_dialog` with two sections under field labels, "Comes back · N" and
  "Can't come back · N": each file's name over its folder and what happens to
  it, its size, and for a file that comes back a quiet **Leave it** / **Put back
  too**. The commit is a primary **Put back N**, not a danger button: nothing is
  destroyed, and nothing is overwritten. Undo on the results page runs the same
  restore for the session's last clean-up without the dialog.
- Settings: a 200 pt glass nav, then sections split by full-width rules: a
  240 pt label column (title and purpose) beside a glass panel whose rows show
  their own descriptions.
- Compare: a `window_sheet` over the whole window (the same ambient ground, no
  rail, no folder pane: the pictures get the width). The title row ("Compare
  copies", the group's kind and copies, the group's Reclaimable figure); one
  toolbar — Previous group / Next group with "Group 2 of 7", then Zoom out /
  Fit / 100% / Zoom in for photos or Play both, a scrubber and the time for
  clips, then, in a group of three or more, a `segmented_names` of the copies
  that can sit beside the keeper, and Close. Under it one glass card: two
  `live_tile` panes, the keeper on the left, each with its name, its decision
  (the list's own `decision_mark` and Keep this one instead) and a
  `viewer_frame`; then a rule and the details, each line's name in a 120 pt
  middle column with the left copy's value running toward it from the left and
  the right copy's from the right. The details scroll past 168 pt so the panes
  keep the window. One lens drives both panes: zoom as a multiple of "fit" and
  the centre as fractions of the picture, so copies of different sizes show
  the same region; limits and 100% are read against the keeper's pane.

## Interaction states

`nsh-base` draws no pressed, focused or disabled appearance, so every control
carries all three:

| State | Look | Where |
| --- | --- | --- |
| hover | one surface step up (`PANE` → `ELEVATED`), a slightly darker tinted fill (`brightness(0.96)`) so labels keep contrast, or a soft row wash | `.hover(..)` on each control |
| pressed | scale 0.94–0.97 and a dimmed or settled fill; native interactive glass also swells under the pointer | `.active(..)` |
| keyboard focus | 2 pt `ACCENT` outline offset 2 pt, only after the keyboard moved focus; fields and number fields add a focus ring around their frame | `.focus_visible(focus_ring)` / `focus_within` |
| disabled | 45% opacity | `.disabled_style(..)` |
| selected | the lifted translucent `CARD` segment, or the blue glass rail slot with a white glyph | `selection(..)` / static style computed from the owner's value |

Small icon targets (26 pt) also take `.hit_slop(EdgeInsets::all(px(4.0)))`.
Selection is not a state style: a chosen segment or nav item is a static style
computed from the owner's value, so it survives rebuilds.

## Motion inventory

Control durations are tokens in `widgets::timing`: `FAST` (150 ms) for a
control answering the pointer, `BASE` (180 ms) for a look change, `SLOW`
(240 ms) for a surface arriving. The larger signature motions below are named
constants beside their builders (`STROKE_MS`, `ARRIVAL_STAGGER_MS`, `SETTLE_MS`,
`THEME_WAVE_MS`, `SPINNER_TURN_MS`, `SWEEP_MS`, `FIGURE_COUNT_MS`). Every
duration goes through `widgets::motion(ms)` or an nsh motion spec, which reads
the platform's reduce-motion preference reactively and lands at 0 when it is
on.

Arrivals use nsh's motion presets through two helpers: `widgets::entering()`
(fade while rising 24 pt, 450 ms) for a whole page, and `widgets::fading_in()`
(fade only, 300 ms) for anything that must not move under the reader. Both are
created where the pane is built, so a pane that mounts again plays again, and
nsh lands them at their end state when reduce-motion is on.

| Change | Tool | Tokens |
| --- | --- | --- |
| Page switch (workspace ⇄ History ⇄ Settings) | `entering()` bound to the page | `FadeInUp`, 450 ms |
| New scan page appearing | `entering()` | `FadeInUp`, 450 ms |
| Results list rebuilt (filter, delete, Show more) | `fading_in()` on the list | `FadeIn`, 300 ms |
| A scan landing: its group cards | `arriving(order)` on each card instead of the list fade: fade + settle 12 pt, each a beat after the one above, the eighth and later together; once per scan (`scan_gen`), never on a page coming back | 320 ms out-expo, 40 ms apart, ≤ 280 ms delay |
| A scan landing: the Reclaimable figure | `count_up()`: the figure counts from 0 to its value frame by frame, once per scan; every tick after that moves it at once | 700 ms out-expo |
| Button hover | colour, brightness or opacity transition, ease-out | `BASE` |
| Button press | dim and sink to scale 0.94–0.97, transitioned; interactive native glass swells | `FAST` |
| Segment picked (keep rule, sort, layout, settings) | colour transition on each segment | `FAST` |
| Rail slot and settings nav moving | background transition / tab indicator; the rail's glowing capsule marker is drawn down when the rail first shows, then travels to the new slot on a page change, drawn out long mid-way | `BASE` / `FAST`; marker 360 ms out-expo |
| Running head drawn (every title row as it mounts) | `ScaleY` 0→1, `TranslateY` −8→0, fade | 360 ms, out-expo |
| Scan running | the progress ring turns, linear and endless, on a part of the card the progress ticks never rebuild | 1400 ms a turn |
| Scan phase that cannot count (listing folders, finishing) | a blue capsule a quarter of the groove long is carried across it, again and again, in-out ease; the bar rebuilds only when its fill moves, so the sweep never restarts on a tick. Reduce-motion: a faint full line | 1500 ms a pass |
| A folder added to the folder pane | `arriving(n)` on the new row only (the restored list at start-up and the rows already there stay still) | 320 ms out-expo |
| Group disclosure chevron opening | transform rotation 0° → 90° | `FAST`, one glyph turned rather than two swapped |
| Group body opening and closing | `collapsible().reveal(true)` | nsh spring |
| Toggle switch thumb | `transition-transform` class on the white knob | `FAST` |
| Text-field focus edge | colour transition | `BASE`, `CONTROL_BORDER` → `ACCENT` |
| Keeper pick and duplicate tick | colour transition on the member's edge; the new decision's translucent wash soaks in from the tag's leading edge (`ScaleX` 0→1 on a layer under the words), origin left), only when that copy's decision changed; the keep reason beside the badge arrives with it ("chosen by you" after a pick), without a motion of its own | `FAST` edge; `BASE` soak, out-expo |
| Scan progress bar filling | `transition-all` on the indicator | `SLOW` |
| Delete and Consolidate dialog scrim | `fading_in()` on the scrim | `FadeIn`, 300 ms |
| Delete and Consolidate dialog panel | panel-only fade + rise, scale 0.95 → 1.015 → 1, translateY 12 → 0, opacity 0 → 1; the scrim is a page-layer sibling | 240 ms out-expo |
| Delete dialog: Delete / Move to folder / Hard link picked | segment colour transition; the title, summary, plan notes and commit label swap in place and the panel re-centres at its new height, without animation | `FAST` |
| Delete dialog: move folder chosen | the folder line's text swaps; the Move commit appears beside Cancel | none — an instant swap of a value, like a field |
| Findings action bar arriving with the findings | part of the page's `entering()` | `FadeInUp`, 450 ms |
| Findings confirmation scrim and panel | the same alert dialog as Delete | `FadeIn` 300 ms / panel rise 240 ms |
| Findings removed (delete or metadata) | the list rebuilds under `fading_in()`; a toast reports the outcome | `FadeIn`, 300 ms; toast `SLOW` |
| History list rebuilt (a clean-up recorded, a run put back) | `fading_in()` on the list | `FadeIn`, 300 ms |
| Restore confirmation scrim and panel | the same alert dialog as Delete, opened once its plan is read | `FadeIn` 300 ms / panel rise 240 ms |
| Restore confirmation: a file left out or taken back | the row's caption and quiet button swap in place, the title and commit count follow | none — the reader's eye stays on the row just pressed |
| Files put back | a toast reports what came back and what stayed | toast `SLOW` |
| Toast entering and leaving | all-property transition with starting/ending classes | `SLOW`, `translate-y-3` + opacity |
| A clean-up settling (the last group or finding goes) | `settle_transition()`: a WGSL `shader_transition` (`assets/shaders/settle_lift.wgsl`) around the list. The old cards dissolve through a gently refracting liquid field (drifting a few points in moving water) and the outcome card coalesces behind it. Only the moment of settling runs it; a restore or a new scan does not. No GPU: nsh's cross-fade | 900 ms |
| Cleared card's check badge | `settled_badge()`: the badge arrives larger and settles (`Scale` 1.35→0.94→1) with a blue glow ripple (`badge_ripple`) widening and fading under it once per clean-up | 560 ms, 720 ms delay; ripple 680 ms |
| Light ⇄ dark | `theme_wave()`: a `screen_transition` (`assets/shaders/theme_wave.wgsl`); the new appearance arrives as a soft refractive wave sweeping diagonally from the top-left with slight chromatic bend at its front. No GPU: cross-fade | 520 ms |
| Backdrop ambient colour pools drifting | `liquid_backdrop.wgsl` drawn by a `shader()` with `nsh.time`; paused at rest when reduce-motion is on | continuous, slow orbits |
| Folders dragged over the window | `drop_sheet()`: a floating glass sheet with a dashed accent edge over the work, "Drop to add folders"; it takes no pointer, so the drop lands beneath it | opacity, `BASE` |
| Compare opening and closing | `window_sheet`: nsh's dialog layer with `ModalAnimation::Fade`; the page does not slide, the whole window is the sheet | platform fade |
| Compare stepping to another group or copy | `fading_in()` on the page; the sheet and the focus stay | `FadeIn`, 300 ms |
| Compare zoom by key or button (`+`, `-`, Fit, 100%) | `transition_transform` on the picture's shift and scale, in both panes at once | `BASE`, ease-out |
| Compare zoom by wheel, pan by drag | none: the picture follows the pointer 1:1 (the glide is switched off for these), so the point under the pointer stays under it | — |
| Compare keeper swap, tick | the pane's edge crosses over (`live_tile`), the decision's wash soaks in — the list's own tile and tag motion | `FAST` edge; `BASE` soak |
| Compare clips playing | Play both ⇄ Pause both glyph swap; the scrubber's range follows the left clip's progress events (no easing: it is a live value) and its thumb grows 10% under the pointer | thumb `transition-transform` |
| Compare details arriving | none: "Reading the details…" gives way to the table in place once the headers are read, a value that lands once | — |

With reduce-motion on, every line above lands at its end state: the
transitions take 0 ms through `motion(ms)`, the backdrop shader pauses, and
the presets land without moving.

Three things deliberately do not move: the scrim (a full-window layer must not
travel), the results list on an ordinary rebuild (it keeps the reader's scroll
place, so only its opacity changes), and the answer figure and the Delete
count after a scan has landed, which change on every tick of a selection — a
fade there would flicker under the pointer.

## Known gaps

- The duplicate-group list and the cleanup findings list are built from one page
  of results (up to `GROUP_PAGE`, with a "Show more" button) rather than
  `virtual_list`. Each group is a variable-height card with its own media
  previews, so virtualization needs per-cell measurement of nested content
  first. Feeds and any tabular view must use `virtual_list` from the start.
  The History page is built whole: the history keeps at most 200 runs, so
  its rows are a bounded list like the dialogs', and its restore dialog draws
  up to 100 files per section before it counts the rest.
- Desktop only: no mobile or web target is shipped, so touch targets, sheets and
  the keyboard inset are unexercised.
