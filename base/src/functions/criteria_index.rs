//! COUNTIF, COUNTIFS, SUMIF, SUMIFS and the other *IFS functions whose first
//! criterion is an exact equality, answered by visiting only the cells that can
//! meet it.
//!
//! A sheet with thousands of these formulas over the same range (a total per
//! customer, a "does this value appear twice" check copied down a column) used
//! to test every cell of the range once per formula. The second formula of a
//! pass that tests a range reads it once and records, for every value, the
//! cells holding it; this and every later formula of the pass then visit only
//! the cells recorded under their criterion and test them as before.
//!
//! The index never changes an answer. It only takes criteria that
//! `build_criteria` turns into an exact equality and that no empty cell meets:
//! a number at least 2 in absolute value (below that, two different doubles
//! can be closer than `f64::EPSILON`), a boolean, a non-empty text without
//! operators or wildcards, or an empty criterion, which meets the numbers
//! within `f64::EPSILON` of 0. Every other criterion keeps the full scan. The
//! cells visited still go through every criterion, so an index that records
//! too many cells only costs time. Only the first criterion's range is
//! indexed: the scan reads it at every cell, so reading it whole reads nothing
//! the scan would not. The values of a pass are final once read, and the
//! index is dropped with the pass: a restart, an unwinding or a new evaluation
//! start from nothing.

use std::collections::HashMap;
use std::sync::Arc;

use crate::calc_result::CalcResult;
use crate::expressions::token::is_english_error_string;
use crate::expressions::types::CellReferenceIndex;
use crate::functions::util::parse_date_criterion;
use crate::locale::Locale;
use crate::model::Model;
use crate::number_format::parse_finite_number;
use crate::types::DateSystem;

/// The value an exact-equality criterion looks for. A number is kept as its
/// bits, which is exact for the numbers taken (see `number_key`).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) enum EqualityKey {
    Number(u64),
    Text(String),
    Boolean(bool),
    /// An empty criterion: numbers within `f64::EPSILON` of 0.
    Zero,
}

/// A block of cells of one sheet: `rows` by `columns` from (`row`, `column`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct CriteriaIndexKey {
    pub(crate) sheet: u32,
    pub(crate) row: i32,
    pub(crate) column: i32,
    pub(crate) rows: i32,
    pub(crate) columns: i32,
}

/// For every value, the cells of the block holding it, as offsets
/// `row * columns + column` from its top left, in reading order.
#[derive(Default, Debug)]
pub(crate) struct CriteriaIndex {
    cells: HashMap<EqualityKey, Vec<usize>>,
}

impl CriteriaIndex {
    pub(crate) fn cells(&self, key: &EqualityKey) -> &[usize] {
        self.cells.get(key).map_or(&[], Vec::as_slice)
    }
}

/// Numbers whose equality `build_criteria` decides within `f64::EPSILON`: from
/// 2 up in absolute value two different doubles are further apart than that,
/// so the bits decide it exactly.
fn number_key(number: f64) -> Option<EqualityKey> {
    (number.is_finite() && number.abs() >= 2.0).then_some(EqualityKey::Number(number.to_bits()))
}

/// The key of a criterion that `build_criteria` turns into an exact equality no
/// empty cell meets, following its branches in the same order; `None` for any
/// other criterion.
pub(crate) fn equality_key(
    criterion: &CalcResult,
    locale: &Locale,
    date_system: DateSystem,
) -> Option<EqualityKey> {
    match criterion {
        CalcResult::Number(number) => number_key(*number),
        CalcResult::Boolean(boolean) => Some(EqualityKey::Boolean(*boolean)),
        CalcResult::EmptyCell | CalcResult::EmptyArg => Some(EqualityKey::Zero),
        CalcResult::String(text) => {
            if text.starts_with('<') || text.starts_with('>') {
                return None;
            }
            let value = text.strip_prefix('=').unwrap_or(text);
            if let Some(number) = parse_finite_number(value) {
                return number_key(number);
            }
            if let Ok(boolean) = value.to_lowercase().parse::<bool>() {
                return Some(EqualityKey::Boolean(boolean));
            }
            if is_english_error_string(value) || value.contains('*') || value.contains('?') {
                return None;
            }
            if let Some(number) = parse_date_criterion(value, locale, date_system) {
                return number_key(number);
            }
            if value.is_empty() {
                return None;
            }
            Some(EqualityKey::Text(value.to_lowercase()))
        }
        _ => None,
    }
}

/// The keys a cell value is recorded under: every key whose criterion it can
/// meet. A text that reads as a number meets that number too.
fn value_keys(value: &CalcResult) -> [Option<EqualityKey>; 2] {
    match value {
        CalcResult::Number(number) => [
            number_key(*number).or((number.abs() < f64::EPSILON).then_some(EqualityKey::Zero)),
            None,
        ],
        CalcResult::Boolean(boolean) => [Some(EqualityKey::Boolean(*boolean)), None],
        CalcResult::String(text) if !text.is_empty() => [
            Some(EqualityKey::Text(text.to_lowercase())),
            parse_finite_number(text).and_then(number_key),
        ],
        _ => [None, None],
    }
}

impl<'a> Model<'a> {
    /// The criteria index of `key`, built when a pass asks for it the second
    /// time, so that a range tested once is not read twice. `None` outside a
    /// pass, on the first request, or when the pass is being abandoned or
    /// unwinding while the block is read: then the caller scans.
    pub(crate) fn criteria_index(&mut self, key: CriteriaIndexKey) -> Option<Arc<CriteriaIndex>> {
        if !self.evaluation.in_pass {
            return None;
        }
        if let Some(index) = self.evaluation.criteria_indexes.get(&key) {
            return Some(index.clone());
        }
        if self.evaluation.criteria_index_requests.insert(key) {
            return None;
        }
        let mut index = CriteriaIndex::default();
        for row in 0..key.rows {
            for column in 0..key.columns {
                let value = self.evaluate_cell(CellReferenceIndex {
                    sheet: key.sheet,
                    row: key.row + row,
                    column: key.column + column,
                });
                let offset = row as usize * key.columns as usize + column as usize;
                for value_key in value_keys(&value).into_iter().flatten() {
                    index.cells.entry(value_key).or_default().push(offset);
                }
            }
        }
        if self.evaluation.restart.is_some() || self.evaluation.unwinding {
            return None;
        }
        let index = Arc::new(index);
        self.evaluation.criteria_indexes.insert(key, index.clone());
        Some(index)
    }
}
