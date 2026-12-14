//! What the frame shows of the app's own, before what a page puts in a
//! region: `- shows:` in `ui/layout.md` (or the shown theme's own
//! `layout.md`). `pages` is the list of pages, `themes` a dropdown of the
//! themes, `variations` the shown theme's variations as one segmented
//! control. A pick calls `set_preferences`, as a button on a page does, so
//! the choice is kept and every reload shows it: the page list is how a
//! page is opened, with no flag.

use std::sync::Arc;

use skeleton_core::ui::{Call, Given, SOURCES};
use gpui::prelude::FluentBuilder as _;
use gpui::{AnyElement, App, IntoElement, ParentElement, SharedString, Styled, div, px};
use gpui_component::Selectable as _;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::{Sizable as _, h_flex, v_flex};

use crate::bridge::CurrentLook;
use crate::components::Kept;
use crate::view::{CurrentSource, Probe};

/// The page shown first in the list: the main one.
const FIRST: &str = "home";

/// The page that shows every element, left out of the list.
const GALLERY: &str = "gallery";

/// Draw each of `shows`, in order. `across`: the region lays them side by
/// side (the header, the footer, or a column folded into the content).
/// While `skeleton --check` lays the page out, each records its box as
/// `frame/<what>`, so the check sees these too.
pub fn draw(shows: &[&str], across: bool, kept: &Kept, cx: &App) -> Vec<AnyElement> {
    shows
        .iter()
        .map(|shown| {
            let drawn = match *shown {
                "pages" => pages(across, kept, cx),
                "themes" => themes(kept, cx),
                _ => variations(kept, cx),
            };
            let probe = cx.has_global::<Probe>().then(|| {
                let id = format!("frame/{shown}");
                gpui::canvas(move |bounds, _, cx| cx.global_mut::<Probe>().boxes.push((id, bounds)), |_, _, _, _| {}).absolute().inset_0()
            });
            div().relative().when(!across, |whole| whole.w_full()).child(drawn).children(probe).into_any_element()
        })
        .collect()
}

/// A name as the person reads it: `showcase` is Showcase.
fn title(name: &str) -> SharedString {
    let mut letters = name.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect::<String>()).unwrap_or_default().into()
}

/// The call that picks `value` for the preference `name`.
fn pick(name: &'static str, value: &str) -> Call {
    Call { tool: "set_preferences", with: Arc::from([(name, Given::Words(value.into()))]) }
}

/// Every page, home first, the shown one marked. Down a column; across,
/// as a row of tabs, when the column is folded into the content.
fn pages(across: bool, kept: &Kept, cx: &App) -> AnyElement {
    let shown = cx.global::<CurrentSource>().0.name;
    // The gallery is the build's own check of every element; it opens by
    // `--page gallery`, not from the list a visitor reads.
    let mut names: Vec<&str> = SOURCES.iter().map(|source| source.name).filter(|name| *name != GALLERY).collect();
    names.sort_by_key(|name| (*name != FIRST, *name));
    let buttons = names.into_iter().map(|name| {
        let kept = kept.clone();
        let call = pick("page", name);
        Button::new(SharedString::from(format!("page-{name}")))
            // The main page is the story the others retell.
            .label(if name == FIRST { SharedString::from("Story") } else { title(name) })
            .small()
            .ghost()
            .selected(name == shown)
            .when(!across, |button| button.w_full().justify_start())
            .on_click(move |_, window, cx| crate::press(call.clone(), &kept, window, cx))
    });
    match across {
        true => h_flex().flex_wrap().gap(px(4.)).children(buttons).into_any_element(),
        false => v_flex().w_full().gap(px(4.)).children(buttons).into_any_element(),
    }
}

/// The shown theme's name; a click drops down every theme, the shown one
/// checked.
fn themes(kept: &Kept, cx: &App) -> AnyElement {
    let look = &cx.global::<CurrentLook>().0;
    let shown = look.current().name.clone();
    let names: Vec<String> = look.themes.iter().map(|theme| theme.name.clone()).collect();
    let kept = kept.clone();
    Button::new("themes")
        .label(shown.clone())
        .dropdown_caret(true)
        .small()
        .dropdown_menu(move |menu, _, _| {
            names.iter().fold(menu, |menu, name| {
                let (kept, call) = (kept.clone(), pick("theme", name));
                menu.item(PopupMenuItem::new(name.clone()).checked(*name == shown).on_click(move |_, window, cx| crate::press(call.clone(), &kept, window, cx)))
            })
        })
        .into_any_element()
}

/// The shown theme's variations, side by side, the shown one filled in the
/// accent so it reads as picked on any ground: light and dark, then the
/// theme's own.
fn variations(kept: &Kept, cx: &App) -> AnyElement {
    let look = &cx.global::<CurrentLook>().0;
    let shown = look.variation;
    let buttons = look.current().variations().into_iter().enumerate().map(|(index, name)| {
        let (kept, call) = (kept.clone(), pick("variation", name));
        let button = Button::new(SharedString::from(format!("variation-{name}"))).label(title(name)).small();
        match index == shown {
            true => button.primary(),
            false => button.ghost(),
        }
        .on_click(move |_, window, cx| crate::press(call.clone(), &kept, window, cx))
    });
    h_flex().gap(px(2.)).children(buttons).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_reads_with_a_capital() {
        assert_eq!(title("showcase"), "Showcase");
        assert_eq!(title("midnight"), "Midnight");
        assert_eq!(title(""), "");
    }

    /// A pick is a call the tool takes: `set_preferences` with one value.
    #[test]
    fn a_pick_calls_set_preferences() {
        let call = pick("page", "gallery");
        assert_eq!(call.tool, "set_preferences");
        assert_eq!(&*call.with, [("page", Given::Words("gallery".into()))]);
    }
}
