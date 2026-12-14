//! The elements: what the skeleton is made of, each drawn by the component
//! library. `ui/elements/` says what each one takes; the build makes
//! `Element` from it, so one added there and not drawn here does not
//! compile. Nothing here has a colour or a measure: the library reads them
//! from our theme (bridge.rs), so every button is the same button.
//!
//! What is done to one (a box ticked, a tab picked, words typed) is kept by
//! its id, in `Kept`, from one frame to the next. It is not saved yet: the
//! next start begins as the page says.

use std::sync::Arc;

use skeleton_core::ui::{AlertLook, BandLook, ButtonLook, SceneLook, Call, CardLook, Element, LabelLook, Node, NotificationLook, Part, Size, TagLook, ThemeParts, Words};
use skeleton_core::{Region, id as token};
use gpui::prelude::FluentBuilder;
use gpui::AnimationExt as _;
use gpui::{AnyElement, App, AppContext, BoxShadow, Div, Entity, FontWeight, InteractiveElement, IntoElement, Keystroke, ParentElement, Pixels, SharedString, StatefulInteractiveElement, Styled, Window, div, point, px, relative};
use gpui_component::accordion::Accordion;
use gpui_component::alert::Alert;
use gpui_component::avatar::Avatar;
use gpui_component::badge::Badge;
use gpui_component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::checkbox::Checkbox;
use gpui_component::clipboard::Clipboard;
use gpui_component::color_picker::{ColorPicker, ColorPickerState};
use gpui_component::command::{Command, CommandItem, CommandState};
use gpui_component::description_list::DescriptionList;
use gpui_component::empty::{Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle};
use gpui_component::form::{field, v_form};
use gpui_component::hover_card::HoverCard;
use gpui_component::input::{Input, InputState};
use gpui_component::kbd::Kbd;
use gpui_component::label::Label;
use gpui_component::menu::{DropdownMenu, PopupMenuItem};
use gpui_component::notification::{Notification, NotificationType};
use gpui_component::pagination::Pagination;
use gpui_component::popover::Popover;
use gpui_component::progress::Progress;
use gpui_component::radio::RadioGroup;
use gpui_component::rating::Rating;
use gpui_component::select::{Select, SelectState};
use gpui_component::separator::Separator;
use gpui_component::shimmer::ShimmerText;
use gpui_component::skeleton::Skeleton;
use gpui_component::slider::{Slider, SliderState};
use gpui_component::spinner::Spinner;
use gpui_component::stepper::{Stepper, StepperItem};
use gpui_component::switch::Switch;
use gpui_component::tab::{Tab, TabBar};
use gpui_component::tooltip::Tooltip;
use gpui_component::{IndexPath, Sizable, WindowExt, h_flex, v_flex};

use crate::bridge::{self, CurrentLook, hsla};
use crate::glass;
use crate::view::Probe;
use crate::components::{Kept, arrive};

// The icons the elements below draw, built into the app. (The library's own
// set is not: a browser would fetch each one from another site.) An icon
// left out of this list is a gap on the screen, which the gallery shows.
gpui_kit_assets::icon_assets!(pub Icons, [
    Check, ChevronDown, ChevronLeft, ChevronRight, ChevronUp, CircleCheck, CircleX, Close, Copy, Ellipsis, Inbox, Info, Loader,
    Minus, Search, Star, StarFill, TriangleAlert,
]);

/// Draw one element of the skeleton. Every element comes through here, so
/// every one arrives the same way.
pub fn draw(node: &Node, kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    // In a column an element has the column's width to fill; in a row (the
    // header, the footer) it sits beside others, as wide as it makes itself.
    let in_column = !matches!(node.region, Region::Header | Region::Footer);
    // Around it, not on it: arriving moves and fades this box, and the
    // element inside stays the library's own.
    // While the check lays the page out, the box records where it landed.
    let probe = cx.has_global::<Probe>().then(|| {
        let id = probed(node);
        gpui::canvas(move |bounds, _, cx| cx.global_mut::<Probe>().boxes.push((id, bounds)), |_, _, _, _| {}).absolute().inset_0()
    });
    arrive(h_flex().relative().when(in_column, |whole| whole.w_full()).child(library(node, kept, window, cx)).children(probe), &node.id)
}

/// The library's own element for this one. Each is drawn by a function of
/// its own: elements sit inside elements, so this calls itself, and a
/// browser gives the app little room (its stack) to do that in.
fn library(node: &Node, kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    // A copy is cheap: its words and what it holds are shared.
    let id = shown(node.id.clone());
    match node.element.clone() {
        Element::Accordion { holds } => accordion(id, &holds, kept, window, cx),
        Element::Alert { text, title, look } => alert(id, shown(text), title.map(shown), themed(look, AlertLook::THEMES, "alert", AlertLook::named, cx)),
        Element::Avatar { name, size } => avatar(shown(name), size),
        Element::Band { look, holds } => band(look, &holds, kept, window, cx),
        Element::Scene { look, holds } => scene(id, look, &holds, kept, window, cx),
        Element::Badge { count, holds } => badge(count, &holds, kept, window, cx),
        Element::Breadcrumb { holds } => breadcrumb(&holds),
        Element::Button { label, call, look, size } => button(id, shown(label), call, themed(look, ButtonLook::THEMES, "button", ButtonLook::named, cx), size, kept),
        Element::Card { title, look, holds } => card(title.map(shown), themed(look, CardLook::THEMES, "card", CardLook::named, cx), &holds, kept, window, cx),
        Element::Checkbox { label, on } => checkbox(id, shown(label), on, kept, cx),
        Element::Clipboard { text } => clipboard(id, shown(text)),
        Element::Collapsible { title, open, aside, secondary, holds } => collapsible(id, shown(title), open, aside.map(shown), secondary.map(shown), &holds, kept, window, cx),
        Element::ColorPicker { label } => color_picker(id, label.map(shown), kept, window, cx),
        Element::Command { placeholder, holds } => command(id, placeholder.map(shown), holds, kept, window, cx),
        Element::DescriptionList { holds } => description_list(&holds, kept, window, cx),
        Element::Dialog { opens, title, holds } => dialog(id, shown(opens), shown(title), holds, kept),
        Element::Empty { title, about, holds } => empty(shown(title), about.map(shown), &holds, kept, window, cx),
        Element::Form { holds } => form(&holds, kept, window, cx),
        Element::HoverCard { text, holds } => hover_card(id, shown(text), holds, kept),
        Element::Input { placeholder, starts, .. } => input(id, placeholder.map(shown), starts.map(shown), kept, window, cx),
        Element::Kbd { keys } => kbd(shown(keys), cx),
        Element::Label { text, secondary, look } => label(id, shown(text), secondary.map(shown), themed(look, LabelLook::THEMES, "label", LabelLook::named, cx), window, cx),
        Element::Link { text, address } => link(id, shown(text), shown(address), cx),
        Element::Menu { label, holds } => menu(id, shown(label), holds, kept),
        Element::Notification { label, message, title, look } => {
            notification(id, shown(label), shown(message), title.map(shown), themed(look, NotificationLook::THEMES, "notification", NotificationLook::named, cx))
        }
        Element::Pagination { pages } => pagination(id, pages, kept, cx),
        Element::Popover { opens, holds } => popover(id, shown(opens), holds, kept),
        Element::Progress { percent } => progress(id, percent),
        Element::Radio { holds } => radio(id, &holds, kept, cx),
        Element::Rating { stars } => rating(id, stars, kept, cx),
        Element::Row { holds } => row(&holds, kept, window, cx),
        Element::Select { holds } => select(id, &holds, kept, window, cx),
        Element::Separator => separator(),
        Element::Sheet { opens, title, holds } => sheet(id, shown(opens), shown(title), holds, kept),
        Element::Shimmer { text } => shimmer(id, shown(text)),
        Element::Skeleton => skeleton(),
        Element::Slider { start } => slider(id, start, kept, cx),
        Element::Spinner { size } => spinner(size),
        Element::Stepper { holds } => stepper(id, &holds, kept, cx),
        Element::Switch { label, on } => switch(id, shown(label), on, kept, cx),
        Element::Tab { holds } => tab(id, &holds, kept, window, cx),
        Element::Tag { text, look, size } => tag(id, shown(text), themed(look, TagLook::THEMES, "tag", TagLook::named, cx), size, cx),
        Element::Tooltip { text, holds } => tooltip(id, shown(text), &holds, kept, window, cx),
    }
}

