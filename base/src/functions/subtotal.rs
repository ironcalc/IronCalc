use std::cmp::Ordering;

use crate::{
    calc_result::CalcResult,
    expressions::{
        parser::{parse_range, ArrayNode, Node},
        token::Error,
        types::CellReferenceIndex,
    },
    functions::{
        statistical::{mode_functions::find_modes, percentile::percentile_inc_impl},
        Function,
    },
    model::Model,
};

/// Excel has a complicated way of filtering + hidden rows
/// As a first a approximation a table can either have filtered rows or hidden rows, but not both.
/// Internally hey both will be marked as hidden rows. Hidden rows
/// The behaviour is the same for SUBTOTAL(100s,) => ignore those
/// But changes for the SUBTOTAL(1-11, ) those ignore filtered but take hidden into account.
/// In Excel filters are non-dynamic. Once you apply filters in a table (say value in column 1 should > 20) they
/// stay that way, even if you change the value of the values in the table after the fact.
/// If you try to hide rows in a table with filtered rows they will behave as if filtered
/// Also both functions leave out the cells with a SUBTOTAL or an AGGREGATE in their formula
///
/// The function that SUBTOTAL or AGGREGATE applies to the values
#[derive(Clone, Copy, PartialEq)]
enum Aggregation {
    Average,
    Count,
    CountA,
    Max,
    Min,
    Product,
    StdevS,
    StdevP,
    Sum,
    VarS,
    VarP,
    Median,
    ModeSngl,
    Large,
    Small,
    PercentileInc,
    QuartileInc,
    PercentileExc,
    QuartileExc,
}

impl Aggregation {
    /// The function of a `function_num` of AGGREGATE (1 to 19). Those of
    /// SUBTOTAL are the first eleven.
    fn from_function_num(function_num: i32) -> Option<Aggregation> {
        Some(match function_num {
            1 => Aggregation::Average,
            2 => Aggregation::Count,
            3 => Aggregation::CountA,
            4 => Aggregation::Max,
            5 => Aggregation::Min,
            6 => Aggregation::Product,
            7 => Aggregation::StdevS,
            8 => Aggregation::StdevP,
            9 => Aggregation::Sum,
            10 => Aggregation::VarS,
            11 => Aggregation::VarP,
            12 => Aggregation::Median,
            13 => Aggregation::ModeSngl,
            14 => Aggregation::Large,
            15 => Aggregation::Small,
            16 => Aggregation::PercentileInc,
            17 => Aggregation::QuartileInc,
            18 => Aggregation::PercentileExc,
            19 => Aggregation::QuartileExc,
            _ => return None,
        })
    }

    /// The functions of the form `AGGREGATE(function_num, options, array, k)`
    fn takes_k(self) -> bool {
        matches!(
            self,
            Aggregation::Large
                | Aggregation::Small
                | Aggregation::PercentileInc
                | Aggregation::QuartileInc
                | Aggregation::PercentileExc
                | Aggregation::QuartileExc
        )
    }
}

/// True if there is a SUBTOTAL or an AGGREGATE anywhere in the formula, also
/// where it is not evaluated: `IF(FALSE,SUBTOTAL(9,A1:A3),10)`. Only the
/// formula itself counts, not what its defined names, its named functions or
/// the cells it refers to stand for.
fn contains_subtotal(node: &Node) -> bool {
    match node {
        Node::FunctionKind { kind, args } => {
            matches!(kind, Function::Subtotal | Function::Aggregate)
                || args.iter().any(contains_subtotal)
        }
        Node::NamedFunctionKind { args, .. } | Node::OpUnionKind(args) => {
            args.iter().any(contains_subtotal)
        }
        Node::LambdaDefKind { body, .. } => contains_subtotal(body),
        Node::LambdaCallKind { lambda, args } => {
            contains_subtotal(lambda) || args.iter().any(contains_subtotal)
        }
        Node::OpRangeKind { left, right }
        | Node::OpIntersectKind { left, right }
        | Node::OpConcatenateKind { left, right }
        | Node::OpSumKind { left, right, .. }
        | Node::OpProductKind { left, right, .. }
        | Node::OpPowerKind { left, right }
        | Node::CompareKind { left, right, .. } => {
            contains_subtotal(left) || contains_subtotal(right)
        }
        Node::UnaryKind { right, .. } => contains_subtotal(right),
        Node::ImplicitIntersection { child, .. } | Node::SpillRangeOperator { child } => {
            contains_subtotal(child)
        }
        Node::BooleanKind(_)
        | Node::NumberKind(_)
        | Node::StringKind(_)
        | Node::ReferenceKind { .. }
        | Node::RangeKind { .. }
        | Node::WrongReferenceKind { .. }
        | Node::WrongRangeKind { .. }
        | Node::ArrayKind(_)
        | Node::DefinedNameKind { .. }
        | Node::TableNameKind(_)
        | Node::NamedVariableKind { .. }
        | Node::ErrorKind(_)
        | Node::ParseErrorKind(_)
        | Node::EmptyArgKind => false,
    }
}

