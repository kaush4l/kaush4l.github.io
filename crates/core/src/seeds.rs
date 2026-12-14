//! A theme's colours from five seeds (docs/design/three-folders.md, Theme):
//! a variation may say only `body`, `surface`, `text`, `quiet` and
//! `accent`, and every colour token comes from them. A token the variation
//! also names by itself keeps that value: a seed only fills what is left.
//! The build script compiles this file too, so shipped themes and themes
//! read while the app runs expand the same way.

use crate::colour::Rgba;

/// The five seeds, in the order a theme writes them.
pub const SEEDS: [&str; 5] = ["body", "surface", "text", "quiet", "accent"];

/// `pairs`, one variation's `key, value` lines as written, with each seed
/// replaced by the tokens it gives. Lines that are not seeds pass through
/// as they are, and win over a token a seed would give. A seed that is not
/// a colour passes through too, so the theme's own check names it.
pub fn expand(pairs: &[(String, String)]) -> Vec<(String, String)> {
    let seed = |name: &str| pairs.iter().find(|(key, _)| key == name).and_then(|(_, value)| Rgba::parse(value));
    let named: Vec<&str> = pairs.iter().map(|(key, _)| key.as_str()).collect();
    let mut out: Vec<(String, String)> =
        pairs.iter().filter(|(key, value)| !(SEEDS.contains(&key.as_str()) && Rgba::parse(value).is_some())).cloned().collect();
    let mut give = |token: &str, colour: Rgba| {
        if !named.contains(&token) {
            out.push((token.to_string(), colour.to_text()));
        }
    };
    // Light or dark, from the body: shadows and rims differ.
    let dark = seed("body").or(seed("surface")).is_some_and(|colour| luminance(colour) < 0.4);
    let ink = if dark { Rgba(0xFFFFFFFF) } else { Rgba(0x000000FF) };
    let paper = if dark { Rgba(0x000000FF) } else { Rgba(0xFFFFFFFF) };
    if let Some(body) = seed("body") {
        give("color-background-body", body);
        give("color-shadow", if dark { Rgba(0x000000B3) } else { with_alpha(seed("text").unwrap_or(ink), 0x12) });
    }
    if let Some(surface) = seed("surface") {
        let text = seed("text").unwrap_or(ink);
        give("color-background-surface", surface);
        give("color-background-muted", mix(surface, text, 0.06));
        give("color-card", mix(surface, text, 0.03));
        give("color-glass", with_alpha(surface, 0xF2));
        let rim = if dark { with_alpha(text, 0x14) } else { Rgba(0xFFFFFFFF) };
        give("color-glass-edge", rim);
        give("color-highlight", rim);
    }
    if let Some(text) = seed("text") {
        give("color-text-primary", text);
        give("color-border", with_alpha(text, 0x14));
        give("color-overlay-hover", with_alpha(text, if dark { 0x0A } else { 0x08 }));
    }
    if let Some(quiet) = seed("quiet") {
        let surface = seed("surface").unwrap_or(paper);
        give("color-text-secondary", quiet);
        give("color-text-disabled", mix(quiet, surface, 0.45));
        give("color-border-control", mix(quiet, surface, 0.35));
    }
    if let Some(accent) = seed("accent") {
        let text = seed("text").unwrap_or(ink);
        give("color-accent", accent);
        give("color-text-accent", accent);
        give("color-accent-hover", mix(accent, text, 0.12));
        give("color-accent-muted", with_alpha(accent, if dark { 0x29 } else { 0x1F }));
        give("color-on-accent", if luminance(accent) > 0.45 { Rgba(0x111111FF) } else { Rgba(0xFFFFFFFF) });
    }
    out
}

/// The tones a band of the page may take (`band.<tone>`; the views a
/// section names, `ui::folders::VIEWS`), each a set of
/// seeds made from the shown variation's own, so every theme, light or
/// dark, gives its own version of each:
/// - `plain`: the page as it is;
/// - `paper`: the surface, a little toward the accent;
/// - `deep`: the words' colour as the ground and the surface as the words
///   (on a dark variation, a ground darker than its surface);
/// - `accent`: the accent as the ground, and what reads on it as the words
///   and the figures.

