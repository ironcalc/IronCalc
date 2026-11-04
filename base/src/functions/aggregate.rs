use crate::{
    calc_result::CalcResult,
    expressions::{
        parser::{ArrayNode, Node},
        token::Error,
        types::CellReferenceIndex,
    },
    functions::Function,
    model::Model,
};

impl Model<'_> {
    fn aggregate_nested(&self, at: CellReferenceIndex) -> bool {
        let Some(f) = self.workbook.worksheets[at.sheet as usize]
            .cell(at.row, at.column)
            .and_then(|c| c.get_formula())
        else {
            return false;
        };
        matches!(
            self.parsed_formulas[at.sheet as usize][f as usize]
                .0
                .as_ref(),
            Node::FunctionKind {
                kind: Function::Subtotal | Function::Aggregate,
                ..
            }
        )
    }

    pub(crate) fn fn_aggregate(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        let invalid =
            || CalcResult::new_error(Error::VALUE, cell, "Invalid AGGREGATE arguments".into());
        if args.len() < 3 || args.len() > 255 {
            return invalid();
        }
        let function = match self.get_number(&args[0], cell) {
            Ok(n) => n.trunc() as i32,
            Err(e) => return e,
        };
        let option = match self.get_number(&args[1], cell) {
            Ok(n) => n.trunc() as i32,
            Err(e) => return e,
        };
        if !(1..=19).contains(&function) || !(0..=7).contains(&option) {
            return invalid();
        }
        if function >= 14 && args.len() != 4 {
            return invalid();
        }
        let skip_hidden = option % 2 == 1;
        let skip_error = matches!(option, 2 | 3 | 6 | 7);
        let skip_nested = option < 4;
        let mut numbers = Vec::new();
        let mut counta = 0;
        let mut add = |v: CalcResult| -> Result<(), CalcResult> {
            match v {
                CalcResult::Number(n) => {
                    numbers.push(n);
                    counta += 1;
                }
                CalcResult::EmptyCell | CalcResult::EmptyArg => {}
                CalcResult::Error { .. } if skip_error => {}
                e @ CalcResult::Error { .. } if function != 2 && function != 3 => return Err(e),
                _ => counta += 1,
            }
            Ok(())
        };
        let end = if function >= 14 { 3 } else { args.len() };
        for arg in &args[2..end] {
            match self.evaluate_node_with_reference(arg, cell) {
                CalcResult::Range { left, right } => {
                    if left.sheet != right.sheet {
                        return invalid();
                    }
                    let (r2, c2) = match self.clip_to_used_area(
                        left.sheet,
                        left.row,
                        left.column,
                        right.row,
                        right.column,
                    ) {
                        Ok(v) => v,
                        Err(_) => return invalid(),
                    };
                    for row in left.row..=r2 {
                        if skip_hidden && self.is_row_hidden(left.sheet, row).unwrap_or(false) {
                            continue;
                        }
                        for column in left.column..=c2 {
                            let at = CellReferenceIndex {
                                sheet: left.sheet,
                                row,
                                column,
                            };
                            if skip_nested && self.aggregate_nested(at) {
                                continue;
                            }
                            if let Err(e) = add(self.evaluate_cell(at)) {
                                return e;
                            }
                        }
                    }
                }
                CalcResult::Array(rows) => {
                    for v in rows.into_iter().flatten() {
                        let v = match v {
                            ArrayNode::Number(n) => CalcResult::Number(n),
                            ArrayNode::String(s) => CalcResult::String(s),
                            ArrayNode::Boolean(b) => CalcResult::Boolean(b),
                            ArrayNode::Empty => CalcResult::EmptyCell,
                            ArrayNode::Error(e) => {
                                CalcResult::new_error(e, cell, "Array error".into())
                            }
                        };
                        if let Err(e) = add(v) {
                            return e;
                        }
                    }
                }
                v => {
                    if let Err(e) = add(v) {
                        return e;
                    }
                }
            }
        }
        let n = numbers.len();
        let sum: f64 = numbers.iter().sum();
        let div0 = || CalcResult::new_error(Error::DIV, cell, "Not enough numbers".into());
        let num = || CalcResult::new_error(Error::NUM, cell, "Invalid rank or empty array".into());
        let result = match function {
            1 => {
                if n == 0 {
                    return div0();
                }
                sum / n as f64
            }
            2 => n as f64,
            3 => counta as f64,
            4 => numbers.iter().copied().reduce(f64::max).unwrap_or(0.0),
            5 => numbers.iter().copied().reduce(f64::min).unwrap_or(0.0),
            6 => {
                if n == 0 {
                    0.0
                } else {
                    numbers.iter().product()
                }
            }
            7 | 8 | 10 | 11 => {
                let sample = function == 7 || function == 10;
                if n < if sample { 2 } else { 1 } {
                    return div0();
                }
                let mean = sum / n as f64;
                let variance = numbers.iter().map(|x| (x - mean).powi(2)).sum::<f64>()
                    / (n - usize::from(sample)) as f64;
                if function == 7 || function == 8 {
                    variance.sqrt()
                } else {
                    variance
                }
            }
            9 => sum,
            12..=19 => {
                numbers.sort_by(f64::total_cmp);
                if n == 0 {
                    return num();
                }
                match function {
                    12 => {
                        if n % 2 == 1 {
                            numbers[n / 2]
                        } else {
                            (numbers[n / 2 - 1] + numbers[n / 2]) / 2.0
                        }
                    }
                    13 => {
                        let mut best = (0, 0.0);
                        let mut run = 0;
                        for (i, x) in numbers.iter().enumerate() {
                            if i == 0 || *x != numbers[i - 1] {
                                run = 1;
                            } else {
                                run += 1;
                            }
                            if run > best.0 {
                                best = (run, *x);
                            }
                        }
                        if best.0 < 2 {
                            return CalcResult::new_error(Error::NA, cell, "No mode".into());
                        }
                        best.1
                    }
                    14 | 15 => {
                        let k = match self.get_number(&args[3], cell) {
                            Ok(k) => k.trunc(),
                            Err(e) => return e,
                        };
                        if k < 1.0 || k > n as f64 {
                            return num();
                        }
                        numbers[if function == 14 {
                            n - k as usize
                        } else {
                            k as usize - 1
                        }]
                    }
                    _ => {
                        let k = match self.get_number(&args[3], cell) {
                            Ok(k) => k,
                            Err(e) => return e,
                        };
                        let array = Node::ArrayKind(vec![numbers
                            .into_iter()
                            .map(ArrayNode::Number)
                            .collect()]);
                        let args = [array, Node::NumberKind(k)];
                        return match function {
                            16 => self.fn_percentile_inc(&args, cell),
                            17 => self.fn_quartile_inc(&args, cell),
                            18 => self.fn_percentile_exc(&args, cell),
                            _ => self.fn_quartile_exc(&args, cell),
                        };
                    }
                }
            }
            _ => return invalid(),
        };
        if result.is_finite() {
            CalcResult::Number(result)
        } else {
            num()
        }
    }
}
