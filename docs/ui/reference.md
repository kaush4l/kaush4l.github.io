# The UI reference

Written by `crates/core/build.rs` from `themes/default/theme.toml` and the
files in `ui/`, at every build. Edit those, not this.

The four layers, each using only the one above it:

| Layer | Where | Says |
|---|---|---|
| Root | `themes/`, `ui/layout.md` | values for the whole app: colours, sizes, type; the frame |
| Elements | `ui/elements/` | what exists, the keys it takes, its looks and sizes |
| Objects + components | `ui/objects/`, `ui/components/` | what the server keeps; which elements show one |
| Pages | `ui/pages/` | what goes in which region, in order |

## How a line reads

| Written | Means |
|---|---|
| `- button: Save` | an element, its first value given on its own line |
| `- button.quiet.small: Save` | the element, its look, its size (path = name) |
| indented `- call: save-data` | the element's other values, by name |
| indented `- label: Hi` under one that holds | what it holds: elements, or its parts |
| `- project-card: {data.projects}` | on a page: one component per record kept in `projects` |
| `{title}` | in a component: the record's value; left out when blank |
| `{typed.title}` | in a press: what is typed in the input `called: title` |
| `{id}` | in a component's press: the record's id |

A file never sets a colour, a size or a corner: those are the root's (tokens,
frame). A difference needs a name: a new look in the element's file, which
every page then has.

## Root: tokens

In `themes/default/theme.toml`; every theme sets only what it changes. The
app applies them to everything at once (`bridge.rs`). The font family is a
preference (`set-preferences`, `font`), not a token: it is the person's.

| Token | For | Default (light) |
|---|---|---|
| `color-background-body` | Window behind everything | `#E9EDF1` |
| `color-background-surface` | Cards, panels and inputs | `#FFFFFF` |
| `color-background-muted` | Quiet fills: table headers, idle chips | `#EEF2F5` |
| `color-text-primary` | Body text | `#0F172A` |
| `color-text-secondary` | Hints and labels | `#556070` |
| `color-text-disabled` | Disabled text | `#A0AAB8` |
| `color-text-accent` | Links and active navigation text | `#0E6B67` |
| `color-accent` | Primary buttons and the focus ring | `#127A75` |
| `color-accent-hover` | Primary buttons under the pointer | `#0E6560` |
| `color-accent-muted` | Selection and active fills | `#127A751F` |
| `color-on-accent` | Text and icons on the accent | `#FFFFFF` |
| `color-border` | Hairlines between parts | `#0F172A14` |
| `color-border-control` | Edges of inputs and controls | `#94A3B8` |
| `color-overlay-hover` | Wash over anything under the pointer | `#0F172A08` |
| `color-success` | Done, passed, saved | `#1E9E4A` |
| `color-warning` | Needs attention | `#C77700` |
| `color-error` | Failed or not allowed | `#E3193B` |
| `color-shadow` | Shadows under raised panes | `#0F172A12` |
| `color-glass` | Glass tint; its alpha is how clear the glass is | `#FFFFFFF2` |
| `color-glass-edge` | The rim of glass, where light catches it | `#FFFFFF` |
| `color-card` | A card on the work canvas: a lighter tint over its glass, with no blur of its own | `#F6F8FA` |
| `color-highlight` | The bright line along a glass surface's top edge, where light catches it | `#FFFFFF` |
| `space-margin` | Space around the work canvas, between it and the window's edge (px) | `12` |
| `space-inset-sm` | Padding inside a small surface (px) | `8` |
| `space-inset-md` | Padding inside a medium surface (px) | `16` |
| `space-inset-lg` | Padding inside a large surface (px) | `24` |
| `space-gap-sm` | Space between children of a small surface (px) | `6` |
| `space-gap-md` | Space between children of a medium surface (px) | `12` |
| `space-gap-lg` | Space between children of a large surface (px) | `20` |
| `radius-sm` | Corners of a small surface (px) | `6` |
| `radius-md` | Corners of a medium surface (px) | `10` |
| `radius-lg` | Corners of a large surface (px) | `16` |
| `font-size-body` | Size of all text the app writes, unless an element sizes it (px) | `15` |
| `font-size-code` | Size of code and other fixed-width text (px) | `13` |
| `font-size-display` | Size of the one name a page leads with (px) | `60` |
| `font-size-heading` | Size of a section's heading (px) | `30` |
| `font-size-title` | Size of an entry's title, and of words that lead (px) | `17` |
| `font-size-small` | Size of dates, places and other small print (px) | `13` |
| `size-reading` | Widest the content's words run, however wide the window (px) | `720` |
| `size-page` | Widest the page runs, however wide the window: bands and their cards (px) | `1080` |
| `size-rail` | Width of the dates beside a timeline's rail (px) | `156` |
| `font-size-statement` | Size of the one sentence a reader should leave with (px) | `34` |
| `font-size-figure` | Size of a figure that proves something, as large as a band allows (px) | `72` |
| `size-tile` | Least width of a card beside others in a row: narrower, the row wraps it (px) | `220` |
| `glass-blur` | How soft glass is: the blur, in hundredths of the picture's width | `2.5` |
| `picture-background` | The picture behind everything: a picture's name, or none | `none` |