/// What SUBTOTAL or AGGREGATE leave out of their references, and what they
/// take that is not a reference.
struct Rules {
    /// Rows that the filter of a table or the autofilter of the sheet hides
    skip_filtered: bool,
    /// Rows hidden by hand, or in a collapsed group. A hidden column is never
    /// left out.
    skip_hidden: bool,
    /// Error values. If they are not left out, the first one is the result.
    skip_errors: bool,
    /// Cells with a SUBTOTAL or an AGGREGATE in their formula
    skip_nested: bool,
    /// What is done with an argument that is not a reference
    other: OtherArguments,
}

#[derive(Clone, Copy, PartialEq)]
enum OtherArguments {
    /// SUBTOTAL takes a number
    Values,
    /// The references of AGGREGATE: anything else is `#VALUE!`
    Refuse,
    /// The array of `AGGREGATE(function_num, options, array, k)`. Only the
    /// errors can be left out of an array: it has no rows to hide.
    Array,
}

/// What [`Model::aggregation_values`] finds in the arguments
#[derive(Default)]
struct Collected {
    numbers: Vec<f64>,
    /// How many are not empty, for COUNTA
    not_empty: usize,
    /// The first error value, unless they are left out
    error: Option<CalcResult>,
}

#[derive(PartialEq, Debug)]
pub enum CellTableStatus {
    Normal,
    Hidden,
    Filtered,
}

impl<'a> Model<'a> {
    fn get_table_for_cell(&self, sheet_index: u32, row: i32, column: i32) -> bool {
        let worksheet = match self.workbook.worksheet(sheet_index) {
            Ok(ws) => ws,
            Err(_) => return false,
        };
        for table in self.workbook.tables.values() {
            if worksheet.name != table.sheet_name {
                continue;
            }
            // (column, row, column, row)
            if let Ok((column1, row1, column2, row2)) = parse_range(&table.reference) {
                if ((column >= column1) && (column <= column2)) && ((row >= row1) && (row <= row2))
                {
                    return table.has_filters;
                }
            }
        }
        false
    }

    fn cell_hidden_status(
        &self,
        sheet_index: u32,
        row: i32,
        column: i32,
    ) -> Result<CellTableStatus, String> {
        let worksheet = self.workbook.worksheet(sheet_index)?;
        let mut hidden = false;
        for row_style in &worksheet.rows {
            if row_style.r == row {
                hidden = row_style.hidden;
                break;
            }
        }
        if !hidden {
            return Ok(CellTableStatus::Normal);
        }
        // The row is hidden, we need to know if a filter did it. The autofilter of the
        // sheet hides whole rows, so the column does not need to be in its range.
        if self.is_in_filtered_rows(sheet_index, row)?
            || self.get_table_for_cell(sheet_index, row, column)
        {
            Ok(CellTableStatus::Filtered)
        } else {
            Ok(CellTableStatus::Hidden)
        }
    }

    /// True if the formula of the cell has a SUBTOTAL or an AGGREGATE
    fn cell_is_nested(&self, sheet_index: u32, row: i32, column: i32) -> bool {
        self.workbook.worksheets[sheet_index as usize]
            .cell(row, column)
            .and_then(|cell| cell.get_formula())
            .is_some_and(|f| {
                contains_subtotal(&self.parsed_formulas[sheet_index as usize][f as usize].0)
            })
    }

