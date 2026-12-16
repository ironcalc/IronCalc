//! What a list of external diffs changes, without applying it: the kind of
//! each diff and the sheet, cells or range it touches. A collaboration
//! service uses it to keep a log of who changed which cells.

use serde::Serialize;

use super::history::{Diff, DiffType, QueueDiffs};

/// One diff of an external diff list, as far as a change log needs it.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct DiffSummary {
    /// The diff's kind, such as `SetCellValue` or `InsertRows`.
    pub kind: &'static str,
    /// True when the diff is applied backwards (an undo).
    pub undo: bool,
    /// The sheet the diff changes, if it changes one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet: Option<u32>,
    /// The first row it touches, for cells, ranges and row operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<i32>,
    /// The first column it touches, for cells, ranges and column operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<i32>,
    /// Columns covered from `column`, for ranges and column operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i32>,
    /// Rows covered from `row`, for ranges and row operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i32>,
}

impl DiffSummary {
    fn new(kind: &'static str, undo: bool) -> Self {
        DiffSummary {
            kind,
            undo,
            sheet: None,
            row: None,
            column: None,
            width: None,
            height: None,
        }
    }
}

fn summarize(diff: &Diff, undo: bool) -> DiffSummary {
    let mut summary = DiffSummary::new(kind_of(diff), undo);
    let cell = |summary: &mut DiffSummary, sheet: u32, row: i32, column: i32| {
        summary.sheet = Some(sheet);
        summary.row = Some(row);
        summary.column = Some(column);
    };
    match diff {
        Diff::SetCellValue {
            sheet, row, column, ..
        }
        | Diff::CellClearFormatting {
            sheet, row, column, ..
        }
        | Diff::SetCellStyle {
            sheet, row, column, ..
        }
        | Diff::ApplyNamedStyle {
            sheet, row, column, ..
        }
        | Diff::SetCellLink {
            sheet, row, column, ..
        } => cell(&mut summary, *sheet, *row, *column),
        Diff::SetArrayValue {
            sheet,
            row,
            column,
            width,
            height,
            ..
        }
        | Diff::RangeClearContents {
            sheet,
            row,
            column,
            width,
            height,
            ..
        }
        | Diff::RangeClearAll {
            sheet,
            row,
            column,
            width,
            height,
            ..
        } => {
            cell(&mut summary, *sheet, *row, *column);
            summary.width = Some(*width);
            summary.height = Some(*height);
        }
        Diff::SetColumnWidth { sheet, column, .. }
        | Diff::SetColumnHidden { sheet, column, .. }
        | Diff::SetColumnStyle { sheet, column, .. }
        | Diff::DeleteColumnStyle { sheet, column, .. } => {
            summary.sheet = Some(*sheet);
            summary.column = Some(*column);
            summary.width = Some(1);
        }
        Diff::SetRowHeight { sheet, row, .. }
        | Diff::SetRowHidden { sheet, row, .. }
        | Diff::SetRowStyle { sheet, row, .. }
        | Diff::DeleteRowStyle { sheet, row, .. } => {
            summary.sheet = Some(*sheet);
            summary.row = Some(*row);
            summary.height = Some(1);
        }
        Diff::InsertRows { sheet, row, count }
        | Diff::DeleteRows {
            sheet, row, count, ..
        } => {
            summary.sheet = Some(*sheet);
            summary.row = Some(*row);
            summary.height = Some(*count);
        }
        Diff::InsertColumns {
            sheet,
            column,
            count,
        }
        | Diff::DeleteColumns {
            sheet,
            column,
            count,
            ..
        } => {
            summary.sheet = Some(*sheet);
            summary.column = Some(*column);
            summary.width = Some(*count);
        }
        Diff::MoveRows {
            sheet,
            row,
            row_count,
            ..
        } => {
            summary.sheet = Some(*sheet);
            summary.row = Some(*row);
            summary.height = Some(*row_count);
        }
        Diff::MoveColumns {
            sheet,
            column,
            column_count,
            ..
        } => {
            summary.sheet = Some(*sheet);
            summary.column = Some(*column);
            summary.width = Some(*column_count);
        }
        Diff::DeleteSheet { sheet, .. }
        | Diff::SetFrozenRowsCount { sheet, .. }
        | Diff::SetFrozenColumnsCount { sheet, .. }
        | Diff::SetShowGridLines { sheet, .. }
        | Diff::AddConditionalFormatting { sheet, .. }
        | Diff::DeleteConditionalFormatting { sheet, .. }
        | Diff::UpdateConditionalFormatting { sheet, .. }
        | Diff::SwapConditionalFormattingPriority { sheet, .. }
        | Diff::SetMergedCells { sheet, .. } => summary.sheet = Some(*sheet),
        Diff::NewSheet { index, .. }
        | Diff::RenameSheet { index, .. }
        | Diff::SetSheetColor { index, .. }
        | Diff::SetSheetState { index, .. } => summary.sheet = Some(*index),
        Diff::DuplicateSheet { new_index, .. } => summary.sheet = Some(*new_index),
        Diff::MoveSheet { sheet_index, .. } => summary.sheet = Some(*sheet_index),
        Diff::SetTheme { .. }
        | Diff::CreateDefinedName { .. }
        | Diff::DeleteDefinedName { .. }
        | Diff::UpdateDefinedName { .. }
        | Diff::CreateNamedFunction { .. }
        | Diff::DeleteNamedFunction { .. }
        | Diff::UpdateNamedFunction { .. }
        | Diff::SetFocusOnOpen { .. }
        | Diff::SetDateSystem { .. }
        | Diff::SetLocale { .. }
        | Diff::SetWorkbookName { .. }
        | Diff::SetTimezone { .. }
        | Diff::CreateNamedStyle { .. }
        | Diff::DeleteNamedStyle { .. }
        | Diff::UpdateNamedStyle { .. } => {}
    }
    summary
}

