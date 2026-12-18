use std::cmp::Ordering;

use crate::{calc_result::CalcResult, expressions::types::CellReferenceIndex, model::Model};

use super::util::compare_values;

static EMPTY_CELL: CalcResult = CalcResult::EmptyCell;

/// The row or column a lookup function searches. A range that runs to the end
/// of the sheet, a whole column or a whole row, is read only as far as the
/// sheet's used area (`Model::clip_to_used_area`): the cells past it are empty
/// and are not read one by one. They still take part in the search. `len` is
/// the length of the whole vector and `get` gives `EmptyCell` past what was
/// read, so a search finds what it would have found had every cell been read.
pub(crate) struct LookupVector {
    values: Vec<CalcResult>,
    len: usize,
}

impl From<Vec<CalcResult>> for LookupVector {
    fn from(values: Vec<CalcResult>) -> Self {
        let len = values.len();
        LookupVector { values, len }
    }
}

impl LookupVector {
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    pub(crate) fn get(&self, index: usize) -> &CalcResult {
        self.values.get(index).unwrap_or(&EMPTY_CELL)
    }

    /// The length of the vector up to and including its last cell that is not
    /// empty. Excel's sorted lookups (MATCH with 1 or -1, VLOOKUP, HLOOKUP and
    /// LOOKUP when sorted) ignore the empty cells after the data:
    /// `MATCH(35, A:A)` over 10, 20, 30, 40, 50 in A1:A5 is 3, and
    /// `LOOKUP(9.99E+307, A:A)` finds the last number. Searched as values,
    /// they sent the search to the last row. An empty string returned by a
    /// formula is a value, not an empty cell. The cells that were not read are
    /// all empty, so only the ones read are looked at.
    pub(crate) fn filled_len(&self) -> usize {
        self.values
            .iter()
            .rposition(|value| !matches!(value, CalcResult::EmptyCell))
            .map_or(0, |last| last + 1)
    }

    /// The first position whose value satisfies `predicate`. The cells that
    /// were not read are all empty: the first of them is the answer if no
    /// cell read is and an empty cell is.
    pub(crate) fn position(&self, predicate: impl Fn(&CalcResult) -> bool) -> Option<usize> {
        if let Some(index) = self.values.iter().position(&predicate) {
            return Some(index);
        }
        if self.values.len() < self.len && predicate(&EMPTY_CELL) {
            return Some(self.values.len());
        }
        None
    }
}

// NOTE: We don't know how Excel exactly implements binary search internally.
// This means that if the values on the lookup range are not in order our results and Excel's will differ

// Assumes values are in ascending order, returns matching index or the largest value smaller than target.
// Returns None if target is smaller than the smaller value.
pub(crate) fn binary_search_or_smaller<T: Ord>(target: &T, array: &[T]) -> Option<i32> {
    // We apply binary search leftmost for value in the range
    let n = array.len();
    let mut l = 0;
    let mut r = n;
    while l < r {
        let m = (l + r) / 2;
        if &array[m] < target {
            l = m + 1;
        } else {
            r = m;
        }
    }
    if l == n {
        return Some((l - 1) as i32);
    }
    // Now l points to the leftmost element
    if &array[l] == target {
        return Some(l as i32);
    }
    // If target is less than the minimum return None
    if l == 0 {
        return None;
    }
    Some((l - 1) as i32)
}

// Assumes values are in ascending order, returns matching index or the smaller value larger than target.
// Returns None if target is smaller than the smaller value.
pub(crate) fn binary_search_or_greater<T: Ord>(target: &T, array: &[T]) -> Option<i32> {
    let mut l = 0;
    let mut r = array.len();
    while l < r {
        let mut m = (l + r) / 2;
        match &array[m].cmp(target) {
            Ordering::Less => {
                l = m + 1;
            }
            Ordering::Greater => {
                r = m;
            }
            Ordering::Equal => {
                while m > 1 {
                    if &array[m - 1] == target {
                        m -= 1;
                    } else {
                        break;
                    }
                }
                return Some(m as i32);
            }
        }
    }
    // If target is larger than the maximum return None
    if r == array.len() {
        return None;
    }
    // Now r points to the rightmost element
    Some(r as i32)
}

// Assumes values are in descending order
pub(crate) fn binary_search_descending_or_smaller<T: Ord>(target: &T, array: &[T]) -> Option<i32> {
    let n = array.len();
    let mut l = 0;
    let mut r = n;
    while l < r {
        let m = (l + r) / 2;
        let mut index = n - m - 1;
        match &array[index].cmp(target) {
            Ordering::Less => {
                l = m + 1;
            }
            Ordering::Greater => {
                r = m;
            }
            Ordering::Equal => {
                while index < n - 1 {
                    if &array[index + 1] == target {
                        index += 1;
                    } else {
                        break;
                    }
                }
                return Some(index as i32);
            }
        }
    }
    if l == 0 {
        return None;
    }
    Some((n - l) as i32)
}