    /// The values of the arguments of SUBTOTAL or AGGREGATE, without what the
    /// rules leave out. Both functions, with every `function_num`, get their
    /// values here.
    fn aggregation_values(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
        rules: &Rules,
    ) -> Result<Collected, CalcResult> {
        let mut collected = Collected::default();
        for arg in args {
            if rules.other == OtherArguments::Values
                && matches!(
                    arg,
                    Node::FunctionKind {
                        kind: Function::Subtotal,
                        ..
                    }
                )
            {
                // SUBTOTAL skips a SUBTOTAL that is an argument
                continue;
            }
            match self.evaluate_reference_or_union(arg, cell) {
                CalcResult::Range { left, right } => {
                    self.aggregation_values_of_range(left, right, cell, rules, &mut collected)?;
                }
                CalcResult::Union(areas) => {
                    for area in areas {
                        self.aggregation_values_of_range(
                            area.left,
                            area.right,
                            cell,
                            rules,
                            &mut collected,
                        )?;
                    }
                }
                error @ CalcResult::Error { .. } => match rules.other {
                    OtherArguments::Values => {
                        collected.not_empty += 1;
                        collected.error.get_or_insert(error);
                    }
                    OtherArguments::Refuse | OtherArguments::Array => return Err(error),
                },
                CalcResult::Array(array) if rules.other == OtherArguments::Array => {
                    for node in array.into_iter().flatten() {
                        match node {
                            ArrayNode::Number(value) => {
                                collected.numbers.push(value);
                                collected.not_empty += 1;
                            }
                            ArrayNode::Error(error) => {
                                if !rules.skip_errors {
                                    collected.not_empty += 1;
                                    collected.error.get_or_insert(CalcResult::new_error(
                                        error,
                                        cell,
                                        "Error in array".to_string(),
                                    ));
                                }
                            }
                            ArrayNode::Boolean(_) | ArrayNode::String(_) => {
                                collected.not_empty += 1;
                            }
                            ArrayNode::Empty => {}
                        }
                    }
                }
                CalcResult::Number(value) if rules.other != OtherArguments::Refuse => {
                    collected.numbers.push(value);
                    collected.not_empty += 1;
                }
                CalcResult::String(_) | CalcResult::Boolean(_)
                    if rules.other == OtherArguments::Values =>
                {
                    collected.not_empty += 1;
                }
                CalcResult::EmptyCell | CalcResult::EmptyArg
                    if rules.other == OtherArguments::Values =>
                {
                    collected.numbers.push(0.0);
                }
                CalcResult::Array(_) | CalcResult::Lambda(_)
                    if rules.other == OtherArguments::Values =>
                {
                    return Err(CalcResult::Error {
                        error: Error::NIMPL,
                        origin: cell,
                        message: "Arrays not supported yet".to_string(),
                    });
                }
                _ => {
                    return Err(CalcResult::new_error(
                        Error::VALUE,
                        cell,
                        "Expected a reference".to_string(),
                    ));
                }
            }
        }
        Ok(collected)
    }

    fn aggregation_values_of_range(
        &mut self,
        left: CellReferenceIndex,
        right: CellReferenceIndex,
        cell: CellReferenceIndex,
        rules: &Rules,
        collected: &mut Collected,
    ) -> Result<(), CalcResult> {
        if left.sheet != right.sheet {
            return Err(CalcResult::new_error(
                Error::VALUE,
                cell,
                "Ranges are in different sheets".to_string(),
            ));
        }
        let row1 = left.row;
        let column1 = left.column;
        let (row2, column2) = self
            .clip_to_used_area(left.sheet, row1, column1, right.row, right.column)
            .map_err(|message| CalcResult::new_error(Error::ERROR, cell, message))?;

        for row in row1..=row2 {
            let skip_row = match self
                .cell_hidden_status(left.sheet, row, column1)
                .map_err(|message| CalcResult::new_error(Error::ERROR, cell, message))?
            {
                CellTableStatus::Normal => false,
                CellTableStatus::Filtered => rules.skip_filtered,
                CellTableStatus::Hidden => rules.skip_hidden,
            };
            if skip_row {
                continue;
            }
            for column in column1..=column2 {
                if rules.skip_nested && self.cell_is_nested(left.sheet, row, column) {
                    continue;
                }
                match self.evaluate_cell(CellReferenceIndex {
                    sheet: left.sheet,
                    row,
                    column,
                }) {
                    CalcResult::Number(value) => {
                        collected.numbers.push(value);
                        collected.not_empty += 1;
                    }
                    error @ CalcResult::Error { .. } => {
                        if !rules.skip_errors {
                            collected.not_empty += 1;
                            collected.error.get_or_insert(error);
                        }
                    }
                    CalcResult::EmptyCell | CalcResult::EmptyArg => {}
                    _ => {
                        // Text and booleans count only for COUNTA
                        collected.not_empty += 1;
                    }
                }
            }
        }
        Ok(())
    }

