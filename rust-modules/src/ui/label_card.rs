//! **The parts of the label**: what the box of a rented tape is made of, shared by every screen
//! that shows a title. A printed amber block carries printed field names with handwritten values,
//! and a genre is a strip of coloured tape with its name written on it (`desktop/DESIGN.md`).

use super::{label::{HAlign, Label, VAlign}, machine::Measure, theme, Painter, Rect};
use crate::text::FontRole;

/// One printed field: its name, and the value somebody wrote in by hand.
pub(crate) struct Field {
    pub(crate) name: &'static str,
    pub(crate) value: String,
}

/// The height of a row of fields, rules included.
pub(crate) const FIELDS_H: f32 = 100.0;
/// The hairline that rules a label.
const RULE: f32 = 2.0;
/// Air between a field's own left rule and its text.
const FIELD_PAD: f32 = 20.0;
/// How strong the printed rules are against the amber.
const RULE_A: f32 = 0.35;

/// Draw `fields` as equal columns ruled above, below and between, in label ink.
pub(crate) fn draw_fields(p: Painter, frame: Rect, fields: &[Field], measure: &dyn Measure) {
    if fields.is_empty() {
        return;
    }
    let rule = theme::with_a(theme::FOCUS_INK, RULE_A);
    for y in [frame.y, frame.y + frame.h - RULE] {
        p.rect(Rect::new(frame.x, y, frame.w, RULE), 0.0, rule, rule, 0.0);
    }
    let col_w = frame.w / fields.len() as f32;
    for (i, field) in fields.iter().enumerate() {
        let left = frame.x + i as f32 * col_w;
        let pad = if i == 0 { 0.0 } else { FIELD_PAD };
        if i > 0 {
            p.rect(Rect::new(left, frame.y, RULE, frame.h), 0.0, rule, rule, 0.0);
        }
        let w = col_w - pad - FIELD_PAD;
        let row = |top: f32, h: f32| Rect::new(left + pad, frame.y + top, w, h);
        draw_line(p, field.name, theme::size::MICRO, FontRole::InterfaceMedium, row(10.0, 28.0), measure);
        draw_line(p, &field.value, theme::size::HEADLINE, FontRole::Marker, row(40.0, 50.0), measure);
    }
}

fn draw_line(p: Painter, text: &str, sz: i32, role: FontRole, frame: Rect, measure: &dyn Measure) {
    let text = crate::text::elide_by(text, frame.w, false, |t| role_width(role, t, sz, measure));
    if let Ok(cs) = std::ffi::CString::new(text) {
        Label::new(cs.as_ptr(), sz, theme::FOCUS_INK)
            .face(role)
            .v(VAlign::Middle)
            .draw(p, frame);
    }
}

pub(crate) fn role_width(role: FontRole, text: &str, sz: i32, measure: &dyn Measure) -> f32 {
    std::ffi::CString::new(text).map_or(0.0, |cs| {
        crate::kern::layout_width(role, &cs, sz, || measure.width_str(text, sz, true))
    })
}

/// The height of a strip of genre tape.
pub(crate) const TAPE_H: f32 = 52.0;
const TAPE_PAD: f32 = 22.0;

/// The tape a genre is written on. The six the store keeps a colour for have their own; any other
/// genre is written on the bone tape. Accepts the server's English name or the localized one.
pub(crate) fn tape_colour(genre: &str) -> [f32; 4] {
    let is = |raw: &str| {
        genre.eq_ignore_ascii_case(raw) || genre == crate::metadata::localized_genre(raw)
    };
    theme::GENRE_TAPES
        .iter()
        .find(|(raw, _)| is(raw))
        .map_or(theme::TAPE_BONE, |(_, colour)| *colour)
}

/// How wide `genre`'s strip is.
pub(crate) fn tape_w(genre: &str, measure: &dyn Measure) -> f32 {
    role_width(FontRole::Marker, genre, theme::size::BODY, measure) + 2.0 * TAPE_PAD
}

/// Stick `genre`'s tape with its top-left corner at (`x`, `y`). Returns its width.
pub(crate) fn draw_tape(p: Painter, x: f32, y: f32, genre: &str, measure: &dyn Measure) -> f32 {
    let r = Rect::new(x, y, tape_w(genre, measure), TAPE_H);
    let colour = tape_colour(genre);
    p.rect(r, 0.0, colour, colour, 0.0);
    if let Ok(cs) = std::ffi::CString::new(genre) {
        Label::new(cs.as_ptr(), theme::size::BODY, theme::FOCUS_INK)
            .face(FontRole::Marker)
            .h(HAlign::Center)
            .v(VAlign::Middle)
            .draw(p, r);
    }
    r.w
}

/// The amber band a title is printed on, with its text starting at `text_x`. One line: what does
/// not fit is elided at the band's own right margin.
pub(crate) fn draw_title_band(p: Painter, band: Rect, text_x: f32, title: &str, measure: &dyn Measure) {
    p.rect(band, 0.0, theme::FOCUS_PLATE, theme::FOCUS_PLATE, 0.0);
    let w = band.x + band.w - super::consts::MARGIN_X - text_x;
    let title = crate::text::elide_by(title, w, false, |t| {
        role_width(FontRole::Display, t, theme::size::DISPLAY, measure)
    });
    if let Ok(cs) = std::ffi::CString::new(title) {
        Label::new(cs.as_ptr(), theme::size::DISPLAY, theme::FOCUS_INK)
            .display()
            .v(VAlign::Middle)
            .draw(p, Rect::new(text_x, band.y, w, band.h));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_genre_keeps_its_colour_in_the_servers_name_and_in_the_interfaces() {
        for (raw, colour) in theme::GENRE_TAPES {
            assert_eq!(tape_colour(raw), colour);
            assert_eq!(tape_colour(&crate::metadata::localized_genre(raw)), colour);
        }
        assert_eq!(tape_colour("Drama"), theme::TAPE_BONE, "no colour of its own");
    }

    #[test]
    fn the_ink_reads_on_every_tape() {
        for (raw, colour) in theme::GENRE_TAPES {
            let c = super::super::widgets::contrast(theme::FOCUS_INK, colour);
            assert!(c >= 4.5, "{raw}: {c}");
        }
        assert!(super::super::widgets::contrast(theme::FOCUS_INK, theme::TAPE_BONE) >= 4.5);
        assert!(super::super::widgets::contrast(theme::FOCUS_INK, theme::FOCUS_PLATE) >= 4.5);
    }
}
