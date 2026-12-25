//! Shared geometry and atmospheric curve for a TOP-anchored hero: the home billboard's title,
//! synopsis and action row. Keeping these pure lets the renderer, route narrative and legibility
//! tests use one definition.

use super::{consts::{SCR_H, SCR_W}, widgets::{HERO_BASE_SCRIM_Y0, TOP_BAR_H}, Rect};

// ---- the hero LABEL ----------------------------------------------------------------------------
//
// The billboard is a tape label: the scene printed on its left, the amber block with everything
// written about the title on its right. Every rect here is fixed, so an item with a short title
// and one with a long title keep their buttons on the same line and a flip never moves them.

/// Air between the shared bar's foot and the label's top edge.
pub(crate) const CARD_TOP_AIR: f32 = 40.0;
pub(crate) const CARD_H: f32 = 470.0;
/// The label's frame: the page's art margin on both sides.
pub(crate) const CARD: Rect = Rect::new(
    super::consts::MARGIN_ART_X,
    TOP_BAR_H + CARD_TOP_AIR,
    SCR_W - 2.0 * super::consts::MARGIN_ART_X,
    CARD_H,
);
/// How much of the label the scene takes: 16:9 at the label's height, so a backdrop is whole.
pub(crate) const SCENE_W: f32 = 836.0;
/// The scene, on the left.
pub(crate) const SCENE: Rect = Rect::new(CARD.x, CARD.y, SCENE_W, CARD_H);
/// The amber block, on the right.
pub(crate) const BLOCK: Rect = Rect::new(CARD.x + SCENE_W, CARD.y, CARD.w - SCENE_W, CARD_H);
/// The block's own margin.
pub(crate) const BLOCK_PAD: f32 = 48.0;
/// The column every line of the block shares.
pub(crate) const BLOCK_X: f32 = BLOCK.x + BLOCK_PAD;
pub(crate) const BLOCK_W: f32 = BLOCK.w - 2.0 * BLOCK_PAD;
/// The head of the title.
pub(crate) const TEXT_TOP: f32 = CARD.y + 36.0;
/// One line of the title.
pub(crate) const TITLE_LEAD: f32 = 58.0;
/// The action row's control height, and the line it stands on.
pub(crate) const ACTION_H: f32 = 64.0;
pub(crate) const ACTION_Y: f32 = CARD.y + CARD_H - 36.0 - ACTION_H;
/// The ruled fields, above the actions.
pub(crate) const FIELDS: Rect = Rect::new(
    BLOCK_X,
    ACTION_Y - 28.0 - super::label_card::FIELDS_H,
    BLOCK_W,
    super::label_card::FIELDS_H,
);
/// The width a page's narrative column keeps (the route screen's, too).
pub(crate) const COL_W: f32 = 660.0;
pub(crate) const KNEE_Y: f32 = 0.65 * SCR_H;
pub(crate) const MID_WEIGHT: f32 = 0.55;
/// How much a bound preview multiplies the hero scrim curve. The shape stays the wedge, the
/// bottom ramp and the feathered corner. 1.35 is the video-bound row the legibility table grades.
pub(crate) const PREVIEW_FIELD: f32 = 1.35;

pub(crate) fn base_scrim_bottom_a(hero_a: f32) -> f32 { 0.30 + 0.64 * hero_a.clamp(0.0, 1.0) }

pub(crate) fn base_scrim_ramp(hero_a: f32) -> [f32; 4] {
    let foot = base_scrim_bottom_a(hero_a);
    [HERO_BASE_SCRIM_Y0, KNEE_Y, foot * MID_WEIGHT, foot]
}

pub(crate) fn base_scrim_a(y: f32, hero_a: f32) -> f32 {
    let foot = base_scrim_bottom_a(hero_a);
    let mid = foot * MID_WEIGHT;
    if y <= HERO_BASE_SCRIM_Y0 { 0.0 }
    else if y < KNEE_Y { mid * (y - HERO_BASE_SCRIM_Y0) / (KNEE_Y - HERO_BASE_SCRIM_Y0) }
    else { mid + (foot - mid) * ((y - KNEE_Y) / (SCR_H - KNEE_Y)).clamp(0.0, 1.0) }
}

