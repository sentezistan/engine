//! Window chrome composition; controls live in `ui::widgets`.

mod title_bar;
mod top_row;

pub use crate::ui::widgets::{ribbon, RibbonControls};
pub use title_bar::title_bar;
pub use top_row::top_row;

pub type StateFn<'a> = crate::ui::widgets::ActionStateFn<'a>;

/// Chrome selections that live outside the editor session: ribbon tab and run type.
#[derive(Default)]
pub struct UiState {
    pub tab: usize,
    pub run_type: usize,
}
