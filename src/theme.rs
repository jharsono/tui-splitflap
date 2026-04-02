//! Color theme for the split-flap board.

use ratatui::style::{Color, Style};

/// Color configuration for the split-flap board.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct FlapTheme {
    pub fg: Color,
    pub bg: Color,
    pub tile_bg: Color,
    pub split_fg: Color,
    pub border_fg: Color,
}

impl FlapTheme {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fg(mut self, color: Color) -> Self {
        self.fg = color;
        self
    }

    pub fn bg(mut self, color: Color) -> Self {
        self.bg = color;
        self
    }

    pub fn tile_bg(mut self, color: Color) -> Self {
        self.tile_bg = color;
        self
    }

    pub fn split_fg(mut self, color: Color) -> Self {
        self.split_fg = color;
        self
    }

    pub fn border_fg(mut self, color: Color) -> Self {
        self.border_fg = color;
        self
    }

    pub(crate) fn char_style(&self) -> Style {
        Style::new().fg(self.fg).bg(self.tile_bg)
    }

    pub(crate) fn tile_style(&self) -> Style {
        Style::new().bg(self.tile_bg)
    }

    pub(crate) fn split_style(&self) -> Style {
        Style::new().fg(self.split_fg).bg(self.tile_bg)
    }

    pub(crate) fn border_style(&self) -> Style {
        Style::new().fg(self.border_fg).bg(self.tile_bg)
    }

    pub(crate) fn board_style(&self) -> Style {
        Style::new().bg(self.bg)
    }
}

impl Default for FlapTheme {
    fn default() -> Self {
        Self {
            fg: Color::White,
            bg: Color::Black,
            tile_bg: Color::DarkGray,
            split_fg: Color::Gray,
            border_fg: Color::Rgb(80, 80, 80),
        }
    }
}
