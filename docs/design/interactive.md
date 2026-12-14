# Interactive, moving UI: proposal

Status: 1–5 approved and built (2026-12-14); 6 and 7 still proposals.

## The problem

Every element is static text. The only motion is the Scenes reveal, which
plays once. A reader can look at the page but can't touch it.

## The rule

Motion and reactivity serve attention. Each one answers a question the
reader already has. Nothing moves for decoration.

- Entrances run 200–500 ms, ease out, and play once.
- Interactions answer within 100 ms.
- Reduced motion shows the final state at once.
- Every behaviour is declared in Markdown, like the rest of the UI. The core
  stays renderer-neutral: it knows the behaviour's name and its data, and
  the app draws it.

## Proposed behaviours (ranked by value to a reader)

| # | Behaviour | Reader's question | Declared as | Where |
|---|---|---|---|---|
| 1 | **Skill lens**: click a skill tag; roles and projects that used it stay lit, the rest dim | "Where did he actually use Rust?" | `tag` gains `lens: yes`; records list their tags already | every template |
| 2 | **Figures count up** from 0 when their scene comes into view (60%, 10M+, 40×, 3×) | "How big is that?" | `label.figure` gains `count: yes` | proof scene |
| 3 | **Role opens in place**: click a role line to open its impact bullets; one open at a time | "What did he do there?" | `role-line` gains `opens: role-card` | Brief, Scenes |
| 4 | **Scene rail**: a thin progress rail with a dot per scene; click a dot to jump | "How much is left? Can I skip?" | frame region `rail: scenes` | Scenes |
| 5 | **Cards answer the pointer**: lift 2 px with a deeper shadow on hover; press scales to 0.98 | "Is this clickable?" | standard on `card` looks with a link | everywhere |
| 6 | **Template morph**: switching Story / Brief / Ask / Scenes keeps each record's position as it moves, instead of a hard cut | "Is this the same content?" | none (the app matches record ids across layouts) | header |
| 7 | **Hero follows the pointer**: a soft accent glow trails the pointer on the first screen only | first impression | `scene` gains `glow: yes` | hook scene |

## As built

- **Skill lens**: a tag inside a record (a card, or an opening line) picks a
  skill; tags elsewhere (the facts under a name) only say something. A
  note at the foot says which skill is picked, with "Show all". Picking
  the tag again, or another page, clears it.
- **Count up**: figures in a scene, 1.1 s, ease-out; static elsewhere and
  under reduced motion.
- **Opening lines**: `collapsible` takes `aside` (the date, in the rail)
  and `secondary`; opening one closes the other. On a phone the date sits
  over the title.
- **Scene rail**: appears by itself on a page with two scenes or more, when
  the window is 900 px or wider.
- **Cards**: filled and outlined tiles lift 2 px with an accent edge and a
  shadow; rail cards warm their ground. No press scale (GPUI draws no
  transforms on boxes).

## Build order

1. Item 5 (hover/press): smallest, and every later item relies on it.
2. Items 2 and 4: build on the existing scene "seen" state.
3. Items 1 and 3: need a shared "selected" state (a global, like `Seen`).
4. Items 6 and 7: largest; only after 1–5 feel right.

Each step gets the same checks: tests, `--check` at five widths, a browser
pass at 375 / 768 / 1440 in two themes, then the owner looks before the
next step.

## Open questions for the owner

- Which items are in? (Recommend 1–5 for the first pass.)
- Is item 7 (pointer glow) too playful for a résumé?
