//! The three folders, read as one (docs/design/three-folders.md):
//! `ui/layouts/` says where things go, `ui/components/` how one record
//! looks, `ui/data/` what is shown. They link by name only:
//!
//! - a data folder is a place: `ui/data/03-experience/` is `experience`,
//!   third in order; its `_section.md` names the component that shows a
//!   record of it (`- shows: role-card`), and may give it a title and a lead;
//! - a component carries the values a record of it holds (`## values`):
//!   that list, with the place that shows it, is the object the build
//!   checks records against;
//! - a layout reaches a folder by its name: `- section: {data.experience}`
//!   is its title, its lead and one component per record, in order;
//!   `- sections: {data}` is every numbered folder, in its number's order.
//!
//! Each step here is a pure function of text: the build (build.rs) and the
//! tests call the same ones.

/// What a data folder's `_section.md` says, and the folder it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// The place: the folder's name without its number (`experience`).
    pub place: String,
    /// The folder as written (`03-experience`).
    pub folder: String,
    /// Its number, when it has one: where it sits among the sections.
    pub order: Option<u32>,
    /// The heading shown above its records, if any.
    pub title: Option<String>,
    /// A line under the heading, if any.
    pub lead: Option<String>,
    /// The component that shows one record of it.
    pub shows: String,
    /// The app fills it while it runs; nothing ships or is saved there.
    pub live: bool,
    /// The band the section sits in, by its tone (`plain`, `paper`, `deep`,
    /// `accent`: seeds.rs): its colours are the theme's, remade. None: no
    /// band, the section sits on the page as it is.
    pub view: Option<String>,
    /// Its records side by side, as tiles (`- across: yes`), instead of one
    /// under the next.
    pub across: bool,
    /// Its band fills the screen and arrives as it scrolls into view
    /// (`- scene: yes`; with no view, the view is `plain`).
    pub scene: bool,
}

impl Section {
    /// This section as a page says it over its folder: `view`, `title`,
    /// `lead` (`none` takes a title or a lead away), `shows` (another
    /// component for its records: one that says `## for` this folder) and
    /// `across`.
    pub fn overridden(&mut self, key: &str, value: &str) -> Result<(), String> {
        let text = |value: &str| (value != "none" && !value.is_empty()).then(|| value.to_string());
        match key {
            "view" if VIEWS.contains(&value) => self.view = Some(value.to_string()),
            "view" => return Err(format!("`view: {value}`: one of {}", VIEWS.join(", "))),
            "title" => self.title = text(value),
            "lead" => self.lead = text(value),
            "shows" => self.shows = value.to_string(),
            "across" => self.across = value == "yes",
            "scene" => {
                self.scene = value == "yes";
                if self.scene && self.view.is_none() {
                    self.view = Some("plain".to_string());
                }
            }
            other => return Err(format!("`{other}`: under a section, a page says only view, scene, title, lead, shows, across")),
        }
        Ok(())
    }
}

/// A component that shows another folder's records its own way: its file
/// says `## for` and the folder's place, and takes that folder's values
/// (it has no `## values` of its own). The place, and the component as the
/// checks read it, naming the object of `primary` (the folder's own
/// component); `None` when the file does not say `## for`.
pub fn alternate(text: &str) -> Option<(String, String)> {
    let mut place = None;
    let mut rest = String::new();
    let mut in_for = false;
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            in_for = heading.trim() == "for";
            if in_for {
                continue;
            }
        }
        if in_for {
            if let Some(name) = line.trim().strip_prefix("- ") {
                place = Some(name.trim().to_string());
            }
            continue;
        }
        rest.push_str(line);
        rest.push('\n');
    }
    place.map(|place| (place, rest))
}

/// The component of an alternate (`alternate`'s text), naming the object
/// of the folder's own component, `primary`.
pub fn alternate_component(rest: &str, primary: &str) -> String {
    let split = rest.find("\n## ").map_or(rest.len(), |at| at + 1);
    let (about, elements) = rest.split_at(split);
    format!("{about}\n## object\n- {primary}\n\n{elements}")
}