/// The look an element takes: the one its page named, or, when the page
/// named its first (the theme's), the one the shown theme's
/// `components.md` picks for it, if it picks one.
fn themed<L: Copy + PartialEq>(look: L, themes: L, element: &str, named: fn(&str) -> Option<L>, cx: &App) -> L {
    if look != themes {
        return look;
    }
    let theme = &cx.global::<bridge::CurrentLook>().0.current().name;
    ThemeParts::look(theme, element).and_then(named).unwrap_or(look)
}

/// Words, as GPUI draws them: the one place the two meet.
fn shown(words: Words) -> SharedString {
    SharedString::new(words)
}

/// Elements held by another, drawn.
fn inside(nodes: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    nodes.iter().map(|node| library(node, kept, window, cx)).collect()
}

/// Elements held by another, one under the next, each as wide as it makes
/// itself.
fn stack(nodes: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> Div {
    let drawn = inside(nodes, kept, window, cx);
    let rows = drawn.into_iter().zip(nodes).map(|(drawn, node)| measured(h_flex().w_full().child(drawn), std::slice::from_ref(node), cx));
    v_flex().w_full().gap(gap(cx)).children(rows)
}

/// How the check names a node: its id, and which element it is.
fn probed(node: &Node) -> String {
    let element = format!("{:?}", node.element);
    let kind = element.split([' ', '(', '{']).next().unwrap_or_default().to_lowercase();
    format!("{} ({kind})", node.id)
}

/// `holder`, whose children are `nodes` drawn, in order. While the check
/// lays the page out (`Probe`), each child's box is recorded under its
/// node's id; otherwise `holder` is as it was. Held elements are drawn
/// with no box of their own around them, so their holder reports them.
fn measured(holder: Div, nodes: &[Node], cx: &App) -> Div {
    if !cx.has_global::<Probe>() {
        return holder;
    }
    let ids: Vec<String> = nodes.iter().map(probed).collect();
    holder.on_children_prepainted(move |bounds, _, cx| {
        let probe = &mut cx.global_mut::<Probe>().boxes;
        probe.extend(ids.iter().cloned().zip(bounds));
    })
}

/// The space between elements held by another.
fn gap(cx: &App) -> Pixels {
    px(cx.global::<CurrentLook>().0.size(token::SPACE_GAP_MD))
}

/// The words of each part.
fn words(parts: &[Part]) -> Vec<SharedString> {
    parts.iter().map(|part| shown(part.words.clone())).collect()
}

/// What is remembered for `id`; `start`, the first time.
fn remember<T: 'static>(kept: &mut Kept, id: &str, cx: &mut App, start: impl FnOnce() -> T) -> Entity<T> {
    kept.get_or_make(id, || cx.new(|_| start()))
}

/// Remember `now` instead, and draw the window again to show it.
fn set<T: 'static>(remembered: &Entity<T>, now: T, window: &mut Window, cx: &mut App) {
    remembered.update(cx, |value, _| *value = now);
    window.refresh();
}

/// Our size as the library's: the one place the two meet.
fn library_size(size: Size) -> gpui_component::Size {
    match size {
        Size::Small => gpui_component::Size::Small,
        Size::Medium => gpui_component::Size::Medium,
        Size::Large => gpui_component::Size::Large,
    }
}

// The elements, in name order.

fn accordion(id: SharedString, holds: &[Part], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let open = remember(kept, &id, cx, || Some(0));
    let now = *open.read(cx);
    let mut accordion = Accordion::new(id);
    for (index, part) in holds.iter().enumerate() {
        let inside = stack(&part.holds, kept, window, cx);
        accordion = accordion.item(|item| item.title(shown(part.words.clone())).open(now == Some(index)).child(inside));
    }
    accordion
        .on_toggle_click(move |opened, window, cx| set(&open, opened.first().copied(), window, cx))
        .into_any_element()
}

fn alert(id: SharedString, text: SharedString, title: Option<SharedString>, look: AlertLook) -> AnyElement {
    let alert = match look {
        AlertLook::Info => Alert::info(id, text),
        AlertLook::Success => Alert::success(id, text),
        AlertLook::Warning => Alert::warning(id, text),
        AlertLook::Error => Alert::error(id, text),
    };
    alert.when_some(title, |alert, title| alert.title(title)).into_any_element()
}

fn avatar(name: SharedString, size: Size) -> AnyElement {
    Avatar::new().name(name).with_size(library_size(size)).into_any_element()
}