fn kind_of(diff: &Diff) -> &'static str {
    match diff {
        Diff::CreateNamedFunction { .. } => "CreateNamedFunction",
        Diff::DeleteNamedFunction { .. } => "DeleteNamedFunction",
        Diff::UpdateNamedFunction { .. } => "UpdateNamedFunction",
        Diff::SetFocusOnOpen { .. } => "SetFocusOnOpen",
        Diff::SetDateSystem { .. } => "SetDateSystem",
        Diff::SetCellValue { .. } => "SetCellValue",
        Diff::SetArrayValue { .. } => "SetArrayValue",
        Diff::RangeClearContents { .. } => "RangeClearContents",
        Diff::RangeClearAll { .. } => "RangeClearAll",
        Diff::CellClearFormatting { .. } => "CellClearFormatting",
        Diff::SetCellStyle { .. } => "SetCellStyle",
        Diff::ApplyNamedStyle { .. } => "ApplyNamedStyle",
        Diff::SetColumnWidth { .. } => "SetColumnWidth",
        Diff::SetColumnHidden { .. } => "SetColumnHidden",
        Diff::SetRowHeight { .. } => "SetRowHeight",
        Diff::SetRowHidden { .. } => "SetRowHidden",
        Diff::SetColumnStyle { .. } => "SetColumnStyle",
        Diff::SetRowStyle { .. } => "SetRowStyle",
        Diff::DeleteColumnStyle { .. } => "DeleteColumnStyle",
        Diff::DeleteRowStyle { .. } => "DeleteRowStyle",
        Diff::InsertRows { .. } => "InsertRows",
        Diff::DeleteRows { .. } => "DeleteRows",
        Diff::InsertColumns { .. } => "InsertColumns",
        Diff::DeleteColumns { .. } => "DeleteColumns",
        Diff::DeleteSheet { .. } => "DeleteSheet",
        Diff::SetFrozenRowsCount { .. } => "SetFrozenRowsCount",
        Diff::SetFrozenColumnsCount { .. } => "SetFrozenColumnsCount",
        Diff::NewSheet { .. } => "NewSheet",
        Diff::DuplicateSheet { .. } => "DuplicateSheet",
        Diff::RenameSheet { .. } => "RenameSheet",
        Diff::MoveSheet { .. } => "MoveSheet",
        Diff::SetSheetColor { .. } => "SetSheetColor",
        Diff::SetSheetState { .. } => "SetSheetState",
        Diff::SetShowGridLines { .. } => "SetShowGridLines",
        Diff::SetTheme { .. } => "SetTheme",
        Diff::CreateDefinedName { .. } => "CreateDefinedName",
        Diff::DeleteDefinedName { .. } => "DeleteDefinedName",
        Diff::UpdateDefinedName { .. } => "UpdateDefinedName",
        Diff::MoveColumns { .. } => "MoveColumns",
        Diff::MoveRows { .. } => "MoveRows",
        Diff::SetLocale { .. } => "SetLocale",
        Diff::SetWorkbookName { .. } => "SetWorkbookName",
        Diff::SetTimezone { .. } => "SetTimezone",
        Diff::CreateNamedStyle { .. } => "CreateNamedStyle",
        Diff::DeleteNamedStyle { .. } => "DeleteNamedStyle",
        Diff::UpdateNamedStyle { .. } => "UpdateNamedStyle",
        Diff::AddConditionalFormatting { .. } => "AddConditionalFormatting",
        Diff::DeleteConditionalFormatting { .. } => "DeleteConditionalFormatting",
        Diff::UpdateConditionalFormatting { .. } => "UpdateConditionalFormatting",
        Diff::SetCellLink { .. } => "SetCellLink",
        Diff::SwapConditionalFormattingPriority { .. } => "SwapConditionalFormattingPriority",
        Diff::SetMergedCells { .. } => "SetMergedCells",
    }
}

