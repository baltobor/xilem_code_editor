// Copyright 2026 the xilem_code_editor developers
// SPDX-License-Identifier: Apache-2.0

use masonry::kurbo::{Point, Rect};

use crate::popup::quick_help_balloon::PAD;

/// Where a Markdown balloon was painted and how far its content is scrolled.
#[derive(Debug, Clone, Default)]
pub struct BalloonScroll {
    /// Vertical scroll offset into the content, in logical pixels.
    offset: f64,
    /// The last painted balloon, for hit-testing; `Rect::ZERO` when not shown.
    rect: Rect,
    /// Full height of the last painted content.
    content_height: f64,
}

impl BalloonScroll {
    pub fn offset(&self) -> f64 {
        self.offset
    }

    pub fn set_offset(&mut self, offset: f64) {
        self.offset = offset;
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    pub fn content_height(&self) -> f64 {
        self.content_height
    }

    pub fn contains(&self, pos: Point) -> bool {
        self.rect.contains(pos)
    }

    /// Record the painted geometry, once the balloon layout is known.
    pub fn set_painted_geometry(&mut self, rect: Rect, content_height: f64) {
        self.rect = rect;
        self.content_height = content_height;
    }

    /// Scroll by `delta_y` (positive: towards the end) within the content.
    /// Returns the new offset, or `None` when it changed by no more than
    /// half a pixel, which is not worth a repaint.
    pub fn scroll_by(&mut self, delta_y: f64) -> Option<f64> {
        let max_offset = (self.content_height + 2.0 * PAD - self.rect.height()).max(0.0);
        let offset = (self.offset + delta_y).clamp(0.0, max_offset);
        if (offset - self.offset).abs() <= 0.5 {
            return None;
        }
        self.offset = offset;
        Some(offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolls_only_within_the_content() {
        let mut scroll = BalloonScroll::default();
        scroll.set_painted_geometry(Rect::new(0.0, 0.0, 200.0, 100.0), 180.0);
        assert_eq!(scroll.scroll_by(-30.0), None, "already at the top");
        assert_eq!(scroll.scroll_by(60.0), Some(60.0));
        assert_eq!(scroll.scroll_by(500.0), Some(100.0), "stops at the end");
        assert_eq!(scroll.scroll_by(10.0), None);
    }

    #[test]
    fn content_that_fits_does_not_scroll() {
        let mut scroll = BalloonScroll::default();
        scroll.set_painted_geometry(Rect::new(0.0, 0.0, 200.0, 100.0), 80.0);
        assert_eq!(scroll.scroll_by(40.0), None);
    }
}