## Root: the frame (`ui/layout.md`)

One section per region. Rows say `height`; columns say `width`, and may say
`min`, `max` (px; left out, the width), `resizable` and `overlay` (`yes` or
`no`: floats over the content at its edge, instead of beside it); the
content may say `min`. Any region but the content may say `shows`: what of
the app's own it shows before what a page puts there (`pages`: the list of
pages, a click opens one; `themes`: a dropdown of the themes; `variations`:
the shown theme's variations, one picked), or `nothing`.

A narrow window needs no rule of its own: the content keeps its `min`; the
end column narrows towards its `min`, then the start; still short, the end
folds into the content (after it), then the start (before it). Inside, each
element fills the width it is given, and a row wraps what does not fit. A
row's `height` is its least: when what it holds wraps, it grows.

| Region | Size | Min | Max | Resizable | Overlay | Shows |
|---|---|---|---|---|---|---|
| `header` | 44 | — | — | — | — | pages, themes, variations |
| `start` | 340 | 260 | 420 | no | no | — |
| `content` | the rest | 280 | — | — | — | — |
| `end` | 280 | 200 | 480 | yes | no | — |
| `footer` | 40 | — | — | — | — | — |

## Elements (43)

Each is one file in `ui/elements/`, drawn by the library. The first value is
the words on the element's own line; the rest go inside it, by name. The
first look and size are the ones it has when none is asked for.

### accordion

Sections that open and close, one at a time.

Holds: `section` parts: its words, then elements inside

```markdown
- accordion
  - section: What is a theme?
    - label: A name, and the colors it sets.
  - section: What is a variation?
    - label: Light or dark.
```

### alert

Tells the person something they should know.

| Key | Takes |
|---|---|
| `text` | text (on its own line) |
| `title` | text, optional |

Looks: `info` (default), `success`, `warning`, `error` · Holds: nothing

```markdown
- alert: The theme is kept.
  - title: Saved
```

### avatar

Stands for a person, by the first letters of their name.

| Key | Takes |
|---|---|
| `name` | text (on its own line) |

Sizes: `medium` (default), `small`, `large` · Holds: nothing

```markdown
- avatar.small: Ada Lovelace
```

### badge

A count, on the corner of what it holds.

| Key | Takes |
|---|---|
| `count` | number (on its own line) |

Holds: any elements

```markdown
- badge: 3
  - avatar: Ada Lovelace
```

### band

A stretch of the page with a ground of its own: everything in it is drawn in the band's tone, the shown theme's colours remade from its five seeds (seeds.rs). A section names its band with `- view:` in its `_section.md`.

Looks: `plain` (default), `paper`, `deep`, `accent` · Holds: any elements

```markdown
- band.plain
  - label: Plain band
```

### breadcrumb

The way here, from the top.

Holds: `crumb` parts: its words

```markdown
- breadcrumb
  - crumb: State
  - crumb: Themes
  - crumb: Terminal
```

### button

Does one thing when pressed.

