use std::sync::Mutex;
use std::time::Instant;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, StatefulWidget, Widget};
use tui_pantry::{Ingredient, PropInfo};

use crate::{FlapBoard, FlapBoardState, FlapMessage, FlapTheme, FlipStyle};

const HOLD_MS: u64 = 5_000;

/// Persistent animation state shared across render calls via `Mutex`.
struct CyclingBoard {
    state: FlapBoardState,
    messages: Vec<FlapMessage>,
    msg_idx: usize,
    last_render: Instant,
    last_change: Instant,
}

impl CyclingBoard {
    fn new(state: FlapBoardState, messages: Vec<FlapMessage>) -> Self {
        let now = Instant::now();
        let mut board = Self {
            state,
            messages,
            msg_idx: 0,
            last_render: now,
            last_change: now,
        };

        board.set_current_message();
        board
    }

    fn tick_and_maybe_cycle(&mut self) {
        let now = Instant::now();
        let delta = now.duration_since(self.last_render).as_millis() as u64;
        self.last_render = now;

        let _ = self.state.tick(delta);

        let since_change = now.duration_since(self.last_change).as_millis() as u64;

        if since_change >= HOLD_MS {
            self.msg_idx = (self.msg_idx + 1) % self.messages.len();
            self.set_current_message();
            self.last_change = now;
        }
    }

    fn set_current_message(&mut self) {
        self.state.set_message(&self.messages[self.msg_idx]);
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer, widget: FlapBoard) {
        self.tick_and_maybe_cycle();
        widget.render(area, buf, &mut self.state);
    }
}

// --- Ingredients ---

const BOARD_PROPS: &[PropInfo] = &[
    PropInfo {
        name: "flip_style",
        ty: "FlipStyle",
        description: "Sequential, Mechanical{frames}, or Combined{frames}",
    },
    PropInfo {
        name: "flip_speed_ms",
        ty: "u64",
        description: "Duration of one character step (or full mechanical flip)",
    },
    PropInfo {
        name: "stagger_ms",
        ty: "u64",
        description: "Delay between adjacent cells starting their flip",
    },
    PropInfo {
        name: "cell_width",
        ty: "CellWidth",
        description: "Normal (3 terminal cols) or Compact (1 col)",
    },
    PropInfo {
        name: "theme",
        ty: "FlapTheme",
        description: "Colors for text, tile background, borders, and split animation",
    },
    PropInfo {
        name: "block",
        ty: "Option<Block>",
        description: "Optional ratatui Block for outer container with title/borders",
    },
];

/// Reduces boilerplate for simple cycling-board ingredients.
macro_rules! cycling_ingredient {
    (
        $name:ident,
        display: $display:expr,
        source: $source:expr,
        desc: $desc:expr,
        state: $state:expr,
        messages: $messages:expr
        $(, widget: $widget:expr)?
    ) => {
        struct $name { board: Mutex<CyclingBoard> }

        impl $name {
            fn new() -> Self {
                Self { board: Mutex::new(CyclingBoard::new($state, $messages)) }
            }
        }

        impl Ingredient for $name {
            fn group(&self) -> &str { "Split Flap" }
            fn name(&self) -> &str { $display }
            fn source(&self) -> &str { $source }
            fn description(&self) -> &str { $desc }
            fn animated(&self) -> bool { true }
            fn props(&self) -> &[PropInfo] { BOARD_PROPS }

            fn render(&self, area: Rect, buf: &mut Buffer) {
                let widget = cycling_ingredient!(@widget $($widget)?);
                self.board
                    .lock()
                    .expect("board lock should not be poisoned")
                    .render(area, buf, widget);
            }
        }
    };

    (@widget) => { FlapBoard::new() };
    (@widget $widget:expr) => { $widget };
}