// Assumes values are in descending order, returns matching index or the smaller value larger than target.
// Returns None if target is smaller than the smaller value.
pub(crate) fn binary_search_descending_or_greater<T: Ord>(target: &T, array: &[T]) -> Option<i32> {
    let n = array.len();
    let mut l = 0;
    let mut r = n;
    while l < r {
        let m = (l + r) / 2;
        let mut index = n - m - 1;
        match &array[index].cmp(target) {
            Ordering::Less => {
                l = m + 1;
            }
            Ordering::Greater => {
                r = m;
            }
            Ordering::Equal => {
                while index < n - 1 {
                    if &array[index + 1] == target {
                        index += 1;
                    } else {
                        break;
                    }
                }
                return Some(index as i32);
            }
        }
    }
    if r == n {
        return None;
    }
    Some((n - r - 1) as i32)
}

impl<'a> Model<'a> {
    /// Returns an array with the list of cell values in the range
    pub(crate) fn prepare_array(
        &mut self,
        left: &CellReferenceIndex,
        right: &CellReferenceIndex,
        is_row_vector: bool,
    ) -> Vec<CalcResult> {
        let n = if is_row_vector {
            right.row - left.row
        } else {
            right.column - left.column
        } + 1;
        let mut result = vec![];
        for index in 0..n {
            let row;
            let column;
            if is_row_vector {
                row = left.row + index;
                column = left.column;
            } else {
                column = left.column + index;
                row = left.row;
            }
            let value = self.evaluate_cell(CellReferenceIndex {
                sheet: left.sheet,
                row,
                column,
            });
            result.push(value);
        }
        result
    }

    /// The vector from `left` to `right` for a lookup function, read only as
    /// far as the sheet's used area (see `LookupVector`). `is_row_vector` is
    /// as for `prepare_array`.
    pub(crate) fn lookup_vector(
        &mut self,
        left: &CellReferenceIndex,
        right: &CellReferenceIndex,
        is_row_vector: bool,
    ) -> Result<LookupVector, String> {
        let len = if is_row_vector {
            right.row - left.row
        } else {
            right.column - left.column
        } + 1;
        let (row, column) =
            self.clip_to_used_area(left.sheet, left.row, left.column, right.row, right.column)?;
        let right = CellReferenceIndex {
            sheet: left.sheet,
            row,
            column,
        };
        Ok(LookupVector {
            values: self.prepare_array(left, &right, is_row_vector),
            len: len as usize,
        })
    }
}

/// Whether a value of the vector can be compared with the lookup value in a
/// sorted search: a number with a number, a text with a text, a boolean with
/// a boolean. Anything else, an empty cell or an error among them, is passed
/// over.
fn same_kind(value: &CalcResult, target: &CalcResult) -> bool {
    matches!(
        (value, target),
        (CalcResult::Number(_), CalcResult::Number(_))
            | (CalcResult::String(_), CalcResult::String(_))
            | (CalcResult::Boolean(_), CalcResult::Boolean(_))
    )
}

/// The sorted search of MATCH (match type 1), VLOOKUP, HLOOKUP and LOOKUP.
/// Returns the index of the last element equal to `target`, or of the largest
/// element smaller than it. Returns `-2` if `target` is smaller than every
/// element.
///
/// It is a binary search that only compares `target` with values of its own
/// kind (`same_kind`). When the middle of what is left to search is an empty
/// cell or a value of another kind, it steps forward to the first value of
/// the right kind and compares with that one; if there is none before the
/// upper end, everything from the middle on is left out. So with 10, 20, an
/// empty cell, 40, 50 a search for 35 answers 20, the second: the empty cell
/// is the middle, 40 after it is too large, and what is left is 10 and 20.
/// The empty cells after the data are not searched (`LookupVector::filled_len`).
pub(crate) fn binary_search_on_array(target: &CalcResult, array: &LookupVector) -> i32 {
    // An empty lookup value is the number 0.
    let zero = CalcResult::Number(0.0);
    let target = match target {
        CalcResult::EmptyCell | CalcResult::EmptyArg => &zero,
        target => target,
    };
    // How `target` compares with the value at `index`; `None` if the value
    // is not of its kind.
    let compare = |index: i64| -> Option<Ordering> {
        let value = array.get(index as usize);
        if !same_kind(value, target) {
            return None;
        }
        Some(match compare_values(value, target) {
            -1 => Ordering::Greater,
            1 => Ordering::Less,
            _ => Ordering::Equal,
        })
    };
    // The values at `low` and before are known to be too small, the values at
    // `high` and after too large.
    let mut low: i64 = -1;
    let mut high: i64 = array.filled_len() as i64;
    while high - low >= 2 {
        let middle = low + (high - low) / 2;
        let mut at = middle;
        let mut order = compare(at);
        while order.is_none() {
            at += 1;
            if at == high {
                break;
            }
            order = compare(at);
            if order == Some(Ordering::Less) && at == high - 1 {
                // Too large and the last one: nothing from the middle on.
                order = None;
                break;
            }
        }
        match order {
            None => high = middle,
            Some(Ordering::Less) => high = at,
            Some(Ordering::Greater) => low = at,
            Some(Ordering::Equal) => {
                // The last of the values equal to it that follow one another.
                while at + 1 < high && compare(at + 1) == Some(Ordering::Equal) {
                    at += 1;
                }
                return at as i32;
            }
        }
    }
    // If target is less than the minimum return #N/A
    if low < 0 {
        return -2;
    }
    low as i32
}
