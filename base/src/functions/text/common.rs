use crate::{
    arithmetic::{array_of_errors, bcast_idx},
    calc_result::CalcResult,
    cast::{array_node_to_string, calc_result_to_array_node, StringOrArray},
    expressions::{
        parser::{ArrayNode, Node},
        token::Error,
        types::CellReferenceIndex,
    },
    formatter::format::{format_number, parse_formatted_number},
    functions::{
        text::util::{lowercase, substitute, text_after, text_before, uppercase_char, Case},
        util::from_wildcard_to_regex,
    },
    model::Model,
    number_format::{number_to_text, to_precision},
};

/// An argument of a text function that works element by element (LEFT, MID,
/// EXACT, FIND, ...): a single scalar value or a 2-D array of values.
/// When any argument is an array (e.g. a SEQUENCE or a multi-cell range) the
/// scalar arguments are broadcast across it and the result is an array.
pub(super) enum TextArg {
    Scalar(ArrayNode),
    Array(Vec<Vec<ArrayNode>>),
    /// An argument that is an error. It is broadcast like any other scalar, so
    /// that next to an array it gives an array of errors. The error is kept
    /// twice: as the element to broadcast and as it was, to be returned whole
    /// when no argument is an array.
    Error(ArrayNode, CalcResult),
}

/// What an array has beyond its end, when it is used next to a longer one.
static MISSING: ArrayNode = ArrayNode::Error(Error::NA);

impl TextArg {
    /// The (rows, columns) shape of this argument.
    pub(super) fn dims(&self) -> (usize, usize) {
        match self {
            TextArg::Scalar(_) | TextArg::Error(..) => (1, 1),
            TextArg::Array(a) => (a.len(), a.first().map(|r| r.len()).unwrap_or(0)),
        }
    }

    /// Returns the element at (`i`, `j`), broadcasting scalars and length-1 dimensions.
    ///
    /// Where the array is too short for that position the element is `#N/A`,
    /// as in Excel. It is an error like any other: if an earlier argument of
    /// the function is an error too, that one comes first.
    pub(super) fn elem(&self, i: usize, j: usize) -> &ArrayNode {
        match self {
            TextArg::Scalar(n) | TextArg::Error(n, _) => n,
            TextArg::Array(a) => bcast_idx(a.len(), i)
                .and_then(|ri| a.get(ri))
                .and_then(|row| bcast_idx(row.len(), j).and_then(|cj| row.get(cj)))
                .unwrap_or(&MISSING),
        }
    }
}

/// Coerces a single array element to a number for the start/length arguments of
/// LEFT/RIGHT/MID. Numeric strings (`"2"`) are coerced as Excel does and other
/// strings and booleans are rejected with `#VALUE!`; empties are treated as 0 and
/// errors propagate.
fn text_num_arg(node: &ArrayNode) -> Result<f64, Error> {
    match node {
        ArrayNode::Number(v) => Ok(*v),
        ArrayNode::Empty => Ok(0.0),
        ArrayNode::Error(e) => Err(e.clone()),
        ArrayNode::String(s) => match s.trim().parse::<f64>() {
            Ok(v) if v.is_finite() => Ok(v),
            _ => Err(Error::VALUE),
        },
        ArrayNode::Boolean(_) => Err(Error::VALUE),
    }
}

/// Computes a single LEFT result from one element of each argument.
fn left_element(text: &ArrayNode, num: &ArrayNode) -> Result<ArrayNode, Error> {
    let s = array_node_to_string(text)?;
    let num = text_num_arg(num)?;
    if num < 0.0 {
        return Err(Error::VALUE);
    }
    let num_chars = num.floor() as usize;
    Ok(ArrayNode::String(s.chars().take(num_chars).collect()))
}

/// Computes a single RIGHT result from one element of each argument.
fn right_element(text: &ArrayNode, num: &ArrayNode) -> Result<ArrayNode, Error> {
    let s = array_node_to_string(text)?;
    let num = text_num_arg(num)?;
    if num < 0.0 {
        return Err(Error::VALUE);
    }
    let num_chars = num.floor() as usize;
    let skip = s.chars().count().saturating_sub(num_chars);
    Ok(ArrayNode::String(s.chars().skip(skip).collect()))
}

/// Computes a single MID result from one element of each argument.
fn mid_element(
    text: &ArrayNode,
    start: &ArrayNode,
    length: &ArrayNode,
) -> Result<ArrayNode, Error> {
    let s = array_node_to_string(text)?;
    let start = text_num_arg(start)?;
    let length = text_num_arg(length)?;
    if start < 1.0 {
        return Err(Error::VALUE);
    }
    if length < 0.0 {
        return Err(Error::VALUE);
    }
    let start_num = start.floor() as usize;
    let num_chars = length.floor() as usize;
    let mut result = String::new();
    let mut count: usize = 0;
    for (index, ch) in s.chars().enumerate() {
        if count >= num_chars {
            break;
        }
        if index + 1 >= start_num {
            result.push(ch);
            count += 1;
        }
    }
    Ok(ArrayNode::String(result))
}

/// Computes a single LEN result.
fn len_element(text: &ArrayNode) -> Result<ArrayNode, Error> {
    let s = array_node_to_string(text)?;
    Ok(ArrayNode::Number(s.chars().count() as f64))
}

/// UNICODE of a single element: the code point of its first character.
/// An empty text (or an empty cell) is `#VALUE!`.
fn unicode_element(text: &ArrayNode) -> Result<ArrayNode, Error> {
    let s = array_node_to_string(text)?;
    let c = s.chars().next().ok_or(Error::VALUE)?;
    Ok(ArrayNode::Number(c as u32 as f64))
}