    /// Applies the function to the values. `k` is the second argument of the
    /// functions that have one: LARGE, SMALL, the percentiles and quartiles.
    fn aggregation_result(
        &self,
        aggregation: Aggregation,
        collected: Collected,
        k: f64,
        cell: CellReferenceIndex,
    ) -> CalcResult {
        let Collected {
            numbers: mut values,
            not_empty,
            error,
        } = collected;
        // The functions that count do not mind the errors
        match aggregation {
            Aggregation::Count => return CalcResult::Number(values.len() as f64),
            Aggregation::CountA => return CalcResult::Number(not_empty as f64),
            _ => {}
        }
        if let Some(error) = error {
            return error;
        }
        let new_error =
            |error: Error, message: &str| CalcResult::new_error(error, cell, message.to_string());
        let count = values.len();
        let n = count as f64;
        let sum: f64 = values.iter().sum();
        let ascending = |a: &f64, b: &f64| a.partial_cmp(b).unwrap_or(Ordering::Equal);
        let result = match aggregation {
            Aggregation::Count | Aggregation::CountA => n,
            Aggregation::Sum => sum,
            Aggregation::Average => {
                if count == 0 {
                    return new_error(Error::DIV, "Division by 0!");
                }
                sum / n
            }
            // As MAX, MIN and PRODUCT with no numbers
            Aggregation::Max => values.iter().copied().reduce(f64::max).unwrap_or(0.0),
            Aggregation::Min => values.iter().copied().reduce(f64::min).unwrap_or(0.0),
            Aggregation::Product => {
                if count == 0 {
                    0.0
                } else {
                    values.iter().product()
                }
            }
            Aggregation::VarS | Aggregation::StdevS | Aggregation::VarP | Aggregation::StdevP => {
                let sample = matches!(aggregation, Aggregation::VarS | Aggregation::StdevS);
                let divisor = if sample { n - 1.0 } else { n };
                if count == 0 || (sample && count < 2) {
                    return new_error(Error::DIV, "Division by 0!");
                }
                let average = sum / n;
                let mut variance = 0.0;
                for value in &values {
                    variance += (value - average).powi(2) / divisor;
                }
                if matches!(aggregation, Aggregation::StdevS | Aggregation::StdevP) {
                    variance.sqrt()
                } else {
                    variance
                }
            }
            Aggregation::Median => {
                if count == 0 {
                    return new_error(Error::NUM, "No numeric values");
                }
                values.sort_by(ascending);
                if count % 2 == 1 {
                    values[count / 2]
                } else {
                    (values[count / 2 - 1] + values[count / 2]) / 2.0
                }
            }
            Aggregation::ModeSngl => {
                let (modes, max_count) = find_modes(&values);
                match modes.first() {
                    Some(mode) if max_count >= 2 => *mode,
                    _ => return new_error(Error::NA, "No value appears more than once"),
                }
            }
            Aggregation::Large | Aggregation::Small => {
                // As LARGE and SMALL: k is compared with 1 and with the count
                // before it is rounded, up for LARGE and down for SMALL
                if k.is_nan() || k < 1.0 || k > n {
                    return new_error(Error::NUM, "k is out of range");
                }
                values.sort_by(ascending);
                if aggregation == Aggregation::Large {
                    values[count - k.ceil() as usize]
                } else {
                    values[k.trunc() as usize - 1]
                }
            }
            Aggregation::PercentileInc | Aggregation::QuartileInc => {
                let k = if aggregation == Aggregation::QuartileInc {
                    k.floor() / 4.0
                } else {
                    k
                };
                if count == 0 || !(0.0..=1.0).contains(&k) {
                    return new_error(Error::NUM, "k is out of range");
                }
                values.sort_by(ascending);
                percentile_inc_impl(&values, k)
            }
            Aggregation::PercentileExc | Aggregation::QuartileExc => {
                let k = if aggregation == Aggregation::QuartileExc {
                    k.floor() / 4.0
                } else {
                    k
                };
                // NaN fails the first test
                if count == 0 || !(k > 0.0 && k < 1.0) || k < 1.0 / (n + 1.0) || k > n / (n + 1.0) {
                    return new_error(Error::NUM, "k is out of range");
                }
                values.sort_by(ascending);
                let rank = k * (n + 1.0) - 1.0;
                let low = rank.floor() as usize;
                let high = (low + 1).min(count - 1);
                values[low] + (rank - rank.floor()) * (values[high] - values[low])
            }
        };
        CalcResult::Number(result)
    }

