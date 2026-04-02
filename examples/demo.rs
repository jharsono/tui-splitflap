use std::io;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{ExecutableCommand, execute};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Paragraph};
use tui_splitflap::{FlapBoard, FlapBoardState, FlapMessage, FlapTheme, FlipStyle};

const MESSAGES: &[&str] = &[
    "HELLO WORLD",
    "SPLIT FLAP",
    "DEPARTING 10:45",
    "GATE 7B",
    "NOW BOARDING",
    "ALL ABOARD!",
];

const TICK_MS: u64 = 16;

struct SpeedPreset {
    name: &'static str,
    flip_speed_ms: u64,
    stagger_ms: u64,
}

const SPEEDS: &[SpeedPreset] = &[
    SpeedPreset {
        name: "Fast",
        flip_speed_ms: 25,
        stagger_ms: 8,
    },
    SpeedPreset {
        name: "Normal",
        flip_speed_ms: 40,
        stagger_ms: 12,
    },
    SpeedPreset {
        name: "Slow",
        flip_speed_ms: 65,
        stagger_ms: 18,
    },
    SpeedPreset {
        name: "Cinematic",
        flip_speed_ms: 90,
        stagger_ms: 25,
    },
];

struct ModePreset {
    name: &'static str,
    desc: &'static str,
    style: FlipStyle,
}

const MODES: &[ModePreset] = &[
    ModePreset {
        name: "Sequential",
        desc: "Rolls through every character — duration scales with distance",
        style: FlipStyle::Sequential,
    },
    ModePreset {
        name: "Combined",
        desc: "Mechanical split-block then sequential roll to landing",
        style: FlipStyle::Combined { frames: 3 },
    },
    ModePreset {
        name: "Combined (Heavy)",
        desc: "More mechanical frames for a weightier thunk before the roll",
        style: FlipStyle::Combined { frames: 5 },
    },
    ModePreset {
        name: "Mechanical",
        desc: "Pure split-block — constant time regardless of distance",
        style: FlipStyle::Mechanical { frames: 4 },
    },
];

struct ThemePreset {
    name: &'static str,
    theme: FlapTheme,
}

fn theme_presets() -> Vec<ThemePreset> {
    vec![
        ThemePreset {
            name: "Default",
            theme: FlapTheme::default(),
        },
        ThemePreset {
            name: "Amber",
            theme: FlapTheme::new()
                .fg(Color::Rgb(255, 176, 0))
                .bg(Color::Black)
                .tile_bg(Color::Rgb(30, 20, 0))
                .split_fg(Color::Rgb(128, 88, 0))
                .border_fg(Color::Rgb(60, 40, 0)),
        },
        ThemePreset {
            name: "Green CRT",
            theme: FlapTheme::new()
                .fg(Color::Rgb(0, 230, 64))
                .bg(Color::Black)
                .tile_bg(Color::Rgb(0, 20, 5))
                .split_fg(Color::Rgb(0, 100, 30))
                .border_fg(Color::Rgb(0, 50, 15)),
        },
        ThemePreset {
            name: "Blue Steel",
            theme: FlapTheme::new()
                .fg(Color::Rgb(200, 220, 255))
                .bg(Color::Rgb(10, 15, 30))
                .tile_bg(Color::Rgb(25, 35, 60))
                .split_fg(Color::Rgb(80, 100, 140))
                .border_fg(Color::Rgb(40, 55, 80)),
        },
    ]
}

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;

    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let result = run(&mut terminal);

    terminal::disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;

    result
}

fn rebuild_state(mode: &ModePreset, speed: &SpeedPreset) -> FlapBoardState {
    FlapBoardState::new(1, 20)
        .with_flip_style(mode.style)
        .with_flip_speed_ms(speed.flip_speed_ms)
        .with_stagger_ms(speed.stagger_ms)
}

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    let themes = theme_presets();

    let mut speed_idx = 1;
    let mut mode_idx = 1;
    let mut theme_idx = 0;
    let mut msg_idx = 0;

    let mut state = rebuild_state(&MODES[mode_idx], &SPEEDS[speed_idx]);
    state.set_message(&FlapMessage::single(MESSAGES[msg_idx]));

    let mut last_tick = Instant::now();

    loop {
        let mode = &MODES[mode_idx];
        let speed = &SPEEDS[speed_idx];
        let theme = &themes[theme_idx];

        terminal.draw(|frame| {
            let [bar_area, board_area, desc_area] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Min(3),
                Constraint::Length(3),
            ])
            .areas(frame.area());

            render_hint_bar(frame, bar_area, mode.name, speed.name, theme.name);

            frame.render_stateful_widget(
                FlapBoard::new().theme(theme.theme.clone()),
                board_area,
                &mut state,
            );

            render_description(frame, desc_area, mode);
        })?;

        let timeout = Duration::from_millis(TICK_MS);

        let mut needs_rebuild = false;

        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),

                KeyCode::Char(' ') | KeyCode::Enter => {
                    msg_idx = (msg_idx + 1) % MESSAGES.len();
                    state.set_message(&FlapMessage::single(MESSAGES[msg_idx]));
                }

                KeyCode::Char('r') => state.reset(),

                KeyCode::Char('s') => {
                    speed_idx = (speed_idx + 1) % SPEEDS.len();
                    needs_rebuild = true;
                }

                KeyCode::Char('m') => {
                    mode_idx = (mode_idx + 1) % MODES.len();
                    needs_rebuild = true;
                }

                KeyCode::Char('t') => theme_idx = (theme_idx + 1) % themes.len(),

                _ => {}
            }

            if needs_rebuild {
                state = rebuild_state(&MODES[mode_idx], &SPEEDS[speed_idx]);
                state.set_message(&FlapMessage::single(MESSAGES[msg_idx]));
            }
        }

        let now = Instant::now();
        let delta = now.duration_since(last_tick).as_millis() as u64;
        last_tick = now;

        let _ = state.tick(delta);
    }
}

fn render_hint_bar(frame: &mut ratatui::Frame, area: Rect, mode: &str, speed: &str, theme: &str) {
    let key = Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD);
    let dim = Style::new().fg(Color::DarkGray);
    let val = Style::new().fg(Color::White);
    let sep = Style::new().fg(Color::Rgb(60, 60, 60));

    let mut spans = vec![Span::raw(" ")];

    let hints: &[(&str, &str, Option<&str>)] = &[
        ("space", "message", None),
        ("m", "mode", Some(mode)),
        ("s", "speed", Some(speed)),
        ("t", "theme", Some(theme)),
        ("r", "reset", None),
        ("q", "quit", None),
    ];

    for (i, &(k, label, value)) in hints.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled("  ", sep));
        }

        spans.push(Span::styled("[", sep));
        spans.push(Span::styled(k, key));
        spans.push(Span::styled("] ", sep));

        match value {
            Some(v) => {
                spans.push(Span::styled(format!("{label}: "), dim));
                spans.push(Span::styled(v.to_string(), val));
            }
            None => spans.push(Span::styled(label, dim)),
        }
    }

    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn render_description(frame: &mut ratatui::Frame, area: Rect, mode: &ModePreset) {
    let desc = Line::from(vec![
        Span::styled(
            mode.name,
            Style::new().fg(Color::White).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" — ", Style::new().fg(Color::DarkGray)),
        Span::styled(mode.desc, Style::new().fg(Color::Gray)),
    ]);

    let block = Block::new().padding(ratatui::widgets::Padding::horizontal(1));
    frame.render_widget(Paragraph::new(desc).block(block), area);
}