cycling_ingredient! {
    SequentialFast,
    display: "Sequential (Fast)",
    source: "tui_splitflap::FlapBoard",
    desc: "Rapid character roll at 25ms per step — each cell cycles through every intermediate character, variant glyphs flash mid-transition",
    state: FlapBoardState::new(1, 20)
        .with_flip_style(FlipStyle::Sequential)
        .with_flip_speed_ms(25)
        .with_stagger_ms(8),
    messages: vec![
        FlapMessage::single("HELLO WORLD"),
        FlapMessage::single("SPLIT FLAP"),
        FlapMessage::single("DEPARTING 10:45"),
        FlapMessage::single("ALL ABOARD!"),
    ]
}

cycling_ingredient! {
    Sequential,
    display: "Sequential",
    source: "tui_splitflap::FlapBoard",
    desc: "Each cell rolls through the charset in order at 40ms per step — distant characters take longer, nearby characters resolve quickly",
    state: FlapBoardState::new(1, 20)
        .with_flip_style(FlipStyle::Sequential)
        .with_flip_speed_ms(40)
        .with_stagger_ms(12),
    messages: vec![
        FlapMessage::single("HELLO WORLD"),
        FlapMessage::single("SPLIT FLAP"),
        FlapMessage::single("DEPARTING 10:45"),
        FlapMessage::single("ALL ABOARD!"),
    ]
}

cycling_ingredient! {
    CombinedFlip,
    display: "Combined",
    source: "tui_splitflap::FlapBoard",
    desc: "Split-block occlusion phase then character roll to landing — the mechanical phase gives weight, the roll gives distance-dependent timing",
    state: FlapBoardState::new(1, 15)
        .with_flip_style(FlipStyle::Combined { frames: 3 })
        .with_flip_speed_ms(40)
        .with_stagger_ms(12),
    messages: vec![
        FlapMessage::single("DEPARTING 10:45"),
        FlapMessage::single("GATE 7B"),
        FlapMessage::single("NOW BOARDING"),
        FlapMessage::single("ON TIME"),
    ]
}

cycling_ingredient! {
    CombinedSlow,
    display: "Combined (Slow)",
    source: "tui_splitflap::FlapBoard",
    desc: "Slow combined flip at 70ms — heavier mechanical thunk followed by a leisurely roll through intermediate characters",
    state: FlapBoardState::new(1, 15)
        .with_flip_style(FlipStyle::Combined { frames: 4 })
        .with_flip_speed_ms(70)
        .with_stagger_ms(20),
    messages: vec![
        FlapMessage::single("DEPARTING 10:45"),
        FlapMessage::single("GATE 7B"),
        FlapMessage::single("NOW BOARDING"),
        FlapMessage::single("ON TIME"),
    ]
}

cycling_ingredient! {
    MechanicalFlip,
    display: "Mechanical",
    source: "tui_splitflap::FlapBoard",
    desc: "Pure split-block animation — every cell takes exactly the same time regardless of distance, like a physical flap snapping into place",
    state: FlapBoardState::new(1, 15)
        .with_flip_style(FlipStyle::Mechanical { frames: 4 })
        .with_flip_speed_ms(60)
        .with_stagger_ms(8),
    messages: vec![
        FlapMessage::single("GATE 7B"),
        FlapMessage::single("PLATFORM 3"),
        FlapMessage::single("TRACK 12"),
    ]
}

cycling_ingredient! {
    MultiRow,
    display: "Multi-Row",
    source: "tui_splitflap::FlapBoard",
    desc: "Two independent rows animating at their own pace — rows settle independently when their characters land",
    state: FlapBoardState::new(2, 15)
        .with_flip_style(FlipStyle::Combined { frames: 3 })
        .with_flip_speed_ms(40)
        .with_stagger_ms(12),
    messages: vec![
        FlapMessage::multi(["DEPARTING", "GATE 7B"]),
        FlapMessage::multi(["ARRIVING", "PLATFORM 3"]),
        FlapMessage::multi(["DELAYED", "SEE AGENT"]),
    ]
}