    /// SUBTOTAL(function_num, ref1, [ref2], ...)
    ///
    /// `function_num` is 1 to 11, or 101 to 111 to leave out the hidden rows.
    pub(crate) fn fn_subtotal(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() < 2 {
            return CalcResult::new_args_number_error(cell);
        }
        let value = match self.get_number(&args[0], cell) {
            Ok(f) => f.trunc() as i32,
            Err(s) => return s,
        };
        let (function_num, skip_hidden) = match value {
            1..=11 => (value, false),
            101..=111 => (value - 100, true),
            _ => (0, false),
        };
        let aggregation = match Aggregation::from_function_num(function_num) {
            Some(aggregation) => aggregation,
            None => {
                return CalcResult::new_error(
                    Error::VALUE,
                    cell,
                    format!("Invalid value for SUBTOTAL: {value}"),
                )
            }
        };
        let rules = Rules {
            skip_filtered: true,
            skip_hidden,
            skip_errors: false,
            skip_nested: true,
            other: OtherArguments::Values,
        };
        match self.aggregation_values(&args[1..], cell, &rules) {
            Ok(collected) => self.aggregation_result(aggregation, collected, 0.0, cell),
            Err(error) => error,
        }
    }

    /// AGGREGATE(function_num, options, ref1, [ref2], ...)
    /// AGGREGATE(function_num, options, array, k)
    ///
    /// `function_num` is 1 to 19; from 14 on it is the second form. `options`
    /// is 0 to 7 and says what is left out of the references:
    ///
    /// | options | hidden rows | errors | nested SUBTOTAL and AGGREGATE |
    /// |---------|-------------|--------|-------------------------------|
    /// | 0       |             |        | yes                           |
    /// | 1       | yes         |        | yes                           |
    /// | 2       |             | yes    | yes                           |
    /// | 3       | yes         | yes    | yes                           |
    /// | 4       |             |        |                               |
    /// | 5       | yes         |        |                               |
    /// | 6       |             | yes    |                               |
    /// | 7       | yes         | yes    |                               |
    pub(crate) fn fn_aggregate(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() < 3 {
            return CalcResult::new_args_number_error(cell);
        }
        let not_a_value =
            |message: &str| CalcResult::new_error(Error::VALUE, cell, message.to_string());
        let function_num = match self.get_number(&args[0], cell) {
            Ok(f) => f.trunc(),
            Err(s) => return s,
        };
        // Omitted, or an empty cell, is 0
        let options = match self.get_number(&args[1], cell) {
            Ok(f) => f.trunc(),
            Err(s) => return s,
        };
        let aggregation = if (1.0..=19.0).contains(&function_num) {
            Aggregation::from_function_num(function_num as i32)
        } else {
            None
        };
        let aggregation = match aggregation {
            Some(aggregation) => aggregation,
            None => return not_a_value("function_num must be between 1 and 19"),
        };
        if !(0.0..=7.0).contains(&options) {
            return not_a_value("options must be between 0 and 7");
        }
        let options = options as i32;
        let skip_hidden = options % 2 == 1;
        let mut rules = Rules {
            // A row that a filter hides is a hidden row
            skip_filtered: skip_hidden,
            skip_hidden,
            skip_errors: matches!(options, 2 | 3 | 6 | 7),
            skip_nested: options < 4,
            other: OtherArguments::Refuse,
        };
        let (references, k) = if aggregation.takes_k() {
            if args.len() != 4 {
                return not_a_value("Expected an array and k");
            }
            // An error in k does not get through: it is #VALUE!
            let k = match self.get_number(&args[3], cell) {
                Ok(k) => k,
                Err(_) => return not_a_value("k must be a number"),
            };
            rules.other = OtherArguments::Array;
            (&args[2..3], k)
        } else {
            (&args[2..], 0.0)
        };
        match self.aggregation_values(references, cell, &rules) {
            Ok(collected) => self.aggregation_result(aggregation, collected, k, cell),
            Err(error) => error,
        }
    }
}
