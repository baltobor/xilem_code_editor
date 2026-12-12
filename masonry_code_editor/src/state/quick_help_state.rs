//! State for the Quick Help balloon — the context-menu hover
//! documentation popup shown by `CodeEditorWidget`.
//!
//! Extracted from four loose fields on `CodeEditorWidget`
//! (`quick_help_text`/`quick_help_scroll`/`quick_help_rect`/
//! `quick_help_content_height`) as part of the SOLID rework: the
//! widget owned this state, but never needed to reason about it as
//! anything other than "the Quick Help balloon's state" — grouping it
//! here gives that concept a name and a narrow API instead of four
//! fields callers had to keep in sync by hand.

use masonry::kurbo::{Point, Rect};

use super::BalloonScroll;

#[derive(Debug, Clone, Default)]
pub struct QuickHelpState {
    /// Markdown text from the LSP hover response. `None` when the
    /// balloon is hidden.
    text: Option<String>,
    /// Painted geometry and scroll offset.
    balloon: BalloonScroll,
}

impl QuickHelpState {
    pub fn is_visible(&self) -> bool {
        self.text.is_some()
    }

    pub fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    pub fn scroll(&self) -> f64 {
        self.balloon.offset()
    }

    pub fn rect(&self) -> Rect {
        self.balloon.rect()
    }

    pub fn content_height(&self) -> f64 {
        self.balloon.content_height()
    }

    pub fn contains(&self, pos: Point) -> bool {
        self.balloon.contains(pos)
    }

    /// Push new balloon state (text + scroll) from the View layer's
    /// `WidgetMut::set_quick_help`.
    pub fn set(&mut self, text: Option<String>, scroll: f64) {
        self.text = text;
        self.balloon.set_offset(scroll);
    }

    /// Record the balloon's painted geometry. Called at the end of
    /// each paint pass once the balloon layout is known.
    pub fn set_painted_geometry(&mut self, rect: Rect, content_height: f64) {
        self.balloon.set_painted_geometry(rect, content_height);
    }

    /// Scroll by `delta_y`; see [`BalloonScroll::scroll_by`]. The caller reports a new offset
    /// with `QuickHelpScroll`.
    pub fn scroll_by(&mut self, delta_y: f64) -> Option<f64> {
        self.balloon.scroll_by(delta_y)
    }
}