| Key | Takes |
|---|---|
| `label` | text (on its own line) |
| `call` | tool: the lines inside are what it is called with |

Looks: `primary` (default), `quiet`, `danger` · Sizes: `medium` (default), `small` · Holds: nothing

```markdown
- button: Primary
```

### card

A box with a title, around things that belong together. Its first look, glass, is the theme's: a theme's `components.md` may pick another. A rail card has no ground: a line in the accent runs down its start, as a timeline's does.

| Key | Takes |
|---|---|
| `title` | text, optional (on its own line) |

Looks: `glass` (default), `filled`, `outlined`, `plain`, `rail` · Holds: any elements

```markdown
- card: button
  - row
    - button: Primary
    - button.quiet: Quiet
    - button.danger: Danger
    - button.small: Small
```

### checkbox

Ticked or not.

| Key | Takes |
|---|---|
| `label` | text (on its own line) |
| `on` | yes or no |

Holds: nothing

```markdown
- checkbox: Ticked
  - on: yes
```

### clipboard

Copies its words when pressed.

| Key | Takes |
|---|---|
| `text` | text (on its own line) |

Holds: nothing

```markdown
- clipboard: Copied from skeleton
```

### collapsible

Words that show or hide what is under them. Opening one closes any other open one on the page, so the reader keeps one thing in view. Short words `aside` it (a date) sit in the timeline's rail; `secondary` words follow the title, quieter.

| Key | Takes |
|---|---|
| `title` | text (on its own line) |
| `open` | yes or no |
| `aside` | text, optional |
| `secondary` | text, optional |

Holds: any elements

```markdown
- collapsible: More about it
  - open: yes
  - label: It was hidden.
```

### color-picker

Picks a color.

| Key | Takes |
|---|---|
| `label` | text, optional (on its own line) |

Holds: nothing

```markdown
- color-picker: Accent
```

### command

A list to search, and pick from.

| Key | Takes |
|---|---|
| `placeholder` | text, optional (on its own line) |

Holds: `item` parts: its words, then a `call` inside

```markdown
- command: Find a command
  - item: Light
    - call: set-preferences
      - variation: light
  - item: Dark
    - call: set-preferences
      - variation: dark
```

### description-list

Names, each with what it stands for.

Holds: `entry` parts: its words, then elements inside

```markdown
- description-list
  - entry: Theme
    - label: Cat
  - entry: Variation
    - tag: dark
```

### dialog

A box over the page, open until it is closed. Its words open it.

| Key | Takes |
|---|---|
| `opens` | text (on its own line) |
| `title` | text |

Holds: any elements

```markdown
- dialog: Dialog
  - title: A dialog
  - label: It stays until it is closed.
  - input: Type here
```

### empty

Says that there is nothing here yet, and what to do about it.

| Key | Takes |
|---|---|
| `title` | text (on its own line) |
| `about` | text, optional |

Holds: any elements

```markdown
- empty: No projects yet
  - about: A project you add shows here.
  - button: Add one
```

### form

Named fields, one under another.

Holds: `field` parts: its words, then elements inside

```markdown
- form
  - field: Name
    - input: Your name
  - field: Variation
    - select
      - option: Light
      - option: Dark
```

### hover-card

More about some words, shown while the pointer rests on them.

| Key | Takes |
|---|---|
| `text` | text (on its own line) |

Holds: any elements

```markdown
- hover-card: Or on these words
  - label: More about them.
```

### input

A box to type one line in.

| Key | Takes |
|---|---|
| `placeholder` | text, optional (on its own line) |
| `called` | text, optional |
| `starts` | text, optional |

Holds: nothing

```markdown
- input: Your name
```

### kbd

A key, or keys pressed together: `cmd-k`.

| Key | Takes |
|---|---|
| `keys` | text (on its own line) |

Holds: nothing

```markdown
- kbd: cmd-k
```

### label

Words, with quieter words after them. Its look sets where the words sit in the page's order of reading: the one name a page leads with, a section's heading, the one sentence a reader should leave with, an entry's title, words that lead in, the words read, small print, a figure that proves something, the same figure as large as the band allows, a date that holds a timeline's rail, a small kicker above a heading, or words in the accent.