cycling_ingredient! {
    AmberTheme,
    display: "Amber Theme",
    source: "tui_splitflap::FlapTheme",
    desc: "Warm amber phosphor palette on black — custom FlapTheme overriding fg, bg, tile, split, and border colors",
    state: FlapBoardState::new(1, 15)
        .with_flip_style(FlipStyle::Combined { frames: 3 })
        .with_flip_speed_ms(45)
        .with_stagger_ms(12),
    messages: vec![
        FlapMessage::single("NOW BOARDING"),
        FlapMessage::single("FINAL CALL"),
        FlapMessage::single("GATE CLOSED"),
    ],
    widget: FlapBoard::new().theme(
        FlapTheme::new()
            .fg(Color::Rgb(255, 176, 0))
            .bg(Color::Black)
            .tile_bg(Color::Rgb(30, 20, 0))
            .split_fg(Color::Rgb(128, 88, 0))
            .border_fg(Color::Rgb(60, 40, 0))
    )
}

// --- Departures Pane ---

const CELL_W: u16 = 3;
const CELL_H: u16 = super::CELL_HEIGHT;
const SECTION_GAP: u16 = 1;
const HEADER_HEIGHT: u16 = 1;
const HEADER_FG: Color = Color::Rgb(180, 180, 180);

const SECTION_HEADERS: &[&str] = &["TIME", "DESTINATION", "FLIGHT", "GATE", "REMARKS"];

const TIME_COLS: usize = 5;
const DEST_COLS: usize = 16;
const FLIGHT_COLS: usize = 6;
const GATE_COLS: usize = 4;
const STATUS_COLS: usize = 12;
const FLIGHT_ROWS: usize = 4;

struct Schedule {
    time: Vec<&'static str>,
    dest: Vec<&'static str>,
    flight: Vec<&'static str>,
    gate: Vec<&'static str>,
    status: Vec<&'static str>,
}

impl Schedule {
    fn message_for(&self, section: usize) -> FlapMessage {
        let rows = match section {
            0 => &self.time,
            1 => &self.dest,
            2 => &self.flight,
            3 => &self.gate,
            _ => &self.time,
        };
        FlapMessage::multi(rows.iter().copied())
    }
}

const SCHEDULES: &[&[(&str, &str, &str, &str, &str)]] = &[
    &[
        ("10:45", "LONDON HEATHROW", "BA 215", "7B", "NOW BOARDING"),
        ("11:20", "PARIS CDG", "AF 442", "12A", "ON TIME"),
        ("12:05", "NEW YORK JFK", "UA 789", "3C", "DELAYED"),
        ("14:30", "TOKYO NARITA", "JL 001", "9", "FINAL CALL"),
    ],
    &[
        ("10:45", "LONDON HEATHROW", "BA 215", "7B", "DEPARTED"),
        ("11:20", "PARIS CDG", "AF 442", "12A", "NOW BOARDING"),
        ("12:05", "NEW YORK JFK", "UA 789", "3C", "DELAYED"),
        ("14:30", "TOKYO NARITA", "JL 001", "9", "ON TIME"),
    ],
    &[
        ("11:20", "PARIS CDG", "AF 442", "12A", "DEPARTED"),
        ("12:05", "NEW YORK JFK", "UA 789", "3C", "NOW BOARDING"),
        ("14:30", "TOKYO NARITA", "JL 001", "9", "ON TIME"),
        ("15:55", "SAN FRANCISCO", "LH 308", "5A", "CHECK IN"),
    ],
];

fn parse_schedules() -> Vec<Schedule> {
    SCHEDULES
        .iter()
        .map(|flights| {
            let mut time = Vec::new();
            let mut dest = Vec::new();
            let mut flight = Vec::new();
            let mut gate = Vec::new();
            let mut status = Vec::new();

            for &(t, d, f, g, s) in *flights {
                time.push(t);
                dest.push(d);
                flight.push(f);
                gate.push(g);
                status.push(s);
            }

            Schedule {
                time,
                dest,
                flight,
                gate,
                status,
            }
        })
        .collect()
}