// ---- the "Mis medios" row ---------------------------------------------------------------------
//
// The reference's second block: a 40px heading and a four-column grid of 16:9 library cards, each
// with a centred label and a caption under it, `gap: 56px` from the card above and 28 between the
// heading and its grid. A card is a DESTINATION (a real library), not decoration.

/// Air between the hero card's foot and this block.
pub(crate) const LIBRARIES_TOP_GAP: f32 = 56.0;
/// The reference's four columns.
pub(crate) const LIBRARY_MAX: usize = 4;
/// `gap: 36px` between the columns.
pub(crate) const LIBRARY_GAP: f32 = 36.0;
/// A 40px heading's own band — the rung `theme::size::TITLE` with the ladder's leading.
pub(crate) const LIBRARY_HEADING_BAND: f32 = 58.0;
/// `gap: 28px` between the heading and the cards.
pub(crate) const LIBRARY_HEADING_GAP: f32 = 28.0;
/// `gap: 16px` between a card and its caption.
pub(crate) const LIBRARY_CAPTION_GAP: f32 = 16.0;
/// The caption's band: `theme::size::CAPTION` with the same leading. A band rather than a measured
/// height because the block's foot is what the first shelf's position derives from, and that is a
/// `const`.
pub(crate) const LIBRARY_CAPTION_BAND: f32 = 36.0;
/// One column of the four, with the page's margins and the gaps taken out.
pub(crate) const LIBRARY_W: f32 =
    (SCR_W - 2.0 * super::consts::MARGIN_ART_X - (LIBRARY_MAX - 1) as f32 * LIBRARY_GAP)
        / LIBRARY_MAX as f32;
/// The reference's 16:9 card.
pub(crate) const LIBRARY_H: f32 = LIBRARY_W * 9.0 / 16.0;
/// The row's heading line — the block's own head.
pub(crate) const fn libraries_top() -> f32 {
    CARD.y + CARD_H + LIBRARIES_TOP_GAP
}
pub(crate) const fn libraries_cards_top() -> f32 {
    libraries_top() + LIBRARY_HEADING_BAND + LIBRARY_HEADING_GAP
}
/// The block's foot, which is where the first shelf's heading hangs from.
pub(crate) const fn libraries_bottom() -> f32 {
    libraries_cards_top() + LIBRARY_H + LIBRARY_CAPTION_GAP + LIBRARY_CAPTION_BAND
}
/// Card `i`'s frame. One expression for the draw, the hit map and the focus group.
pub(crate) fn library_card(i: usize) -> Rect {
    Rect::new(
        super::consts::MARGIN_ART_X + i as f32 * (LIBRARY_W + LIBRARY_GAP),
        libraries_cards_top(),
        LIBRARY_W,
        LIBRARY_H,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scene_and_the_block_tile_the_label() {
        assert_eq!(SCENE.x, CARD.x);
        assert_eq!(SCENE.x + SCENE.w, BLOCK.x);
        assert_eq!(BLOCK.x + BLOCK.w, CARD.x + CARD.w);
        assert!((SCENE.w / SCENE.h - 16.0 / 9.0).abs() < 0.01, "a backdrop is not cropped");
        assert!(CARD.y > crate::ui::widgets::TOP_BAR_BOTTOM);
    }

    /// Two lines of title and the line under it end above the ruled fields.
    #[test]
    fn the_tallest_copy_ends_above_the_fields() {
        let copy = TEXT_TOP + 2.0 * TITLE_LEAD + super::super::theme::space::XS + 32.0;
        assert!(copy <= FIELDS.y, "{copy} against {}", FIELDS.y);
        assert!(FIELDS.y + FIELDS.h < ACTION_Y);
        assert!(ACTION_Y + ACTION_H < CARD.y + CARD_H);
    }

    #[test]
    fn base_scrim_preserves_the_legacy_foot_and_clamps_inputs() {
        assert_eq!(base_scrim_a(0.0, 1.0), 0.0);
        assert_eq!(base_scrim_a(SCR_H, 1.0), 0.94);
        assert_eq!(base_scrim_a(SCR_H + 100.0, 2.0), 0.94);
        // a fully faded hero still stands on the page's own ground: the curve's foot is
        // `0.30 + 0.64 * hero_a`, so zero hero is a third of a scrim and never none.
        assert_eq!(base_scrim_a(SCR_H, -1.0), 0.30);
    }
}