/// How wide the content is where an element is drawn: the page's room,
/// less each band's padding around it. Main sets it every frame; a row of
/// cards reads it to lay them out evenly.
pub struct Room(pub f32);

impl gpui::Global for Room {}

/// A band's padding: wide on a wide window, the medium inset on a phone's.
fn band_padding(window: &Window, cx: &App) -> Pixels {
    let look = &cx.global::<CurrentLook>().0;
    let token = if window.viewport_size().width < px(640.) { token::SPACE_INSET_MD } else { token::SPACE_INSET_LG };
    px(look.size(token) * if token == token::SPACE_INSET_LG { 2. } else { 1. })
}

/// What a band holds, drawn in its tone (`Look::toned`): the look is the
/// toned one while they are made, so every colour they read is the band's,
/// then the page's again. Its ground is the tone's surface; a plain band
/// has none, and only spaces its section like the rest.
fn band(look: BandLook, holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let tone = match look {
        BandLook::Plain => "plain",
        BandLook::Paper => "paper",
        BandLook::Deep => "deep",
        BandLook::Accent => "accent",
    };
    toned(tone, None, holds, kept, window, cx)
}

/// A band as tall as the screen (`band`, with `scene` its id): what it holds
/// sits in its middle, and arrives the first time it scrolls into view.
fn scene(id: SharedString, look: SceneLook, holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let tone = match look {
        SceneLook::Plain => "plain",
        SceneLook::Paper => "paper",
        SceneLook::Deep => "deep",
        SceneLook::Accent => "accent",
    };
    toned(tone, Some(id), holds, kept, window, cx)
}

/// The scenes that have scrolled into view, by id: what they hold has
/// arrived, and stays.
#[derive(Default)]
pub struct Seen(pub std::collections::HashSet<SharedString>);

impl gpui::Global for Seen {}