| Key | Takes |
|---|---|
| `text` | text (on its own line) |
| `secondary` | text, optional |

Looks: `body` (default), `name`, `heading`, `title`, `lead`, `meta`, `statement`, `stat`, `figure`, `year`, `kicker`, `accent` · Holds: nothing

```markdown
- label: Gallery
  - secondary: every element, in every look and size
```

### link

Words that open a web page.

| Key | Takes |
|---|---|
| `text` | text (on its own line) |
| `address` | text |

Holds: nothing

```markdown
- link: The component library
  - address: https://github.com/longbridge/gpui-component
```

### menu

Choices that open under the words pressed.

| Key | Takes |
|---|---|
| `label` | text (on its own line) |

Holds: `item` parts: its words, then a `call` inside

```markdown
- menu: Menu
  - item: Light
    - call: set-preferences
      - variation: light
  - item: Dark
    - call: set-preferences
      - variation: dark
  - item: Does nothing
```

### notification

A note in the window's corner, there for a moment. Its words show it.

| Key | Takes |
|---|---|
| `label` | text (on its own line) |
| `message` | text |
| `title` | text, optional |

Looks: `info` (default), `success`, `warning`, `error` · Holds: nothing

```markdown
- notification: Info
  - message: The theme is kept.
  - title: Saved
```

### pagination

Goes from page to page.

| Key | Takes |
|---|---|
| `pages` | number (on its own line) |

Holds: nothing

```markdown
- pagination: 9
```

### popover

A small box that opens by the words pressed.

| Key | Takes |
|---|---|
| `opens` | text (on its own line) |

Holds: any elements

```markdown
- popover: Popover
  - label: It opens by its button.
  - checkbox: It remembers
```

### progress

How far something has come, out of 100.

| Key | Takes |
|---|---|
| `percent` | number (on its own line) |

Holds: nothing

```markdown
- progress: 60
```

### radio

Picks one of a few, all in view.

Holds: `option` parts: its words

```markdown
- radio
  - option: Small
  - option: Medium
  - option: Large
```

### rating

Stars, out of five.

| Key | Takes |
|---|---|
| `stars` | number (on its own line) |

Holds: nothing

```markdown
- rating: 3
```

### row

Puts elements side by side.

Holds: any elements

```markdown
- row
  - button: Primary
  - button.quiet: Quiet
  - button.danger: Danger
  - button.small: Small
```

### scene

A band as tall as the screen: one idea at a time. What it holds sits in its middle, in the band's tone, and arrives (fades up) the first time it scrolls into view. Someone who asks for reduced motion sees it at once.

Looks: `plain` (default), `paper`, `deep`, `accent` · Holds: any elements

```markdown
- scene.plain
  - label: Plain scene
```

### select

Picks one of many, from a list that drops down.

Holds: `option` parts: its words

```markdown
- select
  - option: Light
  - option: Dark
```

### separator

A line between what is above and what is below.

Holds: nothing

```markdown
- separator
```

### sheet

A panel from the window's side, open until it is closed. Its words open it.

| Key | Takes |
|---|---|
| `opens` | text (on its own line) |
| `title` | text |

Holds: any elements

```markdown
- sheet: Sheet
  - title: A sheet
  - label: It comes from the side.
  - switch: It remembers
```

### shimmer

Words that shine while something is under way.

| Key | Takes |
|---|---|
| `text` | text (on its own line) |

Holds: nothing

```markdown
- shimmer: Reading the state...
```

### skeleton

Holds the place of words not here yet.

Holds: nothing

```markdown
- skeleton
```

### slider

Picks a number from 0 to 100.

| Key | Takes |
|---|---|
| `start` | number (on its own line) |

Holds: nothing

```markdown
- slider: 40
```

### spinner

Turns while something is under way.

Sizes: `medium` (default), `small`, `large` · Holds: nothing

```markdown
- spinner.small
```

### stepper

The steps of something, and the one it has come to.

Holds: `step` parts: its words

```markdown
- stepper
  - step: Make
  - step: Set
  - step: Share
```

