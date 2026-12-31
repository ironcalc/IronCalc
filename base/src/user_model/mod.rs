#![deny(missing_docs)]

mod auto_filter;
mod autofill;
mod border;
mod border_utils;
mod cells_block;
mod clipboard;
mod common;
mod conditional_formatting;
mod diff_summary;
pub(crate) mod history;
mod links;
mod merged_cells;
mod named_cell_styles;
mod sequence_detector;
mod ui;
mod undo_redo;
pub(crate) mod visible_cells;

pub use common::UserModel;
pub use diff_summary::{describe_external_diffs, DiffSummary};

#[cfg(test)]
pub use ui::SelectedView;

pub use cells_block::{CellText, CellsBlock, FillRun};
pub use clipboard::ClipboardData;
pub use common::BorderArea;