/// Describes the diffs of an external diff list (what
/// [UserModel::flush_send_queue](super::UserModel::flush_send_queue) sends)
/// in the order they would be applied.
pub fn describe_external_diffs(diff_list_str: &[u8]) -> Result<Vec<DiffSummary>, String> {
    let queue_diffs_list = bitcode::decode::<Vec<QueueDiffs>>(diff_list_str)
        .map_err(|_| "Error parsing diff list".to_string())?;
    let mut summaries = Vec::new();
    for queue_diff in queue_diffs_list {
        let undo = !matches!(queue_diff.r#type, DiffType::Redo);
        if undo {
            for diff in queue_diff.list.iter().rev() {
                summaries.push(summarize(diff, true));
            }
        } else {
            for diff in &queue_diff.list {
                summaries.push(summarize(diff, false));
            }
        }
    }
    Ok(summaries)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use crate::test::util::new_empty_model;
    use crate::UserModel;

    use super::describe_external_diffs;

    #[test]
    fn describes_cell_and_range_diffs() {
        let model = new_empty_model();
        let mut user = UserModel::from_model(model);
        user.set_user_input(0, 3, 2, "42").unwrap();
        user.insert_rows(0, 5, 2).unwrap();
        let diffs = user.flush_send_queue();
        let summaries = describe_external_diffs(&diffs).unwrap();
        assert_eq!(summaries.len(), 2);
        assert_eq!(summaries[0].kind, "SetCellValue");
        assert_eq!(
            (summaries[0].sheet, summaries[0].row, summaries[0].column),
            (Some(0), Some(3), Some(2))
        );
        assert_eq!(summaries[1].kind, "InsertRows");
        assert_eq!((summaries[1].row, summaries[1].height), (Some(5), Some(2)));
        assert!(describe_external_diffs(&[1, 2, 3]).is_err());
    }
}