/// Computes a single FIND or SEARCH result from one element of each argument.
/// SEARCH is the one that is not case sensitive and understands wildcards.
fn find_element(
    find_text: &ArrayNode,
    within_text: &ArrayNode,
    start_num: Result<f64, Error>,
    is_search: bool,
) -> Result<ArrayNode, Error> {
    let find_text = array_node_to_string(find_text)?;
    let within_text = array_node_to_string(within_text)?;
    let start_num = start_num?.floor();
    if start_num < 1.0 {
        return Err(Error::VALUE);
    }
    let start_num = start_num as usize;
    let length = within_text.chars().count();
    // FIND finds "" right after the end of the text too, as in Excel:
    // FIND("", "abc", 4) is 4 and FIND("", "") is 1. SEARCH does not.
    if !is_search && find_text.is_empty() && start_num == length + 1 {
        return Ok(ArrayNode::Number(start_num as f64));
    }
    if start_num > length {
        return Err(Error::VALUE);
    }
    let position = if is_search {
        // SEARCH is case insensitive
        search(
            &find_text.to_lowercase(),
            &within_text.to_lowercase(),
            start_num,
        )
    } else {
        find(&find_text, &within_text, start_num)
    };
    match position {
        Some(p) => Ok(ArrayNode::Number(p as f64)),
        // Text not found
        None => Err(Error::VALUE),
    }
}

/// Computes a single REPT result from one element of each argument.
fn rept_element(text: &ArrayNode, number_times: Result<f64, Error>) -> Result<ArrayNode, Error> {
    let text = array_node_to_string(text)?;
    let number_times = number_times?.floor();
    // We normally don't follow Excel's sometimes archaic size's restrictions
    // But this might be a security issue
    if number_times < 0.0 || text.len() as f64 * number_times > 32767.0 {
        return Err(Error::VALUE);
    }
    Ok(ArrayNode::String(text.repeat(number_times as usize)))
}

/// Computes a single SUBSTITUTE result from one element of each argument.
/// Without an `instance_num` every instance is replaced.
fn substitute_element(
    text: &ArrayNode,
    old_text: &ArrayNode,
    new_text: &ArrayNode,
    instance_num: Option<Result<f64, Error>>,
) -> Result<ArrayNode, Error> {
    let text = array_node_to_string(text)?;
    let old_text = array_node_to_string(old_text)?;
    let new_text = array_node_to_string(new_text)?;
    let instance_num = match instance_num {
        Some(n) => {
            let n = n?.floor();
            if n < 1.0 {
                return Err(Error::VALUE);
            }
            Some(n.min(i32::MAX as f64) as i32)
        }
        None => None,
    };
    if old_text.is_empty() {
        return Ok(ArrayNode::String(text));
    }
    Ok(ArrayNode::String(match instance_num {
        Some(n) => substitute(&text, &old_text, &new_text, n),
        None => text.replace(&old_text, &new_text),
    }))
}

/// Computes a single EXACT result from one element of each argument.
fn exact_element(text1: &ArrayNode, text2: &ArrayNode) -> Result<ArrayNode, Error> {
    if let (ArrayNode::Number(number1), ArrayNode::Number(number2)) = (text1, text2) {
        // In Excel two numbers are the same if they are the same up to 15 digits.
        return Ok(ArrayNode::Boolean(
            to_precision(*number1, 15) == to_precision(*number2, 15),
        ));
    }
    let string1 = array_node_to_string(text1)?;
    let string2 = array_node_to_string(text2)?;
    Ok(ArrayNode::Boolean(string1 == string2))
}

/// Broadcasts `compute` over the (possibly array) `operands`. When every operand
/// is a scalar the result is a single value; otherwise it is an array whose shape
/// is the element-wise maximum of the operand shapes.
pub(super) fn broadcast_text(
    cell: CellReferenceIndex,
    operands: &[&TextArg],
    compute: impl Fn(usize, usize) -> Result<ArrayNode, Error>,
) -> CalcResult {
    let mut rows = 1;
    let mut cols = 1;
    for operand in operands {
        let (r, c) = operand.dims();
        rows = rows.max(r);
        cols = cols.max(c);
    }

    // All scalars: return a single value.
    if rows <= 1 && cols <= 1 {
        // An argument that is an error is the result, as it came.
        for operand in operands {
            if let TextArg::Error(_, error) = operand {
                return error.clone();
            }
        }
        return match compute(0, 0) {
            Ok(ArrayNode::String(s)) => CalcResult::String(s),
            Ok(ArrayNode::Number(n)) => CalcResult::Number(n),
            Ok(ArrayNode::Boolean(b)) => CalcResult::Boolean(b),
            Ok(ArrayNode::Empty) => CalcResult::String(String::new()),
            Ok(ArrayNode::Error(e)) | Err(e) => CalcResult::new_error(e, cell, String::new()),
        };
    }

    let mut result = Vec::with_capacity(rows);
    for i in 0..rows {
        let mut data_row = Vec::with_capacity(cols);
        for j in 0..cols {
            data_row.push(compute(i, j).unwrap_or_else(ArrayNode::Error));
        }
        result.push(data_row);
    }
    CalcResult::Array(result)
}

/// Finds the first instance of 'search_for' in text starting at char index start
fn find(search_for: &str, text: &str, start: usize) -> Option<i32> {
    let ch = text.chars();
    let mut byte_index = 0;
    for (char_index, c) in ch.enumerate() {
        if char_index + 1 >= start && text[byte_index..].starts_with(search_for) {
            return Some((char_index + 1) as i32);
        }
        byte_index += c.len_utf8();
    }
    None
}

/// You can use the wildcard characters — the question mark (?) and asterisk (*) — in the find_text argument.
/// * A question mark matches any single character.
/// * An asterisk matches any sequence of characters.
/// * If you want to find an actual question mark or asterisk, type a tilde (~) before the character.
fn search(search_for: &str, text: &str, start: usize) -> Option<i32> {
    let re = match from_wildcard_to_regex(search_for, false) {
        Ok(r) => r,
        Err(_) => return None,
    };

    let ch = text.chars();
    let mut byte_index = 0;
    for (char_index, c) in ch.enumerate() {
        if char_index + 1 >= start {
            {
                let m = re.find(&text[byte_index..])?;
                return Some((text[0..(m.start() + byte_index)].chars().count() as i32) + 1);
            }
        }
        byte_index += c.len_utf8();
    }
    None
}

/// Numbers join the concatenation as Excel formats them (`number_to_text`),
/// not with Rust's `{}` formatting (CONCAT, TEXTJOIN #1665).
fn array_node_into_calc_result(node: ArrayNode, cell: CellReferenceIndex) -> CalcResult {
    match node {
        ArrayNode::Number(n) => CalcResult::Number(n),
        ArrayNode::String(s) => CalcResult::String(s),
        ArrayNode::Boolean(b) => CalcResult::Boolean(b),
        ArrayNode::Empty => CalcResult::EmptyCell,
        ArrayNode::Error(e) => CalcResult::new_error(e, cell, "Array error".into()),
    }
}

