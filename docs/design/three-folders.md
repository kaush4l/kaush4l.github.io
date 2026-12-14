# Three folders: layouts, components, data

Status: **draft, waiting for owner's confirm.** No engine code follows this
until it is confirmed.

## The idea in one line

A page is a **layout** of elements; some of its places are slots named after
a **data** folder; each record in that folder is drawn by a **component**
whose `{names}` are the record's values. Words written on the layout are
static; words in braces come from data. Name links everything; nothing is
wired by hand.

## The folders

```
ui/
  layouts/        WHERE things go
    frame.md        the five regions: header, start, content, end, footer (sizes, folding)
    home.md         the one page: per region, elements in order; static words inline
    gallery.md      every element in every look (the build's own check)
  components/     HOW one record looks
    role-card.md    an element tree with {value} names + the value list (was ui/objects/)
    project-card.md
  data/           WHAT is shown
    profile/        a named folder = a place; a layout reaches it as {data.profile}
      kaushal.md
    03-experience/  NN- = order; the name is "experience" (prefix stripped)
      _section.md     the folder's metadata: title, lead, which component shows a record
      01-fidelity.md  one record; NN- = its order inside the folder
      02-nc-dhhs.md
    04-projects/
    05-skills/
themes/           tokens only (colours, spaces, type) - see "Theme" below
ui/elements/      the library's vocabulary (button, label, tag...). Engine-owned; rarely edited.
```

`ui/objects/` goes away: a component carries its own `## values`, so the
shape of a record lives next to the one thing that draws it.

## The files, small

`ui/data/03-experience/_section.md` - metadata only:

```markdown
## section
- title: Experience
- lead: Salaried through Salesforce; on contract since.
- shows: role-card
```

`ui/data/03-experience/01-fidelity.md` - one record, values only:

```markdown
## data
- title: Full Stack Software Engineer
- company: Fidelity Charitable
- via: via DataForce
- period: Apr 2025 - Present
- first: Cut the deploy cycle from 40 to 12 minutes ...
- uses: Java, Spring Boot, Angular, NgRx, AWS
```

`ui/components/role-card.md` - the values it takes, then how it draws them:

```markdown
## values
- title: text
- company: text
- via: text, optional
- period: text
- first: text, optional
- uses: list

## elements
- row
  - label.title: {title}
  - label.meta: {period}
- label.accent: {company}
  - secondary: {via}
- label: {first}
- row
  - tag.quiet.small: {uses}
```

A page with static words plus one slot (an example; the site now has one page):

```markdown
## start
- profile-card: {data.profile}

## content
- section: {data.experience}
```

`ui/layouts/home.md` says `- sections: {data}`: every numbered
folder, in its number's order, each as heading + lead + one component per
record. Add `06-talks/` with a `_section.md` and it shows; rename `04-` to
`02-` and it moves. That is the old site's `content/NN-id/` rule, kept.

## Lifecycle (build, then run)

| Stage | In | Out | Pure step |
|---|---|---|---|
| 1 read | the three folders | files: path + text | `read(folder) -> Vec<File>` |
| 2 parse | files | outlines: sections of `- key: value` lines, with line numbers | `outline(file) -> Outline` |
| 3 order | data folder names | `[(order, name)]`: `03-experience` -> (3, "experience"); no prefix sorts last by name | `order(names) -> Vec<Folder>` |
| 4 link | layout slots, folders, components | each slot -> folder -> component -> records | `link(layout, data, components) -> Tree` |
| 5 check | the linked tree | one message per mistake, with file and line; build stops | `check(tree) -> Result<Tree, Vec<Problem>>` |
| 6 emit | checked tree | the Rust skeleton the app draws (as today) | `code(tree) -> String` |
| 7 draw | skeleton + records | the window / the browser page | (app) |
| 8 update | `save_data(place, id, values)` | the record file written back to the same place (`state/data/03-experience/01-fidelity.md`), page refilled | `write(record) -> File` |

Worked state, stage 4, for a `- section: {data.experience}` slot:

```
slot    {data.experience}
folder  ui/data/03-experience   order 3   shows role-card
records 01-fidelity, 02-nc-dhhs, 03-dataforce, 04-salesforce, 05-oracle, 06-cerner, 07-esystems
each    role-card(values of the record)   -> 7 role-cards, in that order
```

## The folder parser (`skeleton --tree`)

Runs stages 1-5 and prints what each page is made of, so the three folders
can be read as one picture without opening the app:

```
layout experience
  start
    profile-card <- data/profile (1: kaushal)
  content
    section <- data/03-experience  "Experience"  shows role-card
      01 fidelity     Full Stack Software Engineer . Fidelity Charitable
      02 nc-dhhs      Full Stack Software Engineer . NC DHHS
      ...
```

`skeleton --tree data` prints the data side alone: every folder in order,
its component, and its records.

## Theme: as little as it can hold

