use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::StatefulWidget;
use tui_splitflap::{
    CellWidth, CharSet, FlapBoard, FlapBoardState, FlapMessage, FlapTheme, FlipPhase, FlipStyle,
};

fn settle(state: &mut FlapBoardState) {
    let _ = state.tick(10_000);
}

#[test]
fn board_settles_to_message() {
    let mut state = FlapBoardState::new(1, 5);
    state.set_message(&FlapMessage::single("HELLO"));
    settle(&mut state);

    assert_eq!(state.cell(0, 0).expect("col 0 should exist").display(), 'H');
    assert_eq!(state.cell(0, 4).expect("col 4 should exist").display(), 'O');
}

#[test]
fn multi_row_message() {
    let mut state = FlapBoardState::new(2, 5);
    state.set_message(&FlapMessage::multi(["HELLO", "WORLD"]));
    settle(&mut state);

    for (row, text) in ["HELLO", "WORLD"].iter().enumerate() {
        for (col, ch) in text.chars().enumerate() {
            assert_eq!(
                state.cell(row, col).expect("cell should exist").display(),
                ch,
                "row {row} col {col}"
            );
        }
    }
}

#[test]
fn animation_in_progress() {
    let mut state = FlapBoardState::new(1, 1);
    state.set_message(&FlapMessage::single("Z")); // space → Z, distance > 1

    assert!(state.tick(40));
}

#[test]
fn flip_styles_all_settle() {
    for style in [
        FlipStyle::Sequential,
        FlipStyle::Mechanical { frames: 3 },
        FlipStyle::Combined { frames: 3 },
    ] {
        let mut state = FlapBoardState::new(1, 3)
            .with_flip_style(style)
            .with_flip_speed_ms(80);
        state.set_message(&FlapMessage::single("ABC"));
        settle(&mut state);

        assert_eq!(
            state.cell(0, 0).expect("col 0 should exist").display(),
            'A',
            "style {style:?}"
        );
    }
}

#[test]
fn render_to_buffer() {
    let mut state = FlapBoardState::new(1, 3);
    state.set_message(&FlapMessage::single("ABC"));
    settle(&mut state);

    let area = Rect::new(0, 0, 20, 5);
    let mut buf = Buffer::empty(area);
    FlapBoard::new().render(area, &mut buf, &mut state);

    assert_eq!(*buf.area(), area);
}

#[test]
fn custom_charset() {
    static CHARS: &[char] = &[' ', 'A', 'B', 'C'];
    let charset = CharSet::new(CHARS).expect("CHARS should be a valid charset");

    let mut state = FlapBoardState::new(1, 1).with_charset(charset);
    state.set_message(&FlapMessage::single("C"));
    settle(&mut state);

    assert_eq!(state.cell(0, 0).expect("col 0 should exist").display(), 'C');
}

#[test]
fn cell_phase_and_reset() {
    let mut state = FlapBoardState::new(1, 1);
    state.set_message(&FlapMessage::single("Z")); // space → Z

    assert_ne!(
        state.cell(0, 0).expect("cell should exist").phase(),
        FlipPhase::Settled
    );

    state.reset();

    let cell = state.cell(0, 0).expect("cell should exist");
    assert_eq!(cell.display(), ' ');
    assert!(!cell.is_animating());
}

#[test]
fn theme_and_cell_width_builder() {
    let theme = FlapTheme::new()
        .fg(Color::White)
        .bg(Color::Black)
        .tile_bg(Color::Rgb(20, 20, 20));

    let mut state = FlapBoardState::new(1, 5);
    let area = Rect::new(0, 0, 20, 5);
    let mut buf = Buffer::empty(area);

    FlapBoard::new()
        .theme(theme)
        .cell_width(CellWidth::Compact)
        .render(area, &mut buf, &mut state);

    assert_eq!(*buf.area(), area);
}

#[test]
fn stagger_delays_columns() {
    let mut state = FlapBoardState::new(1, 3)
        .with_flip_speed_ms(80)
        .with_stagger_ms(50);
    state.set_message(&FlapMessage::single("AAA"));

    // Col 0: no delay. Col 1: 50ms delay. Col 2: 100ms delay.
    // After 80ms: col 0 done, col 1 still pending, col 2 still pending.
    let _ = state.tick(80);

    assert!(
        !state.cell(0, 0).expect("col 0 should exist").is_animating(),
        "col 0 should be settled"
    );
    assert!(
        state.cell(0, 1).expect("col 1 should exist").is_animating(),
        "col 1 should still be pending"
    );
}
