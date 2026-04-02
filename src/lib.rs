//! A [Ratatui] widget for retro split-flap display boards.
//!
//! Animated character tiles flip through an ordered character set,
//! recreating the mechanical departure boards found at airports and train stations.
//!
//! # Quick start
//!
//! ```rust
//! use tui_splitflap::{FlapBoardState, FlapMessage};
//!
//! let mut state = FlapBoardState::new(1, 20);
//! state.set_message(&FlapMessage::single("HELLO WORLD"));
//!
//! // Advance by elapsed milliseconds each frame; returns true while animating.
//! let still_animating = state.tick(16);
//! ```
//!
//! Render by passing [`FlapBoard`] (a [`ratatui::widgets::StatefulWidget`]) and `&mut state`
//! to `frame.render_stateful_widget` in your draw callback.
//!
//! # Animation styles
//!
//! Configured via [`FlapBoardState::with_flip_style`]:
//!
//! | Style | Description |
//! |-------|-------------|
//! | [`FlipStyle::Sequential`] | Cycles every intermediate character; duration scales with distance |
//! | [`FlipStyle::Mechanical`] | Split-block animation; constant duration regardless of distance |
//! | [`FlipStyle::Combined`] | Mechanical phase, then sequential roll to the target character |
//!
//! [Ratatui]: https://ratatui.rs

mod cell;
mod char_set;
mod state;
mod theme;

// `pantry_ingredients!` macro expands to `tui_splitflap::widget::ingredient::ingredients()`,
// requiring the module to be public when the feature is active.
#[cfg(feature = "pantry")]
pub mod widget;
#[cfg(not(feature = "pantry"))]
mod widget;

pub use cell::{FlapCell, FlipPhase, FlipStyle};
pub use char_set::{CharSet, CharSetError};
pub use state::{FlapBoardState, FlapMessage};
pub use theme::FlapTheme;
pub use widget::{CellWidth, FlapBoard};

/// Convenience alias for results that fail with [`CharSetError`].
pub type Result<T> = std::result::Result<T, CharSetError>;