/// A band in `tone`; a scene when it has an id.
fn toned(tone: &str, scene: Option<SharedString>, holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let padding = band_padding(window, cx);
    let toned = cx.global::<CurrentLook>().0.toned(tone);
    let ground = (tone != "plain").then(|| hsla(toned.color(token::COLOR_BACKGROUND_SURFACE)));
    let words = hsla(toned.color(token::COLOR_TEXT_PRIMARY));
    let radius = px(toned.size(token::RADIUS_LG));
    let gap = px(toned.size(token::SPACE_GAP_LG));
    let page = std::mem::replace(&mut cx.global_mut::<CurrentLook>().0, toned);
    let room = cx.try_global::<Room>().map(|room| room.0);
    if let Some(room) = room {
        cx.set_global(Room((room - f32::from(padding) * 2.).max(0.)));
    }
    let revealed = scene.as_ref().is_some_and(|id| scene_seen(id, cx));
    let was = std::mem::replace(&mut cx.default_global::<Revealed>().0, revealed);
    let drawn = inside(holds, kept, window, cx);
    cx.default_global::<Revealed>().0 = was;
    cx.global_mut::<CurrentLook>().0 = page;
    if let Some(room) = room {
        cx.set_global(Room(room));
    }
    let rows = drawn.into_iter().map(|drawn| h_flex().w_full().min_w_0().child(drawn));
    let band = v_flex().w_full().gap(gap).p(padding).rounded(radius).text_color(words).when_some(ground, |band, ground| band.bg(ground));
    let Some(id) = scene else {
        return measured(band, holds, cx).children(rows).into_any_element();
    };
    // Nearly as tall as the canvas leaves for the content: one scene fills
    // the view, and the top of the next still shows under it, so the page
    // never looks as if it ends there.
    let tall = (window.viewport_size().height - px(200.)).max(px(360.));
    // Seen once it comes within sight; the check, which lays every page out
    // at once, sees all of it.
    // The page's first element (its id ends `/0`) is what the reader sees on
    // arrival: it never waits to be revealed, so the name and the sentence
    // are there at once.
    let first = id.ends_with("/0");
    let seen = scene_seen(&id, cx);
    let watch = id.clone();
    let watcher = (!seen).then(|| {
        gpui::canvas(
            move |bounds, window, cx| {
                if bounds.top() < window.viewport_size().height * 0.85 {
                    cx.default_global::<Seen>().0.insert(watch);
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
    });
    let held = v_flex()
        .relative()
        .w_full()
        .gap(gap)
        .children(rows)
        .with_spring(
            gpui::ElementId::from(SharedString::from(format!("{id}-scene"))),
            gpui::SpringAnimation::new(crate::motion::REVEAL).to(seen).from(first),
            |held, arrived| held.opacity(arrived.interpolate_clamped(0., 1.)).top(arrived.interpolate(px(20.), px(0.))),
        );
    // Where it is now, for the rail of scenes beside the page.
    let placed = id.clone();
    let place = (!cx.has_global::<Probe>()).then(|| gpui::canvas(move |bounds, window, cx| Scenes::put(placed, bounds, window, cx), |_, _, _, _| {}).absolute().inset_0());
    measured(band.relative().min_h(tall).justify_center(), holds, cx).child(held).children(watcher).children(place).into_any_element()
}

/// Whether scene `id` has come into sight: the page's first always has
/// (it is what the reader arrives at), and the check sees every one.
fn scene_seen(id: &SharedString, cx: &App) -> bool {
    id.ends_with("/0") || cx.has_global::<Probe>() || cx.try_global::<Seen>().is_some_and(|seen| seen.0.contains(id))
}

/// The scenes of the page, in order, each where it was last drawn, and
/// which one the reader is in: the last whose top has passed 45% of the
/// window's height.
#[derive(Default)]
pub struct Scenes {
    pub places: Vec<(SharedString, gpui::Bounds<Pixels>)>,
    pub current: usize,
}

impl gpui::Global for Scenes {}

impl Scenes {
    /// Scene `id` was drawn at `bounds`. When that changes which scene
    /// the reader is in, the page is drawn again, so the rail follows.
    fn put(id: SharedString, bounds: gpui::Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let line = window.viewport_size().height * 0.45;
        let scenes = cx.default_global::<Scenes>();
        match scenes.places.iter_mut().find(|(placed, _)| *placed == id) {
            Some(place) => place.1 = bounds,
            None => scenes.places.push((id, bounds)),
        }
        scenes.places.sort_by(|a, b| a.1.top().partial_cmp(&b.1.top()).unwrap_or(std::cmp::Ordering::Equal));
        let current = scenes.places.iter().rposition(|(_, bounds)| bounds.top() <= line).unwrap_or(0);
        if current != scenes.current {
            scenes.current = current;
            window.refresh();
        }
    }
}

fn badge(count: f32, holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    Badge::new().count(count as usize).children(inside(holds, kept, window, cx)).into_any_element()
}

fn breadcrumb(holds: &[Part]) -> AnyElement {
    Breadcrumb::new().children(holds.iter().map(|crumb| BreadcrumbItem::new(shown(crumb.words.clone())))).into_any_element()
}

/// A press calls the tool the page gives it; with none, it does nothing.
fn button(id: SharedString, label: SharedString, call: Option<Call>, look: ButtonLook, size: Size, kept: &Kept) -> AnyElement {
    let kept = kept.clone();
    let button = Button::new(id)
        .label(label)
        .with_size(library_size(size))
        .when_some(call, |button, call| button.on_click(move |_, window, cx| crate::press(call.clone(), &kept, window, cx)));
    match look {
        ButtonLook::Primary => button.primary(),
        ButtonLook::Quiet => button.ghost(),
        ButtonLook::Danger => button.danger(),
    }
    .into_any_element()
}

fn card(title: Option<SharedString>, look: CardLook, holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    if look == CardLook::Glass {
        return glass_card(title, holds, kept, window, cx);
    }
    let dim = dimmed(holds, cx);
    // Drawn here, not by the library, so a card in a band takes the band's
    // colours. Alone, it fills its place; beside others in a row, they share it.
    let shown = &cx.global::<CurrentLook>().0;
    let tile = px(shown.size(token::SIZE_TILE));
    let inset = px(shown.size(token::SPACE_INSET_MD));
    let radius = px(shown.size(token::RADIUS_MD));
    let (fill, border, accent) = (hsla(shown.color(token::COLOR_CARD)), hsla(shown.color(token::COLOR_BORDER)), hsla(shown.color(token::COLOR_ACCENT)));
    let heading = hsla(shown.color(token::COLOR_TEXT_SECONDARY));
    let card = v_flex().flex_1().min_w(tile).gap(gap(cx));
    let card = match look {
        CardLook::Glass => unreachable!("drawn above"),
        CardLook::Filled => card.p(inset).rounded(radius).bg(fill).border_1().border_color(border),
        CardLook::Outlined => card.p(inset).rounded(radius).border_1().border_color(border),
        CardLook::Plain => card,
        CardLook::Rail => card.pl(inset).border_l_2().border_color(accent),
    };
    // A card answers the pointer: a tile lifts towards it, its edge in the
    // accent and a shadow under it; a rail card's ground warms. Its place
    // stays where it was, so nothing around it moves.
    let lifted = BoxShadow { color: hsla(shown.color(token::COLOR_SHADOW)), offset: point(px(0.), px(6.)), blur_radius: px(18.), spread_radius: px(0.), inset: false };
    let card = card
        .relative()
        .when(matches!(look, CardLook::Filled | CardLook::Outlined), |card| card.hover(move |card| card.top(px(-2.)).border_color(accent).shadow(vec![lifted.clone()])))
        .when(look == CardLook::Rail, |card| card.hover(move |card| card.bg(accent.opacity(0.05))))
        .when(dim, |card| card.opacity(DIM));
    let held = in_record(holds, kept, window, cx);
    card.when_some(title, |card, title| card.child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(heading).child(title)))
        .child(held)
        .into_any_element()
}

/// How faint a record the lens passes over is: still readable, plainly
/// behind the ones it lights.
const DIM: f32 = 0.28;

/// The skill the reader picked by its tag, if any: the records that use it
/// stay lit, the rest go faint, until the tag is picked again.
#[derive(Default)]
pub struct Lens(pub Option<SharedString>);

impl gpui::Global for Lens {}

/// True while a record's own elements are drawn (a card's, an opening
/// line's): only a tag there picks a skill. A tag elsewhere (the facts
/// under a name) only says something.
#[derive(Default)]
struct InRecord(bool);

impl gpui::Global for InRecord {}

/// `holds` drawn as a record's elements, one under the next.
fn in_record(holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> Div {
    let was = std::mem::replace(&mut cx.default_global::<InRecord>().0, true);
    let held = stack(holds, kept, window, cx);
    cx.default_global::<InRecord>().0 = was;
    held
}

/// The tags `nodes` hold, at any depth.
fn tags_in(nodes: &[Node], into: &mut Vec<Words>) {
    for node in nodes {
        match &node.element {
            Element::Tag { text, .. } => into.push(text.clone()),
            Element::Card { holds, .. } | Element::Row { holds } | Element::Collapsible { holds, .. } | Element::Band { holds, .. } | Element::Scene { holds, .. } => tags_in(holds, into),
            _ => {}
        }
    }
}

/// Whether the lens passes over what `holds` makes: a skill is picked, the
/// record names its tools, and the picked one is not among them.
fn dimmed(holds: &[Node], cx: &App) -> bool {
    let Some(lens) = cx.try_global::<Lens>().and_then(|lens| lens.0.clone()) else {
        return false;
    };
    let mut tags = Vec::new();
    tags_in(holds, &mut tags);
    !tags.is_empty() && !tags.iter().any(|tag| tag.eq_ignore_ascii_case(&lens))
}

/// A card as a layer of glass on the work canvas (glass.rs): a tint of
/// `color-card` the canvas's frost shows through (never a second frost),
/// a rim of `color-glass-edge`, a `color-highlight` line along its top
/// where light catches it, a small soft shadow under it (it is a thin
/// layer, nearer than the canvas), and corners concentric with the
/// canvas's. Colour sits on what it holds, never on the tint.
fn glass_card(title: Option<SharedString>, holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = &cx.global::<bridge::CurrentLook>().0;
    let radius = px(glass::card_radius(look));
    let inset = px(look.size(token::SPACE_INSET_MD));
    let tint = hsla(look.color(token::COLOR_CARD));
    let edge = hsla(look.color(token::COLOR_GLASS_EDGE));
    let highlight = hsla(look.color(token::COLOR_HIGHLIGHT));
    let shadow = BoxShadow { color: hsla(look.color(token::COLOR_SHADOW)), offset: point(px(0.), px(2.)), blur_radius: px(8.), spread_radius: px(0.), inset: false };
    let heading = hsla(look.color(token::COLOR_TEXT_SECONDARY));
    // The highlight runs between the corners' curves, so it never crosses the rim.
    let shine = div().absolute().top_0().left(radius).right(radius).h(px(1.)).bg(highlight);
    // Beside others in a row, it keeps `size-tile` across; narrower, the
    // row wraps it to the next line, as tiles do.
    let tile = px(look.size(token::SIZE_TILE));
    v_flex()
        .relative()
        .flex_1()
        .min_w(tile)
        .gap(inset)
        .p(inset)
        .rounded(radius)
        .bg(tint)
        .border_1()
        .border_color(edge)
        .shadow(vec![shadow])
        .child(shine)
        .when_some(title, |card, title| card.child(div().text_sm().font_weight(gpui::FontWeight::SEMIBOLD).text_color(heading).child(title)))
        .child(stack(holds, kept, window, cx))
        .into_any_element()
}

fn checkbox(id: SharedString, label: SharedString, on: bool, kept: &mut Kept, cx: &mut App) -> AnyElement {
    let ticked = remember(kept, &id, cx, || on);
    Checkbox::new(id)
        .label(label)
        .checked(*ticked.read(cx))
        .on_click(move |&now, window, cx| set(&ticked, now, window, cx))
        .into_any_element()
}

fn clipboard(id: SharedString, text: SharedString) -> AnyElement {
    Clipboard::new(id).value(text).into_any_element()
}

/// Which opening line is open: none picked yet (each as its page says), or
/// the one picked last (or none, once it was closed), and how many times
/// one was opened, so each opening arrives afresh.
#[derive(Default)]
pub struct Opened(pub Option<Option<SharedString>>, pub u32);

impl gpui::Global for Opened {}

fn collapsible(id: SharedString, title: SharedString, open: bool, aside: Option<SharedString>, secondary: Option<SharedString>, holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let (picked, opening) = cx.try_global::<Opened>().map_or((None, 0), |opened| (opened.0.clone(), opened.1));
    let now = match picked {
        Some(which) => which.as_ref() == Some(&id),
        None => open,
    };
    let dim = dimmed(holds, cx);
    let shown = &cx.global::<CurrentLook>().0;
    let size = |token| px(shown.size(token));
    let colour = |token| hsla(shown.color(token));
    let (quiet, words, accent) = (colour(token::COLOR_TEXT_SECONDARY), colour(token::COLOR_TEXT_PRIMARY), colour(token::COLOR_ACCENT));
    let rail = size(token::SIZE_RAIL);
    // The line itself: the date in the rail, the title and its quieter
    // words, and a mark saying it opens; the whole line is what is picked.
    let toggled = id.clone();
    // On a phone the rail would leave the title no room: the date sits
    // over the title instead of beside it.
    let across = cx.try_global::<Probe>().map_or(window.viewport_size().width, |probe| px(probe.width));
    let narrow = across < px(640.);
    let date = aside.map(|aside| div().flex_none().text_size(size(token::FONT_SIZE_SMALL)).line_height(relative(1.9)).font_weight(FontWeight::MEDIUM).text_color(quiet).when(!narrow, |date| date.w(rail - px(6.))).child(aside));
    let (beside, over) = if narrow { (None, date) } else { (date, None) };
    let line = h_flex()
        .w_full()
        .min_w_0()
        .flex_wrap()
        .gap_x(px(8.))
        .items_end()
        .child(div().min_w_0().text_size(size(token::FONT_SIZE_TITLE)).line_height(relative(1.4)).font_weight(FontWeight::SEMIBOLD).child(title))
        .when_some(secondary, |line, secondary| line.child(div().text_size(size(token::FONT_SIZE_SMALL)).line_height(relative(1.9)).text_color(quiet).child(secondary)));
    let head = h_flex()
        .id(id.clone())
        .w_full()
        .items_start()
        .gap(px(8.))
        .py(px(6.))
        .px(px(6.))
        .rounded(size(token::RADIUS_SM))
        .cursor_pointer()
        .hover(move |head| head.bg(words.opacity(0.05)))
        .children(beside)
        .child(v_flex().flex_1().min_w_0().children(over).child(line))
        .child(div().flex_none().text_size(size(token::FONT_SIZE_TITLE)).line_height(relative(1.4)).text_color(if now { accent } else { quiet }).child(if now { "−" } else { "+" }))
        .on_click(move |_, window, cx| {
            let opened = cx.default_global::<Opened>();
            opened.0 = Some((!now).then(|| toggled.clone()));
            opened.1 += 1;
            window.refresh();
        });
    // Open: what it holds, under the title, rising into place.
    let body = now.then(|| {
        let held = in_record(holds, kept, window, cx);
        div()
            .relative()
            .w_full()
            .pl(if narrow { px(6.) } else { rail + px(8.) })
            .pr(px(6.))
            .pb(px(12.))
            .child(held)
            .with_spring(
                gpui::ElementId::from(SharedString::from(format!("{id}-open-{opening}"))),
                gpui::SpringAnimation::new(crate::motion::ANSWER).to(true).from(cx.has_global::<Probe>()),
                |body, arrived| body.opacity(arrived.interpolate_clamped(0., 1.)).top(arrived.interpolate(px(-6.), px(0.))),
            )
    });
    v_flex().w_full().child(head).children(body).when(dim, |line| line.opacity(DIM)).into_any_element()
}

fn color_picker(id: SharedString, label: Option<SharedString>, kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = kept.get_or_make(&id, || cx.new(|cx| ColorPickerState::new(window, cx)));
    ColorPicker::new(&state).when_some(label, |picker, label| picker.label(label)).into_any_element()
}

fn command(id: SharedString, placeholder: Option<SharedString>, holds: Arc<[Part]>, kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = kept.get_or_make(&id, || cx.new(|cx| CommandState::new(window, cx)));
    let kept = kept.clone();
    Command::new(&state)
        .items(holds.iter().map(|part| CommandItem::new().label(shown(part.words.clone()))))
        .when_some(placeholder, |command, words| command.placeholder(words))
        .on_confirm(move |picked, window, cx| {
            if let Some(call) = holds.get(picked.row).and_then(|part| part.call.clone()) {
                crate::press(call, &kept, window, cx);
            }
        })
        .into_any_element()
}

fn description_list(holds: &[Part], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    // The names take a share of the list's own width, not a fixed one, so
    // what they stand for keeps room in a narrow column.
    // Large: its cells are padded 12 across and 6 down, room for values in
    // the body size (the names are smaller), so no word meets a cell's edge.
    let mut list = DescriptionList::new().columns(1).label_width(gpui::relative(0.4)).large();
    for part in holds {
        list = list.item(shown(part.words.clone()), stack(&part.holds, kept, window, cx).into_any_element(), 1);
    }
    // It fills the width it is given: the names' share is of that.
    div().w_full().child(list).into_any_element()
}

fn dialog(id: SharedString, opens: SharedString, title: SharedString, holds: Arc<[Node]>, kept: &Kept) -> AnyElement {
    let kept = kept.clone();
    Button::new(id.clone())
        .label(opens)
        .on_click(move |_, window, cx| {
            let (title, holds, kept) = (title.clone(), holds.clone(), kept.clone());
            // It opens as the page says, whatever was done in it before.
            kept.forget_inside(&id);
            window.open_dialog(cx, move |dialog, window, cx| dialog.title(title.clone()).child(stack(&holds, &mut kept.clone(), window, cx)));
        })
        .into_any_element()
}

fn empty(title: SharedString, about: Option<SharedString>, holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let header = EmptyHeader::new()
        .title(EmptyTitle::new().child(title))
        .when_some(about, |header, about| header.description(EmptyDescription::new().child(about)));
    Empty::new().header(header).content(EmptyContent::new().children(inside(holds, kept, window, cx))).into_any_element()
}

fn form(holds: &[Part], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let mut form = v_form();
    for part in holds {
        form = form.child(field().label(shown(part.words.clone())).child(stack(&part.holds, kept, window, cx)));
    }
    div().w_full().child(form).into_any_element()
}

fn hover_card(id: SharedString, text: SharedString, holds: Arc<[Node]>, kept: &Kept) -> AnyElement {
    let kept = kept.clone();
    HoverCard::new(id)
        .trigger(Label::new(text))
        .content(move |_, window, cx| stack(&holds, &mut kept.clone(), window, cx))
        .into_any_element()
}

fn input(id: SharedString, placeholder: Option<SharedString>, starts: Option<SharedString>, kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = kept.get_or_make(&id, || {
        cx.new(|cx| InputState::new(window, cx).placeholder(placeholder.unwrap_or_default()).default_value(starts.unwrap_or_default()))
    });
    Input::new(&state).into_any_element()
}

fn kbd(keys: SharedString, cx: &App) -> AnyElement {
    // Not such keys: what was written shows, as words.
    Keystroke::parse_with_os(&keys, cx.platform_info().os)
        .map_or_else(|_| div().child(keys.clone()).into_any_element(), |keystroke| Kbd::new(keystroke).into_any_element())
}

fn label(id: SharedString, text: SharedString, secondary: Option<SharedString>, look: LabelLook, window: &Window, cx: &App) -> AnyElement {
    let shown = &cx.global::<bridge::CurrentLook>().0;
    let size = |token| px(shown.size(token));
    let colour = |token| bridge::hsla(shown.color(token));
    // The largest words shrink with a narrow window, so a name or a figure
    // never runs past a phone's width.
    let across = f32::from(window.viewport_size().width);
    let large = |token, most: f32| px(shown.size(token).min(across * most));
    // Drawn here, not by the library, so its colours are the band's.
    // Free to narrow below its words' width, so long words wrap in the room
    // it is given instead of pushing past it.
    let words = div().min_w_0();
    // The largest words are set in the display face, at its one weight.
    let display = |words: gpui::Div| words.font_family(skeleton_core::DISPLAY_FONT).font_weight(FontWeight::NORMAL);
    // Each look: its size from the tokens, a line a little taller than the
    // words (tighter as they grow), its weight, and its colour.
    let words = match look {
        LabelLook::Body => words.text_size(size(token::FONT_SIZE_BODY)).line_height(relative(1.6)).max_w(size(token::SIZE_READING)),
        LabelLook::Name => display(words.text_size(large(token::FONT_SIZE_DISPLAY, 0.088)).line_height(relative(1.05)).font_weight(FontWeight::SEMIBOLD)),
        LabelLook::Heading => display(words.text_size(large(token::FONT_SIZE_HEADING, 0.068)).line_height(relative(1.25)).font_weight(FontWeight::SEMIBOLD)),
        LabelLook::Title => words.text_size(size(token::FONT_SIZE_TITLE)).line_height(relative(1.4)).font_weight(FontWeight::SEMIBOLD),
        LabelLook::Lead => words.text_size(size(token::FONT_SIZE_TITLE)).line_height(relative(1.55)).text_color(colour(token::COLOR_TEXT_SECONDARY)).max_w(size(token::SIZE_READING)),
        LabelLook::Meta => words.text_size(size(token::FONT_SIZE_SMALL)).line_height(relative(1.5)).font_weight(FontWeight::MEDIUM).text_color(colour(token::COLOR_TEXT_SECONDARY)),
        LabelLook::Statement => display(words.text_size(large(token::FONT_SIZE_STATEMENT, 0.064)).line_height(relative(1.25)).font_weight(FontWeight::SEMIBOLD).max_w(px(shown.size(token::SIZE_READING) * 1.1))),
        LabelLook::Stat => display(words.text_size(size(token::FONT_SIZE_HEADING)).line_height(relative(1.2)).font_weight(FontWeight::SEMIBOLD).text_color(colour(token::COLOR_TEXT_ACCENT))),
        LabelLook::Figure => display(words.text_size(large(token::FONT_SIZE_FIGURE, 0.13)).line_height(relative(1.0)).font_weight(FontWeight::SEMIBOLD).text_color(colour(token::COLOR_TEXT_ACCENT))),
        LabelLook::Year => words.flex_none().w(size(token::SIZE_RAIL)).text_size(size(token::FONT_SIZE_SMALL)).line_height(relative(1.7)).font_weight(FontWeight::MEDIUM).text_color(colour(token::COLOR_TEXT_SECONDARY)),
        LabelLook::Kicker => words.text_size(size(token::FONT_SIZE_SMALL)).line_height(relative(1.4)).font_weight(FontWeight::SEMIBOLD).text_color(colour(token::COLOR_TEXT_ACCENT)),
        LabelLook::Accent => words.text_size(size(token::FONT_SIZE_BODY)).line_height(relative(1.5)).font_weight(FontWeight::MEDIUM).text_color(colour(token::COLOR_TEXT_ACCENT)),
    };
    // A figure in a scene counts up from nothing the moment the scene
    // comes into sight, so the eye sees how far it goes.
    let revealed = cx.try_global::<Revealed>().is_some_and(|revealed| revealed.0);
    if look == LabelLook::Figure && secondary.is_none() && revealed && !cx.has_global::<Probe>() && !cx.reduce_motion() {
        if let Some(count) = Count::read(&text) {
            return words
                .with_animation(
                    gpui::ElementId::from(SharedString::from(format!("{id}-count"))),
                    gpui::Animation::new(std::time::Duration::from_millis(1100)).with_easing(gpui::ease_out_quint()),
                    move |words, done| words.child(count.at(done)),
                )
                .into_any_element();
        }
    }
    let quiet = colour(token::COLOR_TEXT_SECONDARY);
    match secondary {
        // The quieter words follow on the same line when there is room.
        Some(secondary) => h_flex().flex_wrap().min_w_0().gap_x(px(8.)).items_end().child(words.child(text)).child(div().text_color(quiet).text_size(size(token::FONT_SIZE_SMALL)).line_height(relative(1.7)).child(secondary)).into_any_element(),
        None => words.child(text).into_any_element(),
    }
}

/// True while a scene that has come into sight draws what it holds: a
/// figure there counts up.
#[derive(Default)]
struct Revealed(bool);

impl gpui::Global for Revealed {}

/// A figure as a number with words around it ("10M+": "", 10, "M+"), so it
/// can be counted up to.
struct Count {
    before: String,
    number: f64,
    places: usize,
    after: String,
}

impl Count {
    /// The figure's number, if it has one.
    fn read(figure: &str) -> Option<Count> {
        let start = figure.find(|c: char| c.is_ascii_digit())?;
        let end = figure[start..].find(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(figure.len(), |end| start + end);
        let digits = figure[start..end].trim_end_matches('.');
        let number = digits.parse().ok()?;
        let places = digits.split_once('.').map_or(0, |(_, places)| places.len());
        Some(Count { before: figure[..start].to_string(), number, places, after: figure[start + digits.len()..].to_string() })
    }

    /// The figure `done` of the way up (0 to 1).
    fn at(&self, done: f32) -> String {
        format!("{}{:.*}{}", self.before, self.places, self.number * f64::from(done), self.after)
    }
}

/// Words that open `address`, in the accent; drawn here so a link in a
/// band takes the band's accent.
fn link(id: SharedString, text: SharedString, address: SharedString, cx: &App) -> AnyElement {
    let shown = &cx.global::<CurrentLook>().0;
    let accent = hsla(shown.color(token::COLOR_TEXT_ACCENT));
    let line = hsla(shown.color(token::COLOR_BORDER));
    div()
        .id(id)
        .cursor_pointer()
        .text_color(accent)
        .font_weight(FontWeight::MEDIUM)
        .border_b_1()
        .border_color(line)
        .hover(move |link| link.border_color(accent))
        .on_click(move |_, _, cx| cx.open_url(&address))
        .child(text)
        .into_any_element()
}

fn menu(id: SharedString, label: SharedString, holds: Arc<[Part]>, kept: &Kept) -> AnyElement {
    let kept = kept.clone();
    let item = move |part: &Part| {
        let kept = kept.clone();
        PopupMenuItem::new(shown(part.words.clone())).when_some(part.call.clone(), |item, call| item.on_click(move |_, window, cx| crate::press(call.clone(), &kept, window, cx)))
    };
    Button::new(id)
        .label(label)
        .dropdown_menu(move |menu, _, _| holds.iter().fold(menu, |menu, part| menu.item(item(part))))
        .into_any_element()
}

fn notification(id: SharedString, label: SharedString, message: SharedString, title: Option<SharedString>, look: NotificationLook) -> AnyElement {
    let kind = match look {
        NotificationLook::Info => NotificationType::Info,
        NotificationLook::Success => NotificationType::Success,
        NotificationLook::Warning => NotificationType::Warning,
        NotificationLook::Error => NotificationType::Error,
    };
    Button::new(id)
        .label(label)
        .on_click(move |_, window, cx| {
            let note = Notification::new().with_type(kind).message(message.clone());
            window.push_notification(note.when_some(title.clone(), |note, title| note.title(title)), cx);
        })
        .into_any_element()
}

fn pagination(id: SharedString, pages: f32, kept: &mut Kept, cx: &mut App) -> AnyElement {
    let page = remember(kept, &id, cx, || 1);
    // Arrows instead of words, and three numbers at most: it fits a phone's card.
    Pagination::new(id)
        .compact()
        .visible_pages(3)
        .total_pages(pages as usize)
        .current_page(*page.read(cx))
        .on_click(move |&now, window, cx| set(&page, now, window, cx))
        .into_any_element()
}

fn popover(id: SharedString, opens: SharedString, holds: Arc<[Node]>, kept: &Kept) -> AnyElement {
    let kept = kept.clone();
    Popover::new(id.clone())
        .trigger(Button::new(id).label(opens))
        .content(move |_, window, cx| stack(&holds, &mut kept.clone(), window, cx))
        .into_any_element()
}

fn progress(id: SharedString, percent: f32) -> AnyElement {
    Progress::new(id).value(percent).into_any_element()
}

fn radio(id: SharedString, holds: &[Part], kept: &mut Kept, cx: &mut App) -> AnyElement {
    let picked = remember(kept, &id, cx, || 0);
    RadioGroup::vertical(id)
        .children(words(holds))
        .selected_index(Some(*picked.read(cx)))
        .on_click(move |&now, window, cx| set(&picked, now, window, cx))
        .into_any_element()
}

fn rating(id: SharedString, stars: f32, kept: &mut Kept, cx: &mut App) -> AnyElement {
    let given = remember(kept, &id, cx, || stars as usize);
    Rating::new(id).value(*given.read(cx)).on_click(move |&now, window, cx| set(&given, now, window, cx)).into_any_element()
}

fn row(holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let gap = gap(cx);
    // Cards side by side share the row and stand as tall as the tallest,
    // as tiles do, whatever each holds; small things (a name beside its
    // picture) centre.
    let tiles = holds.iter().any(|node| matches!(node.element, Element::Card { .. }));
    // A row of nothing but cards lays them out evenly: as many on a line as
    // divide them and fit `size-tile`, so four make one line, two of two, or
    // four of one, never three and one.
    let even = tiles && holds.len() > 1 && holds.iter().all(|node| matches!(node.element, Element::Card { .. }));
    let room = cx.try_global::<Room>().map(|room| room.0);
    let tile = cx.global::<CurrentLook>().0.size(token::SIZE_TILE);
    let width = room.filter(|_| even).map(|room| {
        let count = holds.len();
        let fits = |per: usize| per as f32 * tile + (per - 1) as f32 * f32::from(gap) <= room;
        let per = (1..=count).rev().find(|per| count % per == 0 && fits(*per)).unwrap_or(1);
        // A pixel short of the share, so rounding never pushes one onto the next line.
        ((room - (per - 1) as f32 * f32::from(gap)) / per as f32 - 1.).floor()
    });
    let row = h_flex().flex_wrap().w_full().gap(gap).when(tiles, |row| row.items_stretch());
    let drawn = inside(holds, kept, window, cx);
    let drawn = drawn.into_iter().map(|drawn| match width {
        Some(width) => div().flex().flex_none().w(px(width)).child(drawn).into_any_element(),
        None => drawn,
    });
    measured(row, holds, cx).children(drawn).into_any_element()
}

fn select(id: SharedString, holds: &[Part], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let state =
        kept.get_or_make(&id, || cx.new(|cx| SelectState::new(words(holds), Some(IndexPath::default()), window, cx)));
    Select::new(&state).into_any_element()
}

fn separator() -> AnyElement {
    Separator::horizontal().w_full().into_any_element()
}

fn sheet(id: SharedString, opens: SharedString, title: SharedString, holds: Arc<[Node]>, kept: &Kept) -> AnyElement {
    let kept = kept.clone();
    Button::new(id)
        .label(opens)
        .on_click(move |_, window, cx| {
            let (title, holds, kept) = (title.clone(), holds.clone(), kept.clone());
            window.open_sheet(cx, move |sheet, window, cx| sheet.title(title.clone()).child(stack(&holds, &mut kept.clone(), window, cx)));
        })
        .into_any_element()
}

fn shimmer(id: SharedString, text: SharedString) -> AnyElement {
    ShimmerText::new(text).id(id).into_any_element()
}

fn skeleton() -> AnyElement {
    Skeleton::new().w_full().into_any_element()
}

fn slider(id: SharedString, start: f32, kept: &mut Kept, cx: &mut App) -> AnyElement {
    let state = kept.get_or_make(&id, || cx.new(|_| SliderState::new().min(0.).max(100.).default_value(start)));
    div().w_full().child(Slider::new(&state)).into_any_element()
}

fn spinner(size: Size) -> AnyElement {
    Spinner::new().with_size(library_size(size)).into_any_element()
}

fn stepper(id: SharedString, holds: &[Part], kept: &mut Kept, cx: &mut App) -> AnyElement {
    let step = remember(kept, &id, cx, || 0);
    Stepper::new(id)
        .w_full()
        .items(holds.iter().map(|part| StepperItem::new().child(shown(part.words.clone()))))
        .selected_index(*step.read(cx))
        .on_click(move |&now, window, cx| set(&step, now, window, cx))
        .into_any_element()
}

fn switch(id: SharedString, label: SharedString, on: bool, kept: &mut Kept, cx: &mut App) -> AnyElement {
    let turned = remember(kept, &id, cx, || on);
    Switch::new(id)
        .label(label)
        .checked(*turned.read(cx))
        .on_click(move |&now, window, cx| set(&turned, now, window, cx))
        .into_any_element()
}

fn tab(id: SharedString, holds: &[Part], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = remember(kept, &id, cx, || 0);
    let now = *picked.read(cx);
    let bar = TabBar::new(id)
        .children(holds.iter().map(|part| Tab::new().label(shown(part.words.clone()))))
        .selected_index(now)
        .on_click(move |&now, window, cx| set(&picked, now, window, cx));
    let shown = holds.get(now).map(|part| stack(&part.holds, kept, window, cx));
    v_flex().w_full().gap(gap(cx)).child(bar).children(shown).into_any_element()
}

/// A small pill of words. Drawn here, so a tag in a band takes its colours:
/// the quiet one a hairline pill in the band's quiet words, the rest their
/// colour on a wash of it.
fn tag(id: SharedString, text: SharedString, look: TagLook, size: Size, cx: &App) -> AnyElement {
    let shown = &cx.global::<CurrentLook>().0;
    let colour = |token| hsla(shown.color(token));
    // In a record, a tag is a skill the reader can pick: picked, it takes
    // the accent and the lens lights the records that use it.
    let picks = cx.try_global::<InRecord>().is_some_and(|in_record| in_record.0);
    let picked = picks && cx.try_global::<Lens>().and_then(|lens| lens.0.as_ref()).is_some_and(|lens| lens.eq_ignore_ascii_case(&text));
    let look = if picked { TagLook::Primary } else { look };
    let (words, wash) = match look {
        TagLook::Primary => (colour(token::COLOR_TEXT_ACCENT), colour(token::COLOR_ACCENT).opacity(0.14)),
        TagLook::Quiet => (colour(token::COLOR_TEXT_PRIMARY), colour(token::COLOR_TEXT_PRIMARY).opacity(0.07)),
        TagLook::Success => (colour(token::COLOR_SUCCESS), colour(token::COLOR_SUCCESS).opacity(0.14)),
        TagLook::Warning => (colour(token::COLOR_WARNING), colour(token::COLOR_WARNING).opacity(0.14)),
        TagLook::Danger => (colour(token::COLOR_ERROR), colour(token::COLOR_ERROR).opacity(0.14)),
    };
    let (across, down, text_size) = match size {
        Size::Small => (px(6.), px(1.), px(12.)),
        _ => (px(10.), px(3.), px(shown.size(token::FONT_SIZE_SMALL))),
    };
    let accent = colour(token::COLOR_ACCENT);
    let pill = div()
        .flex_none()
        .px(across)
        .py(down)
        .rounded(px(shown.size(token::RADIUS_SM)))
        .bg(wash)
        .text_color(words)
        .text_size(text_size)
        .font_weight(FontWeight::MEDIUM)
        .child(text.clone());
    if !picks {
        return pill.into_any_element();
    }
    pill.id(id)
        .cursor_pointer()
        .hover(move |pill| pill.bg(accent.opacity(0.22)))
        .on_click(move |_, window, cx| {
            cx.default_global::<Lens>().0 = (!picked).then(|| text.clone());
            window.refresh();
        })
        .into_any_element()
}

fn tooltip(id: SharedString, text: SharedString, holds: &[Node], kept: &mut Kept, window: &mut Window, cx: &mut App) -> AnyElement {
    h_flex()
        .id(id)
        .tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx))
        .children(inside(holds, kept, window, cx))
        .into_any_element()
}