fn status_theme(status: &str) -> FlapTheme {
    let fg = match status {
        "NOW BOARDING" | "CHECK IN" => Color::Rgb(80, 220, 80),
        "DELAYED" => Color::Rgb(220, 180, 40),
        "CANCELLED" => Color::Rgb(220, 60, 60),
        "FINAL CALL" => Color::Rgb(220, 130, 40),
        _ => Color::White,
    };

    FlapTheme::new().fg(fg)
}

struct DeparturesBoard {
    sections: [FlapBoardState; 4],
    remarks: Vec<FlapBoardState>,
    schedules: Vec<Schedule>,
    schedule_idx: usize,
    last_render: Instant,
    last_change: Instant,
}

impl DeparturesBoard {
    fn new(style: FlipStyle, speed: u64, stagger: u64) -> Self {
        let make = |rows, cols| {
            FlapBoardState::new(rows, cols)
                .with_flip_style(style)
                .with_flip_speed_ms(speed)
                .with_stagger_ms(stagger)
        };

        let sections = [
            make(FLIGHT_ROWS, TIME_COLS),
            make(FLIGHT_ROWS, DEST_COLS),
            make(FLIGHT_ROWS, FLIGHT_COLS),
            make(FLIGHT_ROWS, GATE_COLS),
        ];

        let remarks: Vec<_> = (0..FLIGHT_ROWS).map(|_| make(1, STATUS_COLS)).collect();

        let schedules = parse_schedules();
        let now = Instant::now();

        let mut board = Self {
            sections,
            remarks,
            schedules,
            schedule_idx: 0,
            last_render: now,
            last_change: now,
        };

        board.apply_schedule();
        board
    }

    fn apply_schedule(&mut self) {
        let schedule = &self.schedules[self.schedule_idx];

        for (i, section) in self.sections.iter_mut().enumerate() {
            section.set_message(&schedule.message_for(i));
        }

        for (row, remark) in self.remarks.iter_mut().enumerate() {
            remark.set_message(&FlapMessage::single(schedule.status[row]));
        }
    }

    fn tick_and_maybe_cycle(&mut self) {
        let now = Instant::now();
        let delta = now.duration_since(self.last_render).as_millis() as u64;
        self.last_render = now;

        for section in &mut self.sections {
            let _ = section.tick(delta);
        }

        for remark in &mut self.remarks {
            let _ = remark.tick(delta);
        }

        if now.duration_since(self.last_change).as_millis() as u64 >= HOLD_MS {
            self.schedule_idx = (self.schedule_idx + 1) % self.schedules.len();
            self.apply_schedule();
            self.last_change = now;
        }
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer) {
        self.tick_and_maybe_cycle();

        let area = area.intersection(*buf.area());

        let min_w = (TIME_COLS + DEST_COLS + FLIGHT_COLS + GATE_COLS + STATUS_COLS) as u16 * CELL_W
            + 4 * SECTION_GAP;

        if area.width < min_w {
            return;
        }

        let (x_start, y_start) = board_origin(area);
        let header_style = Style::new().fg(HEADER_FG).add_modifier(Modifier::BOLD);
        let remarks_x = self.render_sections(buf, x_start, y_start, header_style);

        self.render_remarks(buf, remarks_x, y_start, header_style);
    }

    fn render_sections(
        &mut self,
        buf: &mut Buffer,
        x_start: u16,
        y_start: u16,
        header_style: Style,
    ) -> u16 {
        let section_widths = [TIME_COLS, DEST_COLS, FLIGHT_COLS, GATE_COLS];
        let board_height = FLIGHT_ROWS as u16 * CELL_H;
        let mut x = x_start;

        for (i, section) in self.sections.iter_mut().enumerate() {
            let w = section_widths[i] as u16 * CELL_W;
            Paragraph::new(Line::styled(SECTION_HEADERS[i], header_style))
                .render(Rect::new(x, y_start, w, HEADER_HEIGHT), buf);
            FlapBoard::new().render(
                Rect::new(x, y_start + HEADER_HEIGHT, w, board_height),
                buf,
                section,
            );
            x += w + SECTION_GAP;
        }

        x
    }