fn concat_number(result: String, value: f64) -> String {
    result + &number_to_text(value)
}

impl<'a> Model<'a> {
    pub(crate) fn fn_concat(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        let mut result = "".to_string();
        for arg in args {
            match self.evaluate_node_in_context(arg, cell) {
                CalcResult::String(value) => result = format!("{result}{value}"),
                CalcResult::Number(value) => {
                    result = concat_number(result, value);
                }
                CalcResult::EmptyCell | CalcResult::EmptyArg => {}
                CalcResult::Boolean(value) => {
                    if value {
                        result = format!("{result}TRUE");
                    } else {
                        result = format!("{result}FALSE");
                    }
                }
                error @ CalcResult::Error { .. } => return error,
                CalcResult::Range { left, right } => {
                    if left.sheet != right.sheet {
                        return CalcResult::new_error(
                            Error::VALUE,
                            cell,
                            "Ranges are in different sheets".to_string(),
                        );
                    }
                    for row in left.row..(right.row + 1) {
                        for column in left.column..(right.column + 1) {
                            match self.evaluate_cell(CellReferenceIndex {
                                sheet: left.sheet,
                                row,
                                column,
                            }) {
                                CalcResult::String(value) => {
                                    result = format!("{result}{value}");
                                }
                                CalcResult::Number(value) => result = concat_number(result, value),
                                CalcResult::Boolean(value) => {
                                    if value {
                                        result = format!("{result}TRUE");
                                    } else {
                                        result = format!("{result}FALSE");
                                    }
                                }
                                error @ CalcResult::Error { .. } => return error,
                                CalcResult::EmptyCell | CalcResult::EmptyArg => {}
                                CalcResult::Range { .. } => {}
                                CalcResult::Array(_)
                                | CalcResult::Lambda(_)
                                | CalcResult::Union(_) => {
                                    return CalcResult::Error {
                                        error: Error::NIMPL,
                                        origin: cell,
                                        message: "Arrays not supported yet".to_string(),
                                    }
                                }
                            }
                        }
                    }
                }
                // An inline array or a spilled result, e.g. CONCAT(CHAR(A1:A5)).
                // Elements are concatenated row by row, like a range.
                CalcResult::Array(array) => {
                    for row in array {
                        for node in row {
                            match node {
                                ArrayNode::String(value) => result.push_str(&value),
                                ArrayNode::Number(value) => result = concat_number(result, value),
                                ArrayNode::Boolean(value) => {
                                    result.push_str(if value { "TRUE" } else { "FALSE" })
                                }
                                ArrayNode::Empty => {}
                                ArrayNode::Error(error) => {
                                    return CalcResult::new_error(error, cell, String::new())
                                }
                            }
                        }
                    }
                }
                CalcResult::Lambda(_) | CalcResult::Union(_) => {
                    return CalcResult::Error {
                        error: Error::NIMPL,
                        origin: cell,
                        message: "Lambdas not supported".to_string(),
                    }
                }
            };
        }
        CalcResult::String(result)
    }
    /// Translates locale-specific `TEXT` format codes (decimal/group separators,
    /// `Standard` for `General`, and localized date tokens) into the en-US form
    /// expected by [`format_number`], leaving quoted literals, escapes, and
    /// bracketed tokens untouched.
    fn localize_text_format_code(
        format_code: &str,
        locale: &crate::locale::Locale,
        language_code: &str,
    ) -> String {
        let decimal = locale.numbers.symbols.decimal.chars().next();
        let group = locale.numbers.symbols.group.chars().next();
        let lang = language_code
            .split(['-', '_'])
            .next()
            .unwrap_or(language_code)
            .to_ascii_lowercase();

        let is_en_num = decimal == Some('.') && group == Some(',');
        if lang == "en" && is_en_num {
            return format_code.to_string();
        }

        let is_std_general = |section: &str| -> bool {
            let trimmed = section.trim();
            matches!(lang.as_str(), "fr" | "de" | "it") && trimmed.eq_ignore_ascii_case("standard")
        };

        let translate_date_char = |c: char| -> char {
            match (lang.as_str(), c) {
                ("fr", 'j' | 'J') => 'd',
                ("fr", 'a' | 'A') => 'y',
                ("de", 't' | 'T') => 'd',
                ("de", 'j' | 'J') => 'y',
                ("it", 'g' | 'G') => 'd',
                ("it", 'a' | 'A') => 'y',
                ("es", 'a' | 'A') => 'y',
                _ => c,
            }
        };

        let mut sections = Vec::new();
        for section in split_format_sections(format_code) {
            if is_std_general(&section) {
                sections.push("General".to_string());
                continue;
            }
            let has_numeric_placeholder = has_unquoted_numeric_placeholder(&section);
            let chars: Vec<char> = section.chars().collect();
            let mut out = String::with_capacity(section.len());
            let mut i = 0;
            let mut in_quotes = false;
            let mut in_brackets = false;
            while i < chars.len() {
                let c = chars[i];
                if in_quotes {
                    out.push(c);
                    if c == '"' {
                        in_quotes = false;
                    }
                    i += 1;
                    continue;
                }
                if in_brackets {
                    out.push(c);
                    if c == ']' {
                        in_brackets = false;
                    }
                    i += 1;
                    continue;
                }
                if c == '\\' {
                    out.push(c);
                    if i + 1 < chars.len() {
                        out.push(chars[i + 1]);
                        i += 2;
                    } else {
                        i += 1;
                    }
                    continue;
                }
                if c == '"' {
                    in_quotes = true;
                    out.push(c);
                    i += 1;
                    continue;
                }
                if c == '[' {
                    in_brackets = true;
                    out.push(c);
                    i += 1;
                    continue;
                }
                // Preserve AM/PM and A/P tokens verbatim.
                if i + 5 <= chars.len() {
                    let tail: String = chars[i..i + 5].iter().collect();
                    if tail.eq_ignore_ascii_case("am/pm") {
                        out.push_str(&tail);
                        i += 5;
                        continue;
                    }
                }
                if i + 3 <= chars.len() {
                    let tail: String = chars[i..i + 3].iter().collect();
                    if tail.eq_ignore_ascii_case("a/p") {
                        out.push_str(&tail);
                        i += 3;
                        continue;
                    }
                }
                // Preserve English "General" verbatim inside mixed sections.
                if i + 7 <= chars.len() {
                    let tail: String = chars[i..i + 7].iter().collect();
                    if tail.eq_ignore_ascii_case("general") {
                        out.push_str(&tail);
                        i += 7;
                        continue;
                    }
                }
                if has_numeric_placeholder {
                    if !is_en_num && Some(c) == decimal {
                        out.push('.');
                        i += 1;
                        continue;
                    }
                    let is_group_char = !is_en_num
                        && (Some(c) == group
                            || (group == Some('\u{00a0}') || group == Some('\u{202f}'))
                                && c == ' ');
                    if is_group_char {
                        let next_is_num =
                            i + 1 < chars.len() && matches!(chars[i + 1], '0' | '#' | '?');
                        let prev_is_num = i > 0 && matches!(chars[i - 1], '0' | '#' | '?');
                        if prev_is_num && next_is_num {
                            out.push(',');
                            i += 1;
                            continue;
                        }
                    }
                }
                out.push(translate_date_char(c));
                i += 1;
            }
            sections.push(out);
        }
        sections.join(";")
    }