/// The seeds `tone` gives, from a variation's five, in `SEEDS` order:
/// `expand` makes them every colour. `plain`, or a tone it does not know:
/// none.
pub fn tone(name: &str, [body, surface, text, quiet, accent]: [Rgba; 5]) -> Vec<(String, String)> {
    let dark = luminance(surface) < 0.4;
    let on = |ground: Rgba| if luminance(ground) > 0.45 { Rgba(0x111111FF) } else { Rgba(0xFFFFFFFF) };
    let seeds = match name {
        // Paper sits a step under the page (toward the body and the accent),
        // so it reads as a band, and its cards stay the page's own surface.
        "paper" if dark => {
            let paper = mix(surface, text, 0.05);
            Some([paper, paper, text, quiet, accent])
        }
        "paper" => {
            let paper = mix(mix(surface, body, 0.7), accent, 0.04);
            Some([paper, paper, text, quiet, accent])
        }
        // On a dark variation the page is already dark: a deep band is lifted
        // toward the accent, so it still stands apart from the page.
        "deep" if dark => {
            let ground = mix(surface, accent, 0.10);
            Some([ground, ground, text, mix(text, ground, 0.25), accent])
        }
        "deep" => {
            let ground = mix(text, accent, 0.10);
            let words = surface;
            Some([ground, ground, words, mix(words, ground, 0.25), mix(accent, Rgba(0xFFFFFFFF), 0.40)])
        }
        "accent" => {
            let words = on(accent);
            Some([accent, accent, words, mix(words, accent, 0.12), words])
        }
        _ => None,
    };
    // A card in a band stays the page's surface (on paper, white tiles on
    // the grey band), except on a deep or accent ground, where it takes the band's.
    let card = matches!(name, "paper").then(|| ("color-card".to_string(), surface.to_text()));
    let mut pairs: Vec<(String, String)> = seeds.map_or_else(Vec::new, |seeds| SEEDS.iter().zip(seeds).map(|(seed, colour)| (seed.to_string(), colour.to_text())).collect());
    pairs.extend(card);
    pairs
}

/// How light a colour looks, 0 (black) to 1 (white): the sRGB channels
/// weighted as the eye weighs them (Rec. 709), without the gamma curve,
/// which is enough to tell light from dark.
fn luminance(colour: Rgba) -> f32 {
    let [r, g, b, _] = colour.0.to_be_bytes();
    (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.
}

/// `from`, `amount` of the way towards `to` (0 is `from`), opaque.
fn mix(from: Rgba, to: Rgba, amount: f32) -> Rgba {
    let (a, b) = (from.0.to_be_bytes(), to.0.to_be_bytes());
    let channel = |i: usize| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * amount).round() as u8;
    Rgba(u32::from_be_bytes([channel(0), channel(1), channel(2), 0xFF]))
}

/// `colour` with its alpha set to `alpha`.
fn with_alpha(colour: Rgba, alpha: u8) -> Rgba {
    Rgba(colour.0 & 0xFFFFFF00 | u32::from(alpha))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(lines: &[(&str, &str)]) -> Vec<(String, String)> {
        lines.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
    }

    fn get<'a>(out: &'a [(String, String)], key: &str) -> Option<&'a str> {
        out.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str())
    }

    #[test]
    fn five_seeds_give_every_colour() {
        let out = expand(&pairs(&[("body", "#ECE8E1"), ("surface", "#FFFDF9"), ("text", "#1C1917"), ("quiet", "#6B645C"), ("accent", "#2F45B5")]));
        assert!(SEEDS.iter().all(|seed| get(&out, seed).is_none()), "{out:?}");
        assert_eq!(get(&out, "color-background-body"), Some("#ECE8E1"));
        assert_eq!(get(&out, "color-border"), Some("#1C191714"));
        assert_eq!(get(&out, "color-accent-muted"), Some("#2F45B51F"));
        assert_eq!(get(&out, "color-on-accent"), Some("#FFFFFF"));
        assert_eq!(get(&out, "color-glass-edge"), Some("#FFFFFF"));
        assert_eq!(out.len(), 19);
    }

    #[test]
    fn a_token_named_by_itself_wins_over_its_seed() {
        let out = expand(&pairs(&[("accent", "#F59E0B"), ("color-text-accent", "#FBBF24")]));
        assert_eq!(get(&out, "color-text-accent"), Some("#FBBF24"));
        assert_eq!(get(&out, "color-accent"), Some("#F59E0B"));
        // A bright accent takes dark words on it.
        assert_eq!(get(&out, "color-on-accent"), Some("#111111"));
    }

    #[test]
    fn a_deep_band_swaps_ground_and_words() {
        let light = [Rgba(0xE9EDF1FF), Rgba(0xFFFFFFFF), Rgba(0x0F172AFF), Rgba(0x556070FF), Rgba(0x127A75FF)];
        let deep = expand(&tone("deep", light));
        assert_eq!(get(&deep, "color-text-primary"), Some("#FFFFFF"));
        assert!(get(&deep, "color-background-surface").is_some_and(|ground| ground.starts_with("#0")), "{deep:?}");
        // On the accent, the words are what reads on it.
        let accent = expand(&tone("accent", light));
        assert_eq!(get(&accent, "color-background-surface"), Some("#127A75"));
        assert_eq!(get(&accent, "color-text-accent"), Some("#FFFFFF"));
        assert!(tone("plain", light).is_empty() && tone("none", light).is_empty());
    }

    #[test]
    fn a_dark_body_gives_dark_rims() {
        let out = expand(&pairs(&[("body", "#0A0A0A"), ("surface", "#1A1A1A"), ("text", "#EDEDED")]));
        assert_eq!(get(&out, "color-shadow"), Some("#000000B3"));
        assert_eq!(get(&out, "color-glass-edge"), Some("#EDEDED14"));
    }
}
