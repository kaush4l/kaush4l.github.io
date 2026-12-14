# kaush4l.github.io

Kaushal Kanakamedala's resume site. The site is three folders of Markdown.
A Rust build checks them strictly: a mistake stops the build and names the
file and line. The build then compiles them into one app drawn with
[GPUI](https://www.gpui.rs). The same code runs as a native window and,
compiled to WebAssembly, in the browser.

**Live:** https://kaush4l.github.io/

## The three folders

| Folder | Says | Example |
|---|---|---|
| `ui/layouts/` | **where** things go: `frame.md` sets the regions (header, start, content, end, footer); each other file is a page. Static words are written inline; `{data.<name>}` is a slot. | `home.md`: `- sections: {data}` |
| `ui/components/` | **how** one record looks: its `## values`, then elements using them as `{value}` | `role-card.md` |
| `ui/data/` | **what** is shown: one folder per place. `NN-` sets the order. `_section.md` names the component, title, lead and the section's view (band tone). One `.md` per record, also ordered by `NN-`. | `02-experience/01-fidelity.md` |

Everything links by name. A folder `03-projects/` is the place `projects`.
Its `_section.md` says `- shows: project-card`, and a layout reaches it with
`- section: {data.projects}`. `- sections: {data}` shows every numbered
folder, in order. To add a section, add a folder; to move one, renumber it.
`- view: deep` puts a section in a band whose colours are the theme's own,
remade (plain, paper, deep, accent); `- across: yes` lays its records out
as tiles. Each layout file is a template over the same data (Story,
Brief, Ask, Scenes); under a section line it may change the view, title, lead or
component. See `docs/design/three-folders.md`, Sections and Templates.

`themes/` holds colours and sizes only. `themes/default/theme.toml` (Slate)
lists every token. Every other theme is a `theme.md` that gives five
seeds per variation (`body`, `surface`, `text`, `quiet`, `accent`), and the
build derives every other colour from them (`crates/core/src/seeds.rs`).

`ui/elements/` is the element vocabulary (label, card, tag, ...). Its looks
are named here, never styled on a page. The full reference is
`docs/ui/reference.md`, written by the build. The design is in
`docs/design/three-folders.md`.

## See the folders as one picture

```bash
cargo run -p skeleton -- --tree
```

This prints each page: its regions, its lines, and every slot with the
data folder it reads and that folder's records in order.

## Run it

```bash
cargo run -p skeleton
```

```bash
cargo run -p skeleton -- --check
```

`--check` lays out every page in every theme and variation at 1280, 1024,
768, 600 and 375 px, and fails if any element leaves the window.

```bash
cargo test --workspace
```

## In a browser

Needs [Trunk](https://trunkrs.dev), the `wasm32-unknown-unknown` target, and LLVM's `llvm-ar`.

```bash
trunk serve
```

Then open http://localhost:8095.

## Deploy

A push to `main` runs `.github/workflows/deploy.yml`. It runs
`trunk build --release` and publishes `dist/` to the `master` branch, which
GitHub Pages serves.

## Credits

- The Inter font, under the SIL Open Font License (`fonts/inter/OFL.txt`).
- Built on [skeleton](https://github.com/kaush4l/skeleton).