/// The views a section may take: the tones of a band (seeds.rs, `TONES`).
pub const VIEWS: [&str; 4] = ["plain", "paper", "deep", "accent"];

/// A name and the number written before it: `03-experience` is
/// `(Some(3), "experience")`; `profile` is `(None, "profile")`. Folders and
/// record files both sort by their whole name, so the number orders them,
/// and the name without it is how everything else refers to them.
pub fn ordered(name: &str) -> (Option<u32>, &str) {
    match name.split_once('-') {
        Some((number, rest)) if !number.is_empty() && !rest.is_empty() && number.chars().all(|c| c.is_ascii_digit()) => (number.parse().ok(), rest),
        _ => (None, name),
    }
}

/// Reads `ui/data/<folder>/_section.md` (`file`, for messages): one
/// `## section` of `- key: value` lines: `shows` (needed), `title`, `lead`,
/// `live` (`yes` or `no`).
pub fn section(file: &str, folder: &str, text: &str) -> Result<Section, Vec<String>> {
    let (order, place) = ordered(folder);
    let mut found = Section { place: place.to_string(), folder: folder.to_string(), order, title: None, lead: None, shows: String::new(), live: false, view: None, across: false, scene: false };
    let mut problems = Vec::new();
    let mut in_section = false;
    for (index, line) in text.lines().enumerate() {
        let at = format!("{file}, line {}", index + 1);
        let line = line.trim_end();
        if let Some(heading) = line.strip_prefix("## ") {
            in_section = heading.trim() == "section";
            if !in_section {
                problems.push(format!("{at}: `## {}`: a folder's _section.md has only `## section`", heading.trim()));
            }
            continue;
        }
        let Some(pair) = line.strip_prefix("- ") else { continue };
        if !in_section {
            problems.push(format!("{at}: `{line}` comes before `## section`"));
            continue;
        }
        let Some((key, value)) = pair.split_once(':') else {
            problems.push(format!("{at}: write `- key: value`"));
            continue;
        };
        let value = value.trim().to_string();
        match key.trim() {
            "shows" => found.shows = value,
            "title" => found.title = Some(value).filter(|v| !v.is_empty()),
            "lead" => found.lead = Some(value).filter(|v| !v.is_empty()),
            "view" => match VIEWS.contains(&value.as_str()) {
                true => found.view = Some(value),
                false => problems.push(format!("{at}: `view: {value}`: one of {}", VIEWS.join(", "))),
            },
            "scene" => match value.as_str() {
                "yes" => found.scene = true,
                "no" => found.scene = false,
                _ => problems.push(format!("{at}: `scene: {value}`: yes or no")),
            },
            "across" => match value.as_str() {
                "yes" => found.across = true,
                "no" => found.across = false,
                _ => problems.push(format!("{at}: `across: {value}`: yes or no")),
            },
            "live" => match value.as_str() {
                "yes" => found.live = true,
                "no" => found.live = false,
                _ => problems.push(format!("{at}: `live: {value}`: yes or no")),
            },
            other => problems.push(format!("{at}: `{other}`: a section says only shows, title, lead, view, scene, across, live")),
        }
    }
    if found.shows.is_empty() {
        problems.push(format!("{file}: needs `- shows: <component>`, the component that shows one record"));
    }
    match problems.is_empty() {
        true => Ok(found),
        false => Err(problems),
    }
}

