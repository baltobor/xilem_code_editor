// Copyright 2026 the xilem_code_editor developers
// SPDX-License-Identifier: Apache-2.0

//! The wheel over the pointer-hover popup, driven through the real widget.

use std::thread::sleep;
use std::time::Duration;

use code_editor_core::model::HoverInfo;
use masonry::core::{NewWidget, WidgetMut};
use masonry::kurbo::{Point, Vec2};
use masonry::theme::default_property_set;
use masonry_testing::TestHarness;

use super::CodeEditorWidget;
use crate::properties::EditorTheme;

/// On the word in the first line.
const WORD: Point = Point::new(90.0, 10.0);
/// Beside the popup, which is at most 480 px wide.
const BESIDE: Point = Point::new(780.0, 200.0);

/// An editor that scrolls, with a popup that is longer than the window.
fn editor_with_popup() -> TestHarness<CodeEditorWidget> {
    let code = "configuration\n".repeat(200);
    let mut editor = CodeEditorWidget::new(&code, 14.0);
    // Without a theme the editor paints no text, and so no popup.
    editor.set_theme_direct(EditorTheme::default());
    let mut harness =
        TestHarness::create_with_size(default_property_set(), NewWidget::new(editor), (800, 300));
    harness.redraw();

    harness.mouse_move(WORD);
    let docs: Vec<String> = (1..=60).map(|n| format!("Paragraph {n}")).collect();
    harness.edit_root_widget(|mut editor: WidgetMut<'_, CodeEditorWidget>| {
        let info = HoverInfo {
            line: 1,
            col: 1,
            markdown: Some(docs.join("\n\n")),
        };
        CodeEditorWidget::set_hover(&mut editor, Some(info));
    });
    // The popup's delay runs on the real clock; the first frame sends the request.
    for _ in 0..2 {
        sleep(Duration::from_millis(350));
        harness.animate_ms(16);
    }
    harness.redraw();
    assert!(popup_is_open(&harness), "the popup should have opened");
    harness
}

fn popup_is_open(harness: &TestHarness<CodeEditorWidget>) -> bool {
    harness.root_widget().inner().hover.visible().is_some()
}

fn popup_scroll(harness: &TestHarness<CodeEditorWidget>) -> f64 {
    harness.root_widget().inner().hover.scroll()
}

fn editor_scroll(harness: &TestHarness<CodeEditorWidget>) -> f64 {
    harness.root_widget().inner().scroll.pos().y
}

/// A point inside the popup, below the word.
fn inside(harness: &TestHarness<CodeEditorWidget>) -> Point {
    let point = Point::new(WORD.x + 60.0, 150.0);
    assert!(harness.root_widget().inner().hover.contains(point));
    point
}

#[test]
fn wheel_over_the_popup_scrolls_the_popup() {
    let mut harness = editor_with_popup();
    harness.mouse_move(inside(&harness));
    harness.mouse_wheel(Vec2::new(0.0, -50.0));
    harness.redraw();

    assert!(popup_is_open(&harness));
    assert_eq!(popup_scroll(&harness), 50.0);
    assert_eq!(editor_scroll(&harness), 0.0);
}

#[test]
fn the_end_of_the_popup_does_not_scroll_the_editor() {
    let mut harness = editor_with_popup();
    harness.mouse_move(inside(&harness));
    harness.mouse_wheel(Vec2::new(0.0, -100_000.0));
    let end = popup_scroll(&harness);
    harness.mouse_wheel(Vec2::new(0.0, -50.0));

    assert!(popup_is_open(&harness));
    assert_eq!(popup_scroll(&harness), end);
    assert_eq!(editor_scroll(&harness), 0.0);
}

#[test]
fn wheel_beside_the_popup_closes_it_and_scrolls_the_editor() {
    let mut harness = editor_with_popup();
    harness.mouse_move(BESIDE);
    harness.mouse_wheel(Vec2::new(0.0, -50.0));

    assert!(!popup_is_open(&harness));
    assert_eq!(editor_scroll(&harness), 50.0);
}