Today a theme sets up to 22 colours per variation. Proposed: a theme states
**5 seeds per variation**; the rest are derived, and may still be set by
name when a derived one is wrong.

| Seed | Derives |
|---|---|
| `body` | background-body; shadow (body, darkened) |
| `surface` | background-surface; card, glass (surface at fixed alphas); muted (surface toward text 4%) |
| `text` | text-primary; border (text at 8%); overlay-hover (text at 4%) |
| `quiet` | text-secondary; text-disabled (quiet toward surface 45%) |
| `accent` | accent; accent-hover (5% toward text); accent-muted (accent at 12%); text-accent; on-accent (black or white, whichever reads) |

Success, warning and error stay the default theme's unless a theme names them.

So Paper becomes:

```markdown
# Paper
## light
- body: #ECE8E1
- surface: #FFFDF9
- text: #1C1917
- quiet: #6B645C
- accent: #2F45B5
## dark
- body: #141312
- surface: #1D1C1A
- text: #ECE6DC
- quiet: #A39C92
- accent: #93A5FF
```

Sizes (space, radius, type scale) stay in the default theme only; a theme
changes them rarely, by name.

## Sections: one page, one view each

The résumé is one page, read by scrolling (`ui/layouts/home.md`). Each
data folder's `_section.md` may name a **view**, and the section then sits
in a band of its own:

```markdown
## section
- title: Proof, in numbers
- shows: stat-card
- view: accent
- across: yes
```

| Key | Does |
|---|---|
| `view` | `plain`, `paper`, `deep` or `accent`: the band's tone |
| `scene` | `yes`: the band fills the screen (one idea at a time) and its contents fade up the first time it scrolls into view |
| `across` | `yes`: the records side by side as tiles, as many on a line as divide them evenly (4, 2+2 or 1+1+1+1, never 3+1) |

A tone overrides the visual variables by **remaking the shown variation's
five seeds** (`seeds.rs`, `tone`), so every theme, light or dark, has its
own version of each band with no extra theme data:

| Tone | Ground | Words | Accent |
|---|---|---|---|
| `plain` | the page | as the page | as the page |
| `paper` | a step under the page, toward the body (cards stay the surface) | text | accent |
| `deep` | text (light themes) or surface lifted toward the accent (dark themes) | surface | accent, 40% lighter |
| `accent` | accent | black or white, whichever reads | the same as the words |

While a band's elements are made, the look *is* the toned one
(`Look::toned`), so labels, cards, tags and links read the band's colours.
A folder's number is metadata for ordering only; it never shows on the
page.

The view itself (a figure band, a year rail, a bento grid, an index) is
the component's: `stat-card` is a `label.figure` in a plain card,
`role-card` a `label.year` beside a `card.rail`, `project-card` a filled
tile, `skill-card` and `school-card` a `label.year` beside the entry.

Current rhythm: deep (who) → accent (proof) → plain (experience) →
paper (projects) → deep (skills) → plain (education).

## Templates: same data, another setup

Themes are colour tokens; a **template** is a layout file: the order of
the sections and how each is shown. Every file in `ui/layouts/` (besides
`frame.md` and `gallery.md`) is one, and the header lists them (Story is
`home.md`). Under a `- section:` line a template may say, one level in:

```markdown
- section: {data.experience}
  - title: Where has he done it?
  - view: paper
  - shows: role-line
  - lead: none
```

`view`, `scene`, `title`, `lead` (`none` removes it), `across` and `shows`. A
`shows` names an **alternate component**: a file in `ui/components/` that
says `## for` and a folder's place instead of `## values`, and takes that
folder's values, so it draws the same records another way:

```markdown
One job in one line.

## for
- experience

## elements
- row
  - label.year: {period}
  - label.title: {title}
    - secondary: {company}
```

Shipped templates, all from the same five folders:

| Template | Takeaway first | Rhythm |
|---|---|---|
| Story (`home.md`) | name, role, then the sentence | deep → accent → plain → paper → deep → plain |
| Brief (`brief.md`) | the sentence, display size; name small | no bands: type alone; every role in one line |
| Scenes (`scenes.md`) | the sentence alone on the first screen | one screen per idea, each arriving as it scrolls in: hook (deep) → proof (accent) → where → built → tools (deep) → let's talk (deep) |
| Ask (`ask.md`) | "What would you get by hiring him?" answered by the sentence | accent → deep → paper → deep → paper → plain, each heading a question |

The sentence is the profile's `line`: the one thing a reader should leave
with. Each template leads with it.

## Open questions for the owner

1. `ui/objects/` folds into components (`## values`). Yes?
2. One `section` element that reads `_section.md` (title, lead, shows), or
   should the layout write the heading itself and the slot be only records?
3. `- sections: {data}` (every numbered folder on one page): wanted for
   home, or one page per folder only?
4. Theme seeds: derive the other colours, as above?