### switch

On or off.

| Key | Takes |
|---|---|
| `label` | text (on its own line) |
| `on` | yes or no |

Holds: nothing

```markdown
- switch: Dark
  - on: yes
```

### tab

Several things in one place, one at a time.

Holds: `tab` parts: its words, then elements inside

```markdown
- tab
  - tab: Page
    - label: What the first tab shows.
  - tab: Themes
    - label: What the second tab shows.
```

### tag

A short word that marks what something is.

| Key | Takes |
|---|---|
| `text` | text (on its own line) |

Looks: `primary` (default), `quiet`, `success`, `warning`, `danger` · Sizes: `medium` (default), `small` · Holds: nothing

```markdown
- tag: Primary
```

### tooltip

A hint about what it holds, shown while the pointer rests on it.

| Key | Takes |
|---|---|
| `text` | text (on its own line) |

Holds: any elements

```markdown
- tooltip: What the button does
  - button: Rest here
```

## Objects

What the server keeps, one file each in `ui/objects/`: `## values` (each
`text`, `text, optional` or `list`, commas between), then `## place`, where
they are kept. Every record also has an `id`. A place marked `- live: yes`
is filled by the app while it runs (`live.rs`) and never saved; the rest
ship from `ui/data/<place>/` and are saved by `save-data`.

### profile-card (place `profile`)

The person: where and what they look for, the name as large as the page allows, the role, the one sentence to leave with, the facts at a glance, and every way to reach them.

| Value | Kind |
|---|---|
| `name` | text |
| `role` | text |
| `line` | text |
| `place` | text |
| `email` | text |
| `github` | text |
| `linkedin` | text |
| `resume` | text |
| `facts` | list |

### project-card (place `projects`)

One project as a tile: what kind of thing it is and the year, its name, what it does, where its source is, and what it is made with.

| Value | Kind |
|---|---|
| `title` | text |
| `kind` | text |
| `year` | text |
| `about` | text |
| `address` | text, optional |
| `uses` | list |

### role-card (place `experience`)

One job on the timeline: its dates beside the rail, then on the rail the title, the company in the accent, what the work was and its three strongest results, then the tools.

| Value | Kind |
|---|---|
| `title` | text |
| `company` | text |
| `via` | text, optional |
| `period` | text |
| `where` | text, optional |
| `about` | text |
| `first` | text, optional |
| `second` | text, optional |
| `third` | text, optional |
| `uses` | list |

### school-card (place `education`)

One degree as a line of the index: its years, then what, where and what it covered.

| Value | Kind |
|---|---|
| `degree` | text |
| `school` | text |
| `period` | text |
| `where` | text |
| `covered` | list |

### skill-card (place `skills`)

One group of skills as a line of the index: its name beside the rail, then where it was used and its tools.

| Value | Kind |
|---|---|
| `group` | text |
| `about` | text |
| `uses` | list |

### stat-card (place `highlights`)

One figure: the number as large as the band allows, then what it measures and where.

| Value | Kind |
|---|---|
| `figure` | text |
| `measures` | text |
| `at` | text |

## Components

Elements that show one object, one file each in `ui/components/`:
`## object`, then `## elements`, which use the object's values in braces.
A page shows one per record: `- some-card: {data.place}`.

| Component | Shows |
|---|---|
| `profile-card` | `profile-card` |
| `project-card` | `project-card` |
| `role-card` | `role-card` |
| `school-card` | `school-card` |
| `skill-card` | `skill-card` |
| `stat-card` | `stat-card` |
| `profile-answer` | `profile-card` |
| `profile-brief` | `profile-card` |
| `profile-contact` | `profile-card` |
| `profile-hook` | `profile-card` |
| `project-line` | `project-card` |
| `role-line` | `role-card` |

## Pages

One file each in `ui/pages/`: a section per region (`header`, `start`,
`content`, `end`, `footer`), its lines in order. `home` opens first;
`skeleton --page <name>` opens another.

| Page | Regions |
|---|---|
| `ask` | content |
| `brief` | content |
| `gallery` | content |
| `home` | content |
| `scenes` | content |