    pub(crate) fn fn_text(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        use crate::expressions::parser::ArrayNode;
        if args.len() != 2 {
            return CalcResult::new_args_number_error(cell);
        }
        let value_result = self.evaluate_node_in_context(&args[0], cell);
        // Normalise a range to an array so both broadcast (spill) the same way.
        let value_result = match value_result {
            CalcResult::Range { left, right } => {
                CalcResult::Array(self.evaluate_range(left, right))
            }
            other => other,
        };
        match value_result {
            CalcResult::Array(arr) => {
                let format_code = match self.get_string(&args[1], cell) {
                    Ok(s) => s,
                    // An error in every element; the ones that already are
                    // an error keep theirs.
                    Err(e) => {
                        return array_of_errors(&arr, e, |node| match node {
                            ArrayNode::Error(error) => Some(error.clone()),
                            _ => None,
                        })
                    }
                };
                let locale = self.locale;
                let format_code =
                    Self::localize_text_format_code(&format_code, locale, &self.language.code);
                let date_system = self.date_system();
                let mut output = Vec::with_capacity(arr.len());
                for row in arr {
                    let mut data_row = Vec::with_capacity(row.len());
                    for node in row {
                        let out = match node {
                            ArrayNode::Number(f) => {
                                let d = format_number(f, &format_code, locale, date_system);
                                if d.error.is_some() {
                                    ArrayNode::Error(Error::VALUE)
                                } else {
                                    ArrayNode::String(d.text)
                                }
                            }
                            ArrayNode::Empty => {
                                let d = format_number(0.0, &format_code, locale, date_system);
                                if d.error.is_some() {
                                    ArrayNode::Error(Error::VALUE)
                                } else {
                                    ArrayNode::String(d.text)
                                }
                            }
                            ArrayNode::Boolean(b) => ArrayNode::Boolean(b),
                            ArrayNode::String(s) => ArrayNode::String(s),
                            e @ ArrayNode::Error(_) => e,
                        };
                        data_row.push(out);
                    }
                    output.push(data_row);
                }
                CalcResult::Array(output)
            }
            error @ CalcResult::Error { .. } => error,
            other => {
                // The format comes before the value is looked at: an error in
                // it is the result, whatever the value, as for an array
                let format_code = match self.get_string(&args[1], cell) {
                    Ok(s) => s,
                    Err(s) => return s,
                };
                let value = match other {
                    CalcResult::Number(f) => f,
                    CalcResult::String(s) => return CalcResult::String(s),
                    CalcResult::Boolean(b) => return CalcResult::Boolean(b),
                    CalcResult::Range { .. } => {
                        return CalcResult::Error {
                            error: Error::NIMPL,
                            origin: cell,
                            message: "Implicit Intersection not implemented".to_string(),
                        };
                    }
                    CalcResult::EmptyCell | CalcResult::EmptyArg => 0.0,
                    CalcResult::Error { .. }
                    | CalcResult::Array(_)
                    | CalcResult::Lambda(_)
                    | CalcResult::Union(_) => {
                        unreachable!()
                    }
                };
                let format_code =
                    Self::localize_text_format_code(&format_code, self.locale, &self.language.code);
                let d = format_number(value, &format_code, self.locale, self.date_system());
                if d.error.is_some() {
                    return CalcResult::Error {
                        error: Error::VALUE,
                        origin: cell,
                        message: "Invalid format code".to_string(),
                    };
                }
                CalcResult::String(d.text)
            }
        }
    }

    /// FIND(find_text, within_text, [start_num])
    ///  * FIND and FINDB are case sensitive and don't allow wildcard characters.
    ///  * If find_text is "" (empty text), FIND matches the first character in the search string (that is, the character numbered start_num or 1).
    ///  * Find_text cannot contain any wildcard characters.
    ///  * If find_text does not appear in within_text, FIND and FINDB return the #VALUE! error value.
    ///  * If start_num is not greater than zero, FIND and FINDB return the #VALUE! error value.
    ///  * If start_num is greater than the length of within_text, FIND and FINDB return the #VALUE! error value.
    ///    NB: FINDB is not implemented. It is the same as FIND function unless locale is a DBCS (Double Byte Character Set)
    ///  * If any of the arguments is an array it works element by element.
    pub(crate) fn fn_find(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        self.find_or_search(args, cell, false)
    }

    /// Same API as FIND but:
    ///  * Allows wildcards
    ///  * It is case insensitive
    ///    SEARCH(find_text, within_text, [start_num])
    pub(crate) fn fn_search(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        self.find_or_search(args, cell, true)
    }