    fn render_remarks(&mut self, buf: &mut Buffer, x: u16, y_start: u16, header_style: Style) {
        let w = STATUS_COLS as u16 * CELL_W;
        let schedule = &self.schedules[self.schedule_idx];

        Paragraph::new(Line::styled(SECTION_HEADERS[4], header_style))
            .render(Rect::new(x, y_start, w, HEADER_HEIGHT), buf);

        for (row, remark) in self.remarks.iter_mut().enumerate() {
            let rect = Rect::new(x, y_start + HEADER_HEIGHT + row as u16 * CELL_H, w, CELL_H);
            FlapBoard::new()
                .theme(status_theme(schedule.status[row]))
                .render(rect, buf, remark);
        }
    }
}

fn board_origin(area: Rect) -> (u16, u16) {
    let total_cols = TIME_COLS + DEST_COLS + FLIGHT_COLS + GATE_COLS + STATUS_COLS;
    let total_w = total_cols as u16 * CELL_W + 4 * SECTION_GAP;
    let total_h = HEADER_HEIGHT + FLIGHT_ROWS as u16 * CELL_H;

    (
        area.x + area.width.saturating_sub(total_w) / 2,
        area.y + area.height.saturating_sub(total_h) / 2,
    )
}

/// Departures pane ingredient parameterized by name, description, and flip config.
macro_rules! departures_ingredient {
    ($name:ident, display: $display:expr, desc: $desc:expr, style: $style:expr, speed: $speed:expr, stagger: $stagger:expr) => {
        struct $name {
            board: Mutex<DeparturesBoard>,
        }

        impl $name {
            fn new() -> Self {
                Self {
                    board: Mutex::new(DeparturesBoard::new($style, $speed, $stagger)),
                }
            }
        }

        impl Ingredient for $name {
            fn tab(&self) -> &str {
                "Panes"
            }
            fn group(&self) -> &str {
                "Split Flap"
            }
            fn name(&self) -> &str {
                $display
            }
            fn source(&self) -> &str {
                "tui_splitflap::FlapBoard"
            }
            fn description(&self) -> &str {
                $desc
            }
            fn animated(&self) -> bool {
                true
            }

            fn render(&self, area: Rect, buf: &mut Buffer) {
                self.board
                    .lock()
                    .expect("board lock should not be poisoned")
                    .render(area, buf);
            }
        }
    };
}

departures_ingredient! {
    DeparturesSequential,
    display: "Departures (Sequential)",
    desc: "Each cell rolls through every intermediate character in order — duration scales with distance between source and target",
    style: FlipStyle::Sequential,
    speed: 35,
    stagger: 10
}

departures_ingredient! {
    DeparturesCombined,
    display: "Departures (Combined)",
    desc: "Split-block mechanical phase then sequential character roll to landing — distant characters take longer as the roll phase scales with distance",
    style: FlipStyle::Combined { frames: 4 },
    speed: 65,
    stagger: 18
}

departures_ingredient! {
    DeparturesMechanical,
    display: "Departures (Mechanical)",
    desc: "Fixed-frame split-block animation — every cell takes the same time regardless of character distance, like a physical flap snapping into place",
    style: FlipStyle::Mechanical { frames: 5 },
    speed: 80,
    stagger: 20
}

pub fn ingredients() -> Vec<Box<dyn Ingredient>> {
    vec![
        Box::new(SequentialFast::new()),
        Box::new(Sequential::new()),
        Box::new(CombinedFlip::new()),
        Box::new(CombinedSlow::new()),
        Box::new(MechanicalFlip::new()),
        Box::new(MultiRow::new()),
        Box::new(AmberTheme::new()),
        Box::new(DeparturesSequential::new()),
        Box::new(DeparturesCombined::new()),
        Box::new(DeparturesMechanical::new()),
    ]
}