/// A component's file as the two the checks read: the object it shows
/// (its words before the first heading, its `## values`, then the place
/// that shows it), and the component itself (the rest, naming that
/// object). The object is named as the component.
pub fn split(name: &str, text: &str, shown_by: &Section) -> (String, String) {
    let mut about = String::new();
    let mut values = String::new();
    let mut rest = String::new();
    // Which part each line goes to: before any heading, in `## values`, or after.
    let mut part = 0;
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            part = if heading.trim() == "values" { 1 } else { 2 };
            if part == 1 {
                continue;
            }
        }
        let into = match part {
            0 => &mut about,
            1 => &mut values,
            _ => &mut rest,
        };
        into.push_str(line);
        into.push('\n');
    }
    let live = if shown_by.live { "\n  - live: yes" } else { "" };
    let object = format!("{about}\n## values\n{}\n## place\n- {}{live}\n", values.trim(), shown_by.place);
    let component = format!("{about}\n## object\n- {name}\n\n{rest}");
    (object, component)
}

/// A layout's text with each `section` line written out, at its indent:
/// `- section: {data.experience}` becomes the folder's title
/// (`label.heading`), its lead (`label.lead`), then `- <shows>: {data.experience}`.
/// `- sections: {data}` becomes every numbered folder's, in order, a
/// separator between. `sections` are every data folder.
pub fn expand(file: &str, text: &str, sections: &[Section]) -> Result<String, Vec<String>> {
    let mut out = String::new();
    let mut problems = Vec::new();
    let mut lines = text.lines().enumerate().peekable();
    while let Some((index, line)) = lines.next() {
        let indent = &line[..line.len() - line.trim_start().len()];
        let written = line.trim();
        let one = |section: &Section, out: &mut String| {
            // In a band, its lines sit one level in, under it.
            let indent = match &section.view {
                Some(view) => {
                    // A scene is a band as tall as the screen.
                    let element = if section.scene { "scene" } else { "band" };
                    out.push_str(&format!("{indent}- {element}.{view}\n"));
                    format!("{indent}  ")
                }
                None => indent.to_string(),
            };
            if let Some(title) = &section.title {
                out.push_str(&format!("{indent}- label.heading: {title}\n"));
            }
            if let Some(lead) = &section.lead {
                out.push_str(&format!("{indent}- label.lead: {lead}\n"));
            }
            match section.across {
                true => out.push_str(&format!("{indent}- row\n{indent}  - {}: {{data.{}}}\n", section.shows, section.place)),
                false => out.push_str(&format!("{indent}- {}: {{data.{}}}\n", section.shows, section.place)),
            }
        };
        if written == "- sections: {data}" {
            let numbered: Vec<&Section> = sections.iter().filter(|section| section.order.is_some() && !section.live).collect();
            for (at, section) in numbered.iter().enumerate() {
                // Bands part themselves; a separator parts the rest.
                if at > 0 && section.view.is_none() && numbered[at - 1].view.is_none() {
                    out.push_str(&format!("{indent}- separator\n"));
                }
                one(section, &mut out);
            }
        } else if let Some(place) = written.strip_prefix("- section: {data.").and_then(|rest| rest.strip_suffix('}')) {
            match sections.iter().find(|section| section.place == place) {
                Some(section) => {
                    // The lines under it, one level in, are this page's own
                    // say over the folder's: its view, title, lead, the
                    // component that shows its records, and across.
                    let mut shown = section.clone();
                    while let Some(&(_, next)) = lines.peek() {
                        let deeper = next.len() - next.trim_start().len() > indent.len();
                        if !deeper || next.trim().is_empty() {
                            break;
                        }
                        let (at, said) = lines.next().expect("peeked");
                        let at = format!("{file}, line {}", at + 1);
                        match said.trim().strip_prefix("- ").and_then(|pair| pair.split_once(':')) {
                            Some((key, value)) => {
                                if let Err(problem) = shown.overridden(key.trim(), value.trim()) {
                                    problems.push(format!("{at}: {problem}"));
                                }
                            }
                            None => problems.push(format!("{at}: under a section, write `- key: value`")),
                        }
                    }
                    one(&shown, &mut out)
                }
                None => problems.push(format!("{file}, line {}: no folder `{place}` in ui/data/", index + 1)),
            }
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    match problems.is_empty() {
        true => Ok(out),
        false => Err(problems),
    }
}

/// The three folders as one picture (`skeleton --tree`): each layout, its
/// regions and lines in order, every slot with the folder it reads and that
/// folder's records; then the data folders in order. `layouts` are each
/// file's name and text, `records` each place's record ids in order.
pub fn tree(layouts: &[(String, String)], sections: &[Section], records: &[(String, Vec<String>)]) -> String {
    let mut out = String::new();
    let ids = |place: &str| records.iter().find(|(name, _)| name == place).map(|(_, ids)| ids.clone()).unwrap_or_default();
    let folder = |section: &Section| {
        let ids = ids(&section.place);
        format!("<- data/{} ({}: {})", section.folder, ids.len(), ids.join(", "))
    };
    for (name, text) in layouts {
        out.push_str(&format!("layout {name}\n"));
        let mut lines = text.lines().peekable();
        while let Some(line) = lines.next() {
            if let Some(region) = line.strip_prefix("## ") {
                out.push_str(&format!("  {}\n", region.trim()));
                continue;
            }
            let written = line.trim();
            if !written.starts_with("- ") {
                continue;
            }
            let depth = line.len() - line.trim_start().len();
            let indent = "  ".repeat(2 + depth / 2);
            let slot = written.split_once(": {data.").and_then(|(_, rest)| rest.strip_suffix('}'));
            // What a line names before its slot: a component, or `section`.
            let named = written[2..].split_once(':').map(|(name, _)| name.trim()).unwrap_or_default();
            let shown: Vec<Section> = if written == "- sections: {data}" {
                sections.iter().filter(|section| section.order.is_some() && !section.live).cloned().collect()
            } else if let Some(mut section) = slot.and_then(|place| sections.iter().find(|section| section.place == place)).cloned() {
                if named == "section" {
                    // The page's own say over the folder, shown as its effect.
                    while let Some(next) = lines.peek() {
                        if next.len() - next.trim_start().len() <= depth || next.trim().is_empty() {
                            break;
                        }
                        if let Some((key, value)) = lines.next().and_then(|said| said.trim().strip_prefix("- ")).and_then(|pair| pair.split_once(':')) {
                            let _ = section.overridden(key.trim(), value.trim());
                        }
                    }
                } else {
                    section.shows = named.to_string();
                    section.title = None;
                }
                vec![section]
            } else {
                Vec::new()
            };
            if shown.is_empty() {
                // Static words: shown as written, long ones cut.
                let short: String = written.chars().take(72).collect();
                let cut = if short.len() < written.len() { "..." } else { "" };
                out.push_str(&format!("{indent}{}{cut}\n", &short[2..]));
                continue;
            }
            for section in shown {
                let title = section.title.as_deref().map(|title| format!(" \"{title}\"")).unwrap_or_default();
                let scene = if section.scene { " scene" } else { "" };
                let view = section.view.as_deref().map(|view| format!(" [{view}{scene}]")).unwrap_or_default();
                out.push_str(&format!("{indent}{}{title}{view} {}\n", section.shows, folder(&section)));
            }
        }
    }
    out.push_str("data\n");
    for section in sections {
        let order = section.order.map(|n| format!("{n:02}")).unwrap_or_else(|| "--".to_string());
        let title = section.title.as_deref().unwrap_or("");
        out.push_str(&format!("  {order} {:<12} {:<14} shows {:<13} {} records\n", section.place, title, section.shows, ids(&section.place).len()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn experience() -> Section {
        section("_section.md", "03-experience", "## section\n- title: Experience\n- lead: Newest first.\n- shows: role-card\n").unwrap()
    }

    #[test]
    fn a_number_orders_and_the_name_names() {
        assert_eq!(ordered("03-experience"), (Some(3), "experience"));
        assert_eq!(ordered("profile"), (None, "profile"));
        assert_eq!(ordered("nc-dhhs"), (None, "nc-dhhs"));
        assert_eq!(ordered("01-nc-dhhs"), (Some(1), "nc-dhhs"));
    }

    #[test]
    fn a_section_says_what_shows_it() {
        let found = experience();
        assert_eq!((found.place.as_str(), found.order, found.shows.as_str()), ("experience", Some(3), "role-card"));
        assert_eq!(found.title.as_deref(), Some("Experience"));
        assert!(section("_section.md", "x", "## section\n- title: X\n").unwrap_err()[0].contains("shows"));
    }

    #[test]
    fn a_component_carries_its_object() {
        let (object, component) = split("role-card", "One job.\n\n## values\n- title: text\n\n## elements\n- label: {title}\n", &experience());
        assert_eq!(object, "One job.\n\n\n## values\n- title: text\n## place\n- experience\n");
        assert_eq!(component, "One job.\n\n\n## object\n- role-card\n\n## elements\n- label: {title}\n");
    }

    #[test]
    fn a_section_line_is_written_out() {
        let sections = [experience()];
        let page = expand("p.md", "## content\n  - section: {data.experience}\n", &sections).unwrap();
        assert_eq!(page, "## content\n  - label.heading: Experience\n  - label.lead: Newest first.\n  - role-card: {data.experience}\n");
        assert!(expand("p.md", "- section: {data.none}\n", &sections).is_err());
    }

    #[test]
    fn a_page_says_its_own_over_a_folder() {
        let page = expand("p.md", "- section: {data.experience}\n  - title: Where?\n  - lead: none\n  - shows: role-line\n- label: after\n", &[experience()]).unwrap();
        assert_eq!(page, "- label.heading: Where?\n- role-line: {data.experience}\n- label: after\n");
        assert!(expand("p.md", "- section: {data.experience}\n  - colour: red\n", &[experience()]).is_err());
    }

    #[test]
    fn an_alternate_takes_its_folders_object() {
        let (place, rest) = alternate("One line.\n\n## for\n- experience\n\n## elements\n- label: {title}\n").unwrap();
        assert_eq!(place, "experience");
        assert_eq!(alternate_component(&rest, "role-card"), "One line.\n\n\n## object\n- role-card\n\n## elements\n- label: {title}\n");
        assert!(alternate("## elements\n- label: x\n").is_none());
    }

    #[test]
    fn a_section_with_a_view_sits_in_its_band() {
        let banded = section("_section.md", "02-proof", "## section\n- title: Proof\n- shows: stat-card\n- view: accent\n").unwrap();
        let page = expand("p.md", "## content\n- section: {data.proof}\n", &[banded]).unwrap();
        assert_eq!(page, "## content\n- band.accent\n  - label.heading: Proof\n  - stat-card: {data.proof}\n");
        let scene = expand("p.md", "- section: {data.proof}\n  - scene: yes\n", &[section("_section.md", "02-proof", "## section\n- shows: stat-card\n").unwrap()]).unwrap();
        assert_eq!(scene, "- scene.plain\n  - stat-card: {data.proof}\n");
        let tiles = section("_section.md", "proof", "## section\n- shows: stat-card\n- across: yes\n").unwrap();
        assert_eq!(expand("p.md", "- section: {data.proof}\n", &[tiles]).unwrap(), "- row\n  - stat-card: {data.proof}\n");
        assert!(section("_section.md", "x", "## section\n- shows: x\n- view: loud\n").unwrap_err()[0].contains("one of"));
    }

    #[test]
    fn the_tree_shows_each_slot_with_its_records() {
        let layouts = [("experience".to_string(), "## content\n- label.meta: Now\n- section: {data.experience}\n".to_string())];
        let records = [("experience".to_string(), vec!["fidelity".to_string(), "oracle".to_string()])];
        let tree = tree(&layouts, &[experience()], &records);
        assert!(tree.starts_with("layout experience\n  content\n    label.meta: Now\n    role-card \"Experience\" <- data/03-experience (2: fidelity, oracle)\n"), "{tree}");
        assert!(tree.contains("  03 experience"), "{tree}");
    }
}