    fn find_or_search(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
        is_search: bool,
    ) -> CalcResult {
        if args.len() < 2 || args.len() > 3 {
            return CalcResult::new_args_number_error(cell);
        }
        let find_text = match self.text_arg(&args[0], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let within_text = match self.text_arg(&args[1], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let start_num = if args.len() == 3 {
            match self.text_arg(&args[2], cell) {
                Ok(o) => o,
                Err(e) => return e,
            }
        } else {
            TextArg::Scalar(ArrayNode::Number(1.0))
        };
        broadcast_text(cell, &[&find_text, &within_text, &start_num], |i, j| {
            find_element(
                find_text.elem(i, j),
                within_text.elem(i, j),
                self.text_number(start_num.elem(i, j)),
                is_search,
            )
        })
    }

    /// Coerces a single array element to a number the way a number argument
    /// is: booleans are 0 and 1, text has to read as a number, empties are 0
    /// and errors propagate.
    ///
    /// The number is finite. A calculation that overflowed inside the formula
    /// can hand over an infinity or a NaN: they are not positions or counts,
    /// and every comparison with a NaN is false, so no check of a range would
    /// stop one.
    pub(super) fn text_number(&self, node: &ArrayNode) -> Result<f64, Error> {
        let number = match node {
            ArrayNode::Number(v) => *v,
            ArrayNode::Boolean(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            ArrayNode::Empty => 0.0,
            ArrayNode::String(s) => self.cast_number(s).ok_or(Error::VALUE)?,
            ArrayNode::Error(e) => return Err(e.clone()),
        };
        if !number.is_finite() {
            return Err(Error::VALUE);
        }
        Ok(number)
    }

    // LEN, LEFT, RIGHT, MID, LOWER, UPPER, TRIM
    pub(crate) fn fn_len(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 1 {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.text_arg(&args[0], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        broadcast_text(cell, &[&text], |i, j| len_element(text.elem(i, j)))
    }

    pub(crate) fn fn_trim(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        // Excel TRIM operates on the ASCII space (0x20) only: it removes
        // leading and trailing spaces and collapses each internal run of two
        // or more spaces to a single space. It must NOT touch tab (0x09),
        // non-breaking space (0xA0), or any other Unicode whitespace, so we
        // deliberately split on ' ' rather than using `str::trim`.
        self.apply_text_unary(args, cell, |s| {
            s.split(' ')
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
    }

    pub(crate) fn fn_lower(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        self.apply_text_unary(args, cell, lowercase)
    }

    /// Applies a single-argument string transform element-wise.
    /// A scalar argument yields a single String; a range or array argument yields
    /// an array (which spills, or is consumed element-wise in array contexts such
    /// as SUMPRODUCT). Used by text functions like UPPER and LOWER.
    pub(crate) fn apply_text_unary(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
        f: impl Fn(&str) -> String,
    ) -> CalcResult {
        self.try_apply_text_unary(args, cell, |s| Ok(f(s)))
    }

    /// Like [`Model::apply_text_unary`] for transforms that can fail on an
    /// element (e.g. ENCODEURL when the result is too long). A failure is the
    /// error for a scalar argument and an error element in an array.
    pub(crate) fn try_apply_text_unary(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
        f: impl Fn(&str) -> Result<String, Error>,
    ) -> CalcResult {
        if args.len() != 1 {
            return CalcResult::new_args_number_error(cell);
        }
        match self.get_string_or_array(&args[0], cell) {
            Ok(StringOrArray::String(s)) => match f(&s) {
                Ok(s) => CalcResult::String(s),
                Err(error) => CalcResult::new_error(error, cell, String::new()),
            },
            Ok(StringOrArray::Array(arr)) => CalcResult::Array(
                arr.iter()
                    .map(|row| {
                        row.iter()
                            .map(|n| match array_node_to_string(n).and_then(|s| f(&s)) {
                                Ok(s) => ArrayNode::String(s),
                                Err(e) => ArrayNode::Error(e),
                            })
                            .collect()
                    })
                    .collect(),
            ),
            Err(e) => e,
        }
    }

    /// UNICODE(text) — Returns the code point of the first character of text.
    /// Broadcasts element-wise: a range or array argument yields an array of code points.
    pub(crate) fn fn_unicode(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 1 {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.text_arg(&args[0], cell) {
            Ok(t) => t,
            Err(e) => return e,
        };
        broadcast_text(cell, &[&text], |i, j| unicode_element(text.elem(i, j)))
    }

    pub(crate) fn fn_upper(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        self.apply_text_unary(args, cell, |s| s.chars().map(uppercase_char).collect())
    }

    /// Evaluates an argument of a text function into a scalar value or a 2-D array of
    /// values. References to a single cell collapse to a scalar; multi-cell ranges
    /// and array literals/spills become arrays that the result is broadcast over.
    pub(super) fn text_arg(
        &mut self,
        node: &Node,
        cell: CellReferenceIndex,
    ) -> Result<TextArg, CalcResult> {
        match self.evaluate_node_in_context(node, cell) {
            CalcResult::Error {
                error,
                origin,
                message,
            } => Ok(TextArg::Error(
                ArrayNode::Error(error.clone()),
                CalcResult::Error {
                    error,
                    origin,
                    message,
                },
            )),
            CalcResult::Range { left, right } => {
                Ok(TextArg::Array(self.evaluate_range(left, right)))
            }
            CalcResult::Array(a) => Ok(TextArg::Array(a)),
            CalcResult::Lambda(_) => Err(CalcResult::new_error(
                Error::VALUE,
                cell,
                "Expecting a value".to_string(),
            )),
            other => Ok(TextArg::Scalar(calc_result_to_array_node(other))),
        }
    }

    pub(crate) fn fn_left(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() > 2 || args.is_empty() {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.text_arg(&args[0], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let num = if args.len() == 2 {
            match self.text_arg(&args[1], cell) {
                Ok(o) => o,
                Err(e) => return e,
            }
        } else {
            TextArg::Scalar(ArrayNode::Number(1.0))
        };
        broadcast_text(cell, &[&text, &num], |i, j| {
            left_element(text.elem(i, j), num.elem(i, j))
        })
    }

    pub(crate) fn fn_right(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() > 2 || args.is_empty() {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.text_arg(&args[0], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let num = if args.len() == 2 {
            match self.text_arg(&args[1], cell) {
                Ok(o) => o,
                Err(e) => return e,
            }
        } else {
            TextArg::Scalar(ArrayNode::Number(1.0))
        };
        broadcast_text(cell, &[&text, &num], |i, j| {
            right_element(text.elem(i, j), num.elem(i, j))
        })
    }

    pub(crate) fn fn_mid(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 3 {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.text_arg(&args[0], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let start = match self.text_arg(&args[1], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let length = match self.text_arg(&args[2], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        broadcast_text(cell, &[&text, &start, &length], |i, j| {
            mid_element(text.elem(i, j), start.elem(i, j), length.elem(i, j))
        })
    }

    // REPT(text, number_times)
    pub(crate) fn fn_rept(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 2 {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.text_arg(&args[0], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let number_times = match self.text_arg(&args[1], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        broadcast_text(cell, &[&text, &number_times], |i, j| {
            rept_element(text.elem(i, j), self.text_number(number_times.elem(i, j)))
        })
    }

    // TEXTAFTER(text, delimiter, [instance_num], [match_mode], [match_end], [if_not_found])
    pub(crate) fn fn_textafter(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        let arg_count = args.len();
        if !(2..=6).contains(&arg_count) {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.get_string(&args[0], cell) {
            Ok(s) => s,
            Err(error) => return error,
        };
        let delimiter = match self.get_string(&args[1], cell) {
            Ok(s) => s,
            Err(error) => return error,
        };
        let instance_num = if arg_count > 2 {
            match self.get_number(&args[2], cell) {
                Ok(f) => f.floor() as i32,
                Err(s) => return s,
            }
        } else {
            1
        };
        let match_mode = if arg_count > 3 {
            match self.get_number(&args[3], cell) {
                Ok(f) => {
                    if f == 0.0 {
                        Case::Sensitive
                    } else {
                        Case::Insensitive
                    }
                }
                Err(s) => return s,
            }
        } else {
            Case::Sensitive
        };

        let match_end = if arg_count > 4 {
            match self.get_number(&args[4], cell) {
                Ok(f) => f,
                Err(s) => return s,
            }
        } else {
            // disabled by default
            // the delimiter is specified in the formula
            0.0
        };
        if instance_num == 0 {
            return CalcResult::Error {
                error: Error::VALUE,
                origin: cell,
                message: "instance_num must be <> 0".to_string(),
            };
        }
        if delimiter.len() > text.len() {
            // so this is fun(!)
            // if the function was provided with two arguments is a #VALUE!
            // if it had more is a #N/A (irrespective of their values)
            if arg_count > 2 {
                return CalcResult::Error {
                    error: Error::VALUE,
                    origin: cell,
                    message: "The delimiter is longer than the text is trying to match".to_string(),
                };
            } else {
                return CalcResult::Error {
                    error: Error::NA,
                    origin: cell,
                    message: "The delimiter is longer than the text is trying to match".to_string(),
                };
            }
        }
        if match_end != 0.0 && match_end != 1.0 {
            return CalcResult::Error {
                error: Error::VALUE,
                origin: cell,
                message: "argument must be 0 or 1".to_string(),
            };
        };
        if delimiter.is_empty() {
            // An empty delimiter matches immediately: at the start of the text when
            // searching from the front and at the end when searching from the back.
            return if instance_num > 0 {
                CalcResult::String(text)
            } else {
                CalcResult::String("".to_string())
            };
        }
        match text_after(&text, &delimiter, instance_num, match_mode) {
            Some(s) => CalcResult::String(s),
            None => {
                if match_end == 1.0 {
                    if instance_num == 1 {
                        return CalcResult::String("".to_string());
                    } else if instance_num == -1 {
                        return CalcResult::String(text);
                    }
                }
                if arg_count == 6 {
                    // An empty cell is converted to empty string (not 0)
                    match self.evaluate_node_in_context(&args[5], cell) {
                        CalcResult::EmptyCell => CalcResult::String("".to_string()),
                        result => result,
                    }
                } else {
                    CalcResult::Error {
                        error: Error::NA,
                        origin: cell,
                        message: "Value not found".to_string(),
                    }
                }
            }
        }
    }

    pub(crate) fn fn_textbefore(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        let arg_count = args.len();
        if !(2..=6).contains(&arg_count) {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.get_string(&args[0], cell) {
            Ok(s) => s,
            Err(error) => return error,
        };
        let delimiter = match self.get_string(&args[1], cell) {
            Ok(s) => s,
            Err(error) => return error,
        };
        let instance_num = if arg_count > 2 {
            match self.get_number(&args[2], cell) {
                Ok(f) => f.floor() as i32,
                Err(s) => return s,
            }
        } else {
            1
        };
        let match_mode = if arg_count > 3 {
            match self.get_number(&args[3], cell) {
                Ok(f) => {
                    if f == 0.0 {
                        Case::Sensitive
                    } else {
                        Case::Insensitive
                    }
                }
                Err(s) => return s,
            }
        } else {
            Case::Sensitive
        };

        let match_end = if arg_count > 4 {
            match self.get_number(&args[4], cell) {
                Ok(f) => f,
                Err(s) => return s,
            }
        } else {
            // disabled by default
            // the delimiter is specified in the formula
            0.0
        };
        if instance_num == 0 {
            return CalcResult::Error {
                error: Error::VALUE,
                origin: cell,
                message: "instance_num must be <> 0".to_string(),
            };
        }
        if delimiter.len() > text.len() {
            // so this is fun(!)
            // if the function was provided with two arguments is a #VALUE!
            // if it had more is a #N/A (irrespective of their values)
            if arg_count > 2 {
                return CalcResult::Error {
                    error: Error::VALUE,
                    origin: cell,
                    message: "The delimiter is longer than the text is trying to match".to_string(),
                };
            } else {
                return CalcResult::Error {
                    error: Error::NA,
                    origin: cell,
                    message: "The delimiter is longer than the text is trying to match".to_string(),
                };
            }
        }
        if match_end != 0.0 && match_end != 1.0 {
            return CalcResult::Error {
                error: Error::VALUE,
                origin: cell,
                message: "argument must be 0 or 1".to_string(),
            };
        };
        if delimiter.is_empty() {
            // An empty delimiter matches immediately: at the start of the text when
            // searching from the front and at the end when searching from the back.
            return if instance_num > 0 {
                CalcResult::String("".to_string())
            } else {
                CalcResult::String(text)
            };
        }
        match text_before(&text, &delimiter, instance_num, match_mode) {
            Some(s) => CalcResult::String(s),
            None => {
                if match_end == 1.0 {
                    if instance_num == -1 {
                        return CalcResult::String("".to_string());
                    } else if instance_num == 1 {
                        return CalcResult::String(text);
                    }
                }
                if arg_count == 6 {
                    // An empty cell is converted to empty string (not 0)
                    match self.evaluate_node_in_context(&args[5], cell) {
                        CalcResult::EmptyCell => CalcResult::String("".to_string()),
                        result => result,
                    }
                } else {
                    CalcResult::Error {
                        error: Error::NA,
                        origin: cell,
                        message: "Value not found".to_string(),
                    }
                }
            }
        }
    }

    // TEXTJOIN(delimiter, ignore_empty, text1, [text2], …)
    pub(crate) fn fn_textjoin(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if !(3..=254).contains(&args.len()) {
            return CalcResult::new_args_number_error(cell);
        }
        let to_text = |v: CalcResult| -> Result<String, CalcResult> {
            match v {
                CalcResult::String(s) => Ok(s),
                CalcResult::Number(n) => Ok(concat_number(String::new(), n)),
                CalcResult::Boolean(b) => Ok(if b { "TRUE" } else { "FALSE" }.into()),
                CalcResult::EmptyCell | CalcResult::EmptyArg => Ok(String::new()),
                e @ CalcResult::Error { .. } => Err(e),
                _ => Err(CalcResult::new_error(
                    Error::VALUE,
                    cell,
                    "Expected text or values".into(),
                )),
            }
        };
        // The delimiter might be a range or an array: its values are used in
        // turn, row by row, starting again from the first after the last.
        let mut delimiters = Vec::new();
        match self.evaluate_node_in_context(&args[0], cell) {
            CalcResult::Range { left, right } => {
                if left.sheet != right.sheet {
                    return CalcResult::new_error(
                        Error::VALUE,
                        cell,
                        "Ranges are in different sheets".into(),
                    );
                }
                for row in left.row..=right.row {
                    for column in left.column..=right.column {
                        match to_text(self.evaluate_cell(CellReferenceIndex {
                            sheet: left.sheet,
                            row,
                            column,
                        })) {
                            Ok(s) => delimiters.push(s),
                            Err(e) => return e,
                        }
                    }
                }
            }
            CalcResult::Array(rows) => {
                for v in rows.into_iter().flatten() {
                    match to_text(array_node_into_calc_result(v, cell)) {
                        Ok(s) => delimiters.push(s),
                        Err(e) => return e,
                    }
                }
            }
            v => match to_text(v) {
                Ok(s) => delimiters.push(s),
                Err(e) => return e,
            },
        }
        if delimiters.is_empty() {
            delimiters.push(String::new());
        }
        let no_delimiter = delimiters.iter().all(|d| d.is_empty());
        // An omitted ignore_empty is TRUE: =TEXTJOIN("-",,"a",,"b") is "a-b"
        let ignore_empty = if matches!(args[1], Node::EmptyArgKind) {
            true
        } else {
            match self.get_boolean(&args[1], cell) {
                Ok(b) => b,
                Err(e) => return e,
            }
        };
        let mut result = String::new();
        let mut length = 0usize;
        // number of texts joined so far
        let mut count = 0usize;
        let mut append = |v: CalcResult| -> Result<(), CalcResult> {
            let text = to_text(v)?;
            if ignore_empty && text.is_empty() {
                return Ok(());
            }
            let delimiter = if count == 0 {
                ""
            } else {
                delimiters[(count - 1) % delimiters.len()].as_str()
            };
            length += delimiter.chars().count() + text.chars().count();
            if length > 32767 {
                // Excel returns #CALC! here (stored as #VALUE! for old readers)
                return Err(CalcResult::new_error(
                    Error::CALC,
                    cell,
                    "TEXTJOIN result exceeds 32767 characters".into(),
                ));
            }
            result.push_str(delimiter);
            result.push_str(&text);
            count += 1;
            Ok(())
        };
        for arg in &args[2..] {
            match self.evaluate_node_in_context(arg, cell) {
                CalcResult::Range { left, right } => {
                    if left.sheet != right.sheet {
                        return CalcResult::new_error(
                            Error::VALUE,
                            cell,
                            "Ranges are in different sheets".into(),
                        );
                    }
                    let (mut row2, mut col2) = (right.row, right.column);
                    // Clipping is safe only when omitted blanks contribute no delimiters.
                    if ignore_empty || no_delimiter {
                        match self.clip_to_used_area(left.sheet, left.row, left.column, row2, col2)
                        {
                            Ok((r, c)) => {
                                row2 = r;
                                col2 = c;
                            }
                            Err(e) => return CalcResult::new_error(Error::ERROR, cell, e),
                        }
                    }
                    for row in left.row..=row2 {
                        for column in left.column..=col2 {
                            if let Err(e) = append(self.evaluate_cell(CellReferenceIndex {
                                sheet: left.sheet,
                                row,
                                column,
                            })) {
                                return e;
                            }
                        }
                    }
                }
                CalcResult::Array(rows) => {
                    for v in rows.into_iter().flatten() {
                        if let Err(e) = append(array_node_into_calc_result(v, cell)) {
                            return e;
                        }
                    }
                }
                v => {
                    if let Err(e) = append(v) {
                        return e;
                    }
                }
            }
        }
        CalcResult::String(result)
    }

    // SUBSTITUTE(text, old_text, new_text, [instance_num])
    pub(crate) fn fn_substitute(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        let arg_count = args.len();
        if !(3..=4).contains(&arg_count) {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.text_arg(&args[0], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let old_text = match self.text_arg(&args[1], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let new_text = match self.text_arg(&args[2], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        // Without it every instance is replaced
        let instance_num = if arg_count > 3 {
            match self.text_arg(&args[3], cell) {
                Ok(o) => Some(o),
                Err(e) => return e,
            }
        } else {
            None
        };
        let mut operands = vec![&text, &old_text, &new_text];
        if let Some(instance_num) = &instance_num {
            operands.push(instance_num);
        }
        broadcast_text(cell, &operands, |i, j| {
            substitute_element(
                text.elem(i, j),
                old_text.elem(i, j),
                new_text.elem(i, j),
                instance_num.as_ref().map(|n| match n.elem(i, j) {
                    // Excel rejects a boolean instance_num, unlike LEFT, MID or FIND
                    ArrayNode::Boolean(_) => Err(Error::VALUE),
                    node => self.text_number(node),
                }),
            )
        })
    }
    pub(crate) fn fn_concatenate(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        let arg_count = args.len();
        if arg_count == 0 {
            return CalcResult::new_args_number_error(cell);
        }
        let mut text_array = Vec::new();
        for arg in args {
            let text = match self.get_string(arg, cell) {
                Ok(s) => s,
                Err(error) => return error,
            };
            text_array.push(text)
        }
        CalcResult::String(text_array.join(""))
    }

    // EXACT(text1, text2)
    // If any of the arguments is an array it compares element by element.
    pub(crate) fn fn_exact(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 2 {
            return CalcResult::new_args_number_error(cell);
        }
        let text1 = match self.text_arg(&args[0], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        let text2 = match self.text_arg(&args[1], cell) {
            Ok(o) => o,
            Err(e) => return e,
        };
        broadcast_text(cell, &[&text1, &text2], |i, j| {
            exact_element(text1.elem(i, j), text2.elem(i, j))
        })
    }
    // VALUE(text)
    pub(crate) fn fn_value(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 1 {
            return CalcResult::new_args_number_error(cell);
        }
        match self.evaluate_node_in_context(&args[0], cell) {
            CalcResult::String(text) => {
                let currencies = vec!["$", "€"];
                if let Ok((value, _)) =
                    parse_formatted_number(&text, &currencies, self.locale, self.date_system())
                {
                    return CalcResult::Number(value);
                };
                CalcResult::Error {
                    error: Error::VALUE,
                    origin: cell,
                    message: "Invalid number".to_string(),
                }
            }
            CalcResult::Number(f) => CalcResult::Number(f),
            CalcResult::Boolean(_) => CalcResult::Error {
                error: Error::VALUE,
                origin: cell,
                message: "Invalid number".to_string(),
            },
            error @ CalcResult::Error { .. } => error,
            CalcResult::Range { .. } => {
                // TODO Implicit Intersection
                CalcResult::Error {
                    error: Error::VALUE,
                    origin: cell,
                    message: "Invalid number".to_string(),
                }
            }
            CalcResult::EmptyCell | CalcResult::EmptyArg => CalcResult::Number(0.0),
            CalcResult::Array(_) | CalcResult::Lambda(_) | CalcResult::Union(_) => {
                CalcResult::Error {
                    error: Error::NIMPL,
                    origin: cell,
                    message: "Arrays not supported yet".to_string(),
                }
            }
        }
    }

    pub(crate) fn fn_t(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 1 {
            return CalcResult::new_args_number_error(cell);
        }
        // FIXME: Implicit intersection
        let result = self.evaluate_node_in_context(&args[0], cell);
        match result {
            CalcResult::String(_) => result,
            error @ CalcResult::Error { .. } => error,
            _ => CalcResult::String("".to_string()),
        }
    }

    // VALUETOTEXT(value)
    pub(crate) fn fn_valuetotext(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 1 {
            return CalcResult::new_args_number_error(cell);
        }
        let text = match self.get_string(&args[0], cell) {
            Ok(s) => s,
            Err(error) => match error {
                CalcResult::Error { error, .. } => error.to_string(),
                _ => "".to_string(),
            },
        };
        CalcResult::String(text)
    }
}

fn split_format_sections(format_code: &str) -> Vec<String> {
    let mut sections = Vec::new();
    let mut current = String::new();
    let mut chars = format_code.chars().peekable();
    let mut in_quotes = false;
    let mut in_brackets = false;
    while let Some(c) = chars.next() {
        if in_quotes {
            current.push(c);
            if c == '"' {
                in_quotes = false;
            }
        } else if in_brackets {
            current.push(c);
            if c == ']' {
                in_brackets = false;
            }
        } else if c == '\\' {
            current.push(c);
            if let Some(next) = chars.next() {
                current.push(next);
            }
        } else if c == '"' {
            in_quotes = true;
            current.push(c);
        } else if c == '[' {
            in_brackets = true;
            current.push(c);
        } else if c == ';' {
            sections.push(std::mem::take(&mut current));
        } else {
            current.push(c);
        }
    }
    sections.push(current);
    sections
}

fn has_unquoted_numeric_placeholder(section: &str) -> bool {
    let mut chars = section.chars().peekable();
    let mut in_quotes = false;
    let mut in_brackets = false;
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                in_quotes = false;
            }
        } else if in_brackets {
            if c == ']' {
                in_brackets = false;
            }
        } else if c == '\\' {
            chars.next();
        } else if c == '"' {
            in_quotes = true;
        } else if c == '[' {
            in_brackets = true;
        } else if matches!(c, '0' | '#' | '?') {
            return true;
        }
    }
    false
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests_text_locale {
    use crate::model::Model;

    #[test]
    fn test_text_locale_format_codes_issue_1813() {
        // French
        let mut fr = Model::new_empty("model", "fr", "UTC", "fr").unwrap();
        fr._set("A1", r#"=TEXTE(1234,5;"0,00")"#);
        fr._set("A2", r#"=TEXTE(DATE(2026;11;26);"jj/mm/aaaa")"#);
        fr._set("A3", r#"=TEXTE(1234,5;"Standard")"#);
        fr.evaluate();
        assert_eq!(fr._get_text("A1"), "1234,50");
        assert_eq!(fr._get_text("A2"), "26/11/2026");
        assert_eq!(fr._get_text("A3"), "1234,5");

        // German
        let mut de = Model::new_empty("model", "de", "UTC", "de").unwrap();
        de._set("A1", r##"=TEXT(1234,5;"#.##0,00")"##);
        de._set("A2", r#"=TEXT(DATUM(2026;11;26);"TT.MM.JJJJ")"#);
        de.evaluate();
        assert_eq!(de._get_text("A1"), "1.234,50");
        assert_eq!(de._get_text("A2"), "26.11.2026");

        // Italian
        let mut it = Model::new_empty("model", "it", "UTC", "it").unwrap();
        it._set("A1", r#"=TESTO(DATA(2026;11;26);"gg/mm/aaaa")"#);
        it.evaluate();
        assert_eq!(it._get_text("A1"), "26/11/2026");

        // English regression
        let mut en = Model::new_empty("model", "en", "UTC", "en").unwrap();
        en._set("A1", r##"=TEXT(1234.5,"#,##0.00")"##);
        en.evaluate();
        assert_eq!(en._get_text("A1"), "1,234.50");
    }
}
