/*!
# GRAMMAR

Operators are listed from the one that binds least (`expr`) to the one that
binds most (`primary`). All binary operators are left associative, `^`
included: `2^3^2` is `(2^3)^2`.

<pre class="rust">
opComp   => '=' | '<' | '>' | '<=' | '>=' | '<>'
opTerm   => '+' | '-'
opFactor => '*' | '/'
unaryOp  => '-' | '+'

formula   => expr (sep expr)* EOF
expr      => concat (opComp concat)*
concat    => term ('&' term)*
term      => factor (opTerm factor)*
factor    => prod (opFactor prod)*
prod      => power ('^' power)*
power     => (unaryOp)* intersect '%'*
intersect => range (' ' range)*
range     => implicit (':' primary)?
implicit  => '@' primary | primary '#' | primary
primary   => '(' expr (sep expr)* ')'
          => number
          => string
          => bool
          => bool '(' f_args ')'
          => error
          => reference
          => range_ref
          => structured_ref
          => LAMBDA '(' l_params expr ')' ('(' f_args ')')?
          => function '(' f_args ')'
          => name
          => sheet '!' name ('(' f_args ')')?
          => '{' a_row (row_sep a_row)* '}'

f_args   => ε | arg (sep arg)*
arg      => ε | expr
l_params => (l_param sep)*
l_param  => name | '[' name ']'
a_row    => a_value (sep a_value)*
a_value  => number | '-' number | string | bool | error
</pre>

Notes:

* `sep` is the argument separator of the locale: `,` when the decimal
  separator is `.`, `;` otherwise. `row_sep` separates the rows of an array:
  `;`, or `\` when the argument separator is `;`.
* `sep` between expressions at the top level of a formula or inside
  parentheses is the union operator: `=(A1:A5,C1:C5)`.
* `' '` in `intersect` is the intersection operator. A space is that operator
  only when what is on its left is a reference and what follows can start
  another one (see `parse_intersection`). Anywhere else it is whitespace.
* `unaryOp` binds tighter than `^`: `-2^2` is `4`. A `+` sign is
  dropped, every `-` is kept.
* An empty `arg` is an omitted argument (`Node::EmptyArgKind`):
  `TEXTJOIN("-",,"a")`. `f()` has no arguments at all.
* All `l_params` must be names. LAMBDA needs at least its body.
* An array element is parsed as an `expr` and then rejected unless it is one
  of the literals of `a_value`.
* `name` is, in this order, a parameter of the named function being parsed,
  a defined name, a table name, or else a named variable (`#NAME?` if it is
  never bound).
* `function` is a built-in function of the language; any other name followed
  by `(` is a call of a named function.
* Some prefixes found in xlsx files are understood: `_xlfn.`,
  `_xlfn._xlws.`, `_xlpm.` (LAMBDA parameter), `_xludf.` (user-defined
  function), `_xlfn.SINGLE(x)` (`@x`) and `_xlfn.ANCHORARRAY(x)` (`x#`).
*/

use std::collections::HashMap;

use crate::functions::Function;
use crate::language::get_default_language;
use crate::language::get_language;
use crate::language::Language;
use crate::locale::get_default_locale;
use crate::locale::get_locale;
use crate::locale::Locale;
use crate::types::{InvalidFormula, StoredFormula, Table};

use self::stringify::{visit_free_names, NameUse};
use super::lexer;
use super::token;
use super::token::OpUnary;
use super::token::TableReference;
use super::token::TokenType;
use super::types::*;
use super::utils::{is_valid_column, number_to_column};

use token::OpCompare;

pub(crate) mod displace;
mod lambda;
pub mod move_formula;
pub mod static_analysis;
pub mod stringify;

#[cfg(test)]
mod tests;

/// True for a node that can stand for a reference: what the space
/// (intersection) operator takes on its left.
fn is_reference_node(node: &Node) -> bool {
    match node {
        Node::ReferenceKind { .. }
        | Node::RangeKind { .. }
        | Node::OpRangeKind { .. }
        | Node::OpIntersectKind { .. }
        | Node::OpUnionKind(_)
        | Node::DefinedNameKind { .. }
        | Node::TableNameKind(_)
        | Node::NamedVariableKind { .. }
        | Node::SpillRangeOperator { .. }
        // what is left of a reference whose cells were deleted
        | Node::WrongReferenceKind { .. }
        | Node::WrongRangeKind { .. }
        | Node::ErrorKind(token::Error::REF) => true,
        Node::FunctionKind { kind, .. } => {
            kind.returns_reference() || matches!(kind, Function::Index)
        }
        _ => false,
    }
}

/// True if an operand of the intersection operator has to be written in
/// parentheses to be read back as it is. `(A1 B1) C1` is written `A1 B1 C1`,
/// but `A1 (B1 C1)` keeps its parentheses, and so does anything that is not
/// plainly a reference.
pub(crate) fn intersection_operand_needs_parentheses(node: &Node, is_right: bool) -> bool {
    match node {
        Node::ReferenceKind { .. }
        | Node::RangeKind { .. }
        | Node::WrongReferenceKind { .. }
        | Node::WrongRangeKind { .. }
        | Node::OpRangeKind { .. }
        | Node::DefinedNameKind { .. }
        | Node::TableNameKind(_)
        | Node::NamedVariableKind { .. }
        | Node::FunctionKind { .. }
        | Node::NamedFunctionKind { .. }
        | Node::ErrorKind(_)
        // a union is always written in its own parentheses
        | Node::OpUnionKind(_) => false,
        Node::OpIntersectKind { .. } => is_right,
        _ => true,
    }
}

/// True if an end of the range operator has to be written in parentheses:
/// `(A1 B1):C1` is not `A1 B1:C1`.
pub(crate) fn range_operand_needs_parentheses(node: &Node) -> bool {
    matches!(node, Node::OpIntersectKind { .. })
}

/// The text of the range operator between two ends that are already written.
///
/// If the range starts at a cell of a sheet, a sheet of the right end that is
/// named like a column needs quotes: `TBA!$D$10:'TBA'!D10`.
pub(crate) fn join_range_ends(left: &Node, start: &str, end: &str) -> String {
    let starts_in_sheet = matches!(
        left,
        Node::ReferenceKind {
            sheet_name: Some(_),
            ..
        } | Node::RangeKind {
            sheet_name: Some(_),
            ..
        }
    );
    match end.split_once('!') {
        Some((sheet, reference))
            if starts_in_sheet
                && sheet.chars().all(|c| c.is_ascii_alphabetic())
                && is_valid_column(&sheet.to_ascii_uppercase()) =>
        {
            format!("{start}:'{sheet}'!{reference}")
        }
        _ => format!("{start}:{end}"),
    }
}

/// Comparisons, concatenation and arithmetic are left-associative, `^`
/// included. Keep lower-precedence operands and equally binding right operands
/// grouped in both formula writers.
fn comparison_or_arithmetic_operand_needs_parentheses(
    parent: &Node,
    operand: &Node,
    is_right: bool,
) -> bool {
    use Node::*;
    let precedence = |node: &Node| match node {
        CompareKind { .. } => Some(0),
        OpConcatenateKind { .. } => Some(1),
        OpSumKind { .. } => Some(2),
        OpProductKind { .. } => Some(3),
        OpPowerKind { .. } => Some(4),
        _ => None,
    };
    match (precedence(parent), precedence(operand)) {
        (Some(parent), Some(operand)) => operand < parent || (is_right && operand == parent),
        _ => false,
    }
}

/// Postfix percent binds more tightly than the binary value operators.
fn percentage_operand_needs_parentheses(node: &Node) -> bool {
    matches!(
        node,
        Node::CompareKind { .. }
            | Node::OpConcatenateKind { .. }
            | Node::OpSumKind { .. }
            | Node::OpProductKind { .. }
            | Node::OpPowerKind { .. }
    )
}

/// Adds an area to a union. The areas of a union in it are added one by one:
/// `((A1,B1),C1)` is the union of three areas.
fn push_area(areas: &mut Vec<Node>, node: Node) {
    match node {
        Node::OpUnionKind(inner) => areas.extend(inner),
        node => areas.push(node),
    }
}

pub(crate) fn parse_range(formula: &str) -> Result<(i32, i32, i32, i32), String> {
    let mut lexer = lexer::Lexer::new(
        formula,
        lexer::LexerMode::A1,
        #[allow(clippy::expect_used)]
        get_locale("en").expect(""),
        #[allow(clippy::expect_used)]
        get_language("en").expect(""),
    );
    if let TokenType::Range {
        left,
        right,
        sheet: _,
    } = lexer.next_token()
    {
        Ok((left.column, left.row, right.column, right.row))
    } else {
        Err("Not a range".to_string())
    }
}

fn get_table_column_by_name(table_column_name: &str, table: &Table) -> Option<i32> {
    for (index, table_column) in table.columns.iter().enumerate() {
        if table_column.name == table_column_name {
            return Some(index as i32);
        }
    }
    None
}

// DefinedNameS is a tuple with the name of the defined name, the index of the sheet and the formula
pub type DefinedNameS = (String, Option<u32>, String);

pub(crate) struct Reference<'a> {
    sheet_name: &'a Option<String>,
    sheet_index: u32,
    absolute_row: bool,
    absolute_column: bool,
    row: i32,
    column: i32,
}

#[derive(PartialEq, Clone, Debug)]
pub enum ArrayNode {
    Boolean(bool),
    Number(f64),
    String(String),
    Error(token::Error),
    /// An empty (blank) cell from a range reference.
    Empty,
}

#[derive(PartialEq, Clone, Debug)]
pub struct NamedVariable {
    pub(crate) name: String,
    pub(crate) id: Option<u32>,
    pub(crate) is_optional: bool,
}

#[derive(PartialEq, Clone, Debug, serde::Serialize)]
pub enum ExpectedTokens {
    // We know the next token could be a range
    Range,
    // We know the next token could be a function that starts with the given name
    FunctionName(String),
    // We know the next token could be an argument to a function (name, arg index)
    Argument(String, u32),
    Other,
}

/// A formula that could not be parsed. `Parser::parse` returns it inside a
/// [`Node::ParseErrorKind`].
#[derive(PartialEq, Clone, Debug)]
pub struct ParseError {
    pub formula: String,
    pub message: String,
    pub position: usize,
    /// What tokens were expected at this position.
    pub expecting: Vec<ExpectedTokens>,
}

impl From<ParseError> for Node {
    fn from(error: ParseError) -> Node {
        Node::ParseErrorKind(error)
    }
}

/// What the grammar accepts at a cursor position, plus the span the UI should
/// replace when it inserts a completion. Returned by [`Parser::parse_at_cursor`].
#[derive(PartialEq, Clone, Debug, serde::Serialize)]
pub struct CompletionContext {
    /// What the grammar accepts at the cursor.
    pub expecting: Vec<ExpectedTokens>,
    /// The span `[replace_from, cursor)` the UI should replace — e.g. the `F`
    /// in `A1+F`. Equals the cursor when there is nothing to replace (right
    /// after `SUM(`).
    pub replace_from: usize,
}

#[derive(PartialEq, Clone, Debug)]
pub enum Node {
    BooleanKind(bool),
    NumberKind(f64),
    StringKind(String),
    ReferenceKind {
        sheet_name: Option<String>,
        sheet_index: u32,
        absolute_row: bool,
        absolute_column: bool,
        row: i32,
        column: i32,
    },
    RangeKind {
        sheet_name: Option<String>,
        sheet_index: u32,
        absolute_row1: bool,
        absolute_column1: bool,
        row1: i32,
        column1: i32,
        absolute_row2: bool,
        absolute_column2: bool,
        row2: i32,
        column2: i32,
    },
    WrongReferenceKind {
        sheet_name: Option<String>,
        absolute_row: bool,
        absolute_column: bool,
        row: i32,
        column: i32,
    },
    WrongRangeKind {
        sheet_name: Option<String>,
        absolute_row1: bool,
        absolute_column1: bool,
        row1: i32,
        column1: i32,
        absolute_row2: bool,
        absolute_column2: bool,
        row2: i32,
        column2: i32,
    },
    OpRangeKind {
        left: Box<Node>,
        right: Box<Node>,
    },
    /// `A1:C5 B2:D8`, the space operator: the cells both references share
    OpIntersectKind {
        left: Box<Node>,
        right: Box<Node>,
    },
    /// `(A1:A5,C1:C5)`, the comma operator: several references taken as one.
    /// It always has at least two areas, and none of them is a union
    OpUnionKind(Vec<Node>),
    OpConcatenateKind {
        left: Box<Node>,
        right: Box<Node>,
    },
    OpSumKind {
        kind: token::OpSum,
        left: Box<Node>,
        right: Box<Node>,
    },
    OpProductKind {
        kind: token::OpProduct,
        left: Box<Node>,
        right: Box<Node>,
    },
    OpPowerKind {
        left: Box<Node>,
        right: Box<Node>,
    },
    FunctionKind {
        kind: Function,
        args: Vec<Node>,
    },
    // LAMBDA(a,b, SQRT(a*a+b*b))
    LambdaDefKind {
        parameters: Vec<NamedVariable>,
        body: Box<Node>,
    },
    // LAMBDA(a,b, SQRT(a*a+b*b))(3,4)
    LambdaCallKind {
        lambda: Box<Node>,
        args: Vec<Node>,
    },
    NamedFunctionKind {
        id: Option<u32>,
        name: String,
        args: Vec<Node>,
    },
    ArrayKind(Vec<Vec<ArrayNode>>),
    DefinedNameKind {
        name: String,
        /// The sheet the name is local to, `None` for a workbook name
        scope: Option<u32>,
        formula: String,
        /// `Sheet1!Name`: the sheet the name was qualified with, as
        /// (sheet index, sheet name). `None` for a bare `Name`.
        sheet: Option<(u32, String)>,
    },
    TableNameKind(String),
    NamedVariableKind {
        name: String,
        id: Option<u32>,
    },
    ImplicitIntersection {
        automatic: bool,
        child: Box<Node>,
    },
    SpillRangeOperator {
        child: Box<Node>,
    },
    CompareKind {
        kind: OpCompare,
        left: Box<Node>,
        right: Box<Node>,
    },
    UnaryKind {
        kind: OpUnary,
        right: Box<Node>,
    },
    ErrorKind(token::Error),
    /// A formula that could not be parsed. It is stored as the formula of
    /// its cell, evaluates to #ERROR! and is written back as it was typed.
    ParseErrorKind(ParseError),
    EmptyArgKind,
}

/// What the internal parse functions return. `parse` turns the error into a
/// `Node::ParseErrorKind`.
pub(crate) type ParseResult<T> = Result<T, ParseError>;

#[derive(Clone)]
pub struct Parser<'a> {
    lexer: lexer::Lexer<'a>,
    worksheets: Vec<String>,
    defined_names: Vec<DefinedNameS>,
    /// The named functions (name, sheet index it is local to), so that a
    /// reference to one takes the name as it was defined
    named_functions: Vec<(String, Option<u32>)>,
    /// The names that are bound in the formula being parsed: the parameters
    /// of the named function it is the body of. They are variables, even if
    /// there is a defined name or a table called the same.
    bound_names: Vec<String>,
    context: CellReferenceRC,
    tables: HashMap<String, Table>,
    locale: &'a Locale,
    language: &'a Language,
    /// Completion hint for the position currently being parsed. The deepest
    /// frame that hits EOF stamps this onto its error. See `parse_at_cursor`.
    expecting_here: Vec<ExpectedTokens>,
    /// Set while parsing when an identifier turns out to be the last token in
    /// the input (its `peek` is EOF): the user is mid-typing a name there.
    /// Holds `(prefix, start_offset)`. Read by `parse_at_cursor` to offer
    /// function/name completion even when the surrounding parse succeeds (`SU`,
    /// `A1+F`) or fails for an unrelated reason (`IF(VLOOK`). See that method.
    trailing_name: Option<(String, usize)>,
}

pub fn new_parser_english<'a>(
    worksheets: Vec<String>,
    defined_names: Vec<DefinedNameS>,
    tables: HashMap<String, Table>,
) -> Parser<'a> {
    let locale = get_default_locale();
    let language = get_default_language();
    Parser::new(worksheets, defined_names, tables, locale, language)
}

impl<'a> Parser<'a> {
    pub fn new(
        worksheets: Vec<String>,
        defined_names: Vec<DefinedNameS>,
        tables: HashMap<String, Table>,
        locale: &'a Locale,
        language: &'a Language,
    ) -> Parser<'a> {
        let lexer = lexer::Lexer::new("", lexer::LexerMode::A1, locale, language);
        let context = CellReferenceRC {
            sheet: worksheets.first().map_or("", |v| v).to_string(),
            column: 1,
            row: 1,
        };
        Parser {
            lexer,
            worksheets,
            defined_names,
            named_functions: Vec::new(),
            bound_names: Vec::new(),
            context,
            tables,
            locale,
            language,
            expecting_here: vec![ExpectedTokens::Other],
            trailing_name: None,
        }
    }
    pub fn set_lexer_mode(&mut self, mode: lexer::LexerMode) {
        self.lexer.set_lexer_mode(mode)
    }

    pub fn set_locale(&mut self, locale: &'a Locale) {
        self.locale = locale;
        self.lexer.set_locale(locale);
    }

    pub fn set_language(&mut self, language: &'a Language) {
        self.language = language;
        self.lexer.set_language(language);
    }

    pub fn set_worksheets_and_names(
        &mut self,
        worksheets: Vec<String>,
        defined_names: Vec<DefinedNameS>,
    ) {
        self.worksheets = worksheets;
        self.defined_names = defined_names;
    }

    /// Sets the named functions as (name, index of the sheet the function is
    /// local to)
    pub fn set_named_functions(&mut self, named_functions: Vec<(String, Option<u32>)>) {
        self.named_functions = named_functions;
    }

    /// The name of the named function `name` resolves to as seen from
    /// `sheet` (the local one first, then the workbook one), as it was defined
    fn named_function_name(&self, name: &str, sheet: Option<u32>) -> Option<String> {
        let name_lower = name.to_lowercase();
        if let Some(sheet) = sheet {
            if let Some((nf_name, _)) = self
                .named_functions
                .iter()
                .find(|(n, scope)| *scope == Some(sheet) && n.to_lowercase() == name_lower)
            {
                return Some(nf_name.clone());
            }
        }
        self.named_functions
            .iter()
            .find(|(n, scope)| scope.is_none() && n.to_lowercase() == name_lower)
            .map(|(n, _)| n.clone())
    }

    /// The sheet of the cell being parsed, if it exists
    fn context_sheet_index(&self) -> Option<u32> {
        self.get_sheet_index_by_name(&self.context.sheet)
    }

    pub fn parse(&mut self, formula: &str, context: &CellReferenceRC) -> Node {
        self.parse_with_bound_names(formula, context, &[])
    }

    /// Like [`Parser::parse`] for a formula in which the names in `bound` are
    /// already bound: the body of a named function, with its parameters. A
    /// bound name is never taken for a defined name, a table or a named
    /// function.
    pub fn parse_with_bound_names(
        &mut self,
        formula: &str,
        context: &CellReferenceRC,
        bound: &[String],
    ) -> Node {
        self.bound_names = bound.to_vec();
        let result = self.parse_formula(formula, context);
        self.bound_names.clear();
        let mut node = match result {
            Ok(node) => node,
            Err(error) => return error.into(),
        };
        if !self.named_functions.is_empty() {
            // A reference to a named function takes the name as it was
            // defined. This is done once the formula is parsed, when we know
            // which names are bound by a LAMBDA or a LET.
            let sheet = self.context_sheet_index();
            visit_free_names(&mut node, &mut bound.to_vec(), &mut |name, name_use| {
                if matches!(name_use, NameUse::Variable | NameUse::Call) {
                    if let Some(defined) = self.named_function_name(name, sheet) {
                        *name = defined;
                    }
                }
            });
        }
        node
    }

    /// Parses a formula stored in a worksheet. Only what was valid when it was
    /// typed is in R1C1 and in English; the rest is in A1 and in the locale and
    /// language it was typed in, and it is an error whatever the text is.
    ///
    /// The parser is left in A1 and with the locale and language it had.
    pub(crate) fn parse_stored(
        &mut self,
        formula: &StoredFormula,
        context: &CellReferenceRC,
    ) -> Node {
        let locale = self.locale;
        let language = self.language;
        let node = match formula {
            StoredFormula::Valid(formula) => {
                self.set_locale(get_default_locale());
                self.set_language(get_default_language());
                self.set_lexer_mode(lexer::LexerMode::R1C1);
                self.parse(formula, context)
            }
            StoredFormula::Invalid(invalid) => {
                let InvalidFormula {
                    formula,
                    locale,
                    language,
                } = invalid.as_ref();
                self.set_locale(get_locale(locale).unwrap_or(get_default_locale()));
                self.set_language(get_language(language).unwrap_or(get_default_language()));
                self.set_lexer_mode(lexer::LexerMode::A1);
                match self.parse(formula, context) {
                    Node::ParseErrorKind(error) => Node::ParseErrorKind(error),
                    // It could be parsed now, it uses a sheet that did not exist
                    _ => ParseError {
                        formula: formula.to_string(),
                        message: "Invalid formula".to_string(),
                        position: 0,
                        expecting: vec![ExpectedTokens::Other],
                    }
                    .into(),
                }
            }
        };
        self.set_lexer_mode(lexer::LexerMode::A1);
        self.set_locale(locale);
        self.set_language(language);
        node
    }

    fn parse_formula(&mut self, formula: &str, context: &CellReferenceRC) -> ParseResult<Node> {
        self.lexer.set_formula(formula);
        self.context = context.clone();
        // At the top level a formula may start with an expression or a range.
        self.expecting_here = vec![ExpectedTokens::Range, ExpectedTokens::Other];
        self.trailing_name = None;
        let node = self.parse_expr()?;
        // A union needs no parentheses at the top level: `=A1,B1`, or a
        // defined name that is `Sheet1!$A$1:$B$2,Sheet1!$D$6:$E$7`
        let node = self.parse_union(node)?;
        // The whole formula must be one expression: `=1+1 2` or `=SUM(1,2))`
        // is an error, not `=1+1` with the rest silently dropped.
        if let Err(err) = self.lexer.expect(TokenType::EOF) {
            return Err(ParseError {
                formula: self.lexer.get_formula(),
                expecting: vec![ExpectedTokens::Other],
                position: err.position,
                message: err.message,
            });
        }
        Ok(node)
    }

    /// Parses `formula` up to `cursor` (a char offset) and reports what the
    /// grammar would accept at that position, so callers can offer completions.
    pub fn parse_at_cursor(
        &mut self,
        formula: &str,
        cursor: usize,
        context: &CellReferenceRC,
    ) -> CompletionContext {
        let head: String = formula.chars().take(cursor).collect();

        let node = self.parse(&head, context);

        // If the cursor sits on an identifier the user is mid-typing, the parser
        // recorded it as `trailing_name` while consuming it in a name position
        // (see `parse_primary`). That takes priority over the parse outcome: it
        // wins both when the surrounding parse *succeeds* (`SU`, `A1+F`) — where
        // there is no error to carry an `expecting` — and when it *fails* for an
        // unrelated reason (`IF(VLOOK`, where the EOF frame would otherwise
        // report the "argument of IF" hint).
        if let Some((prefix, start)) = self.trailing_name.take() {
            return CompletionContext {
                expecting: vec![ExpectedTokens::FunctionName(prefix)],
                replace_from: start,
            };
        }

        match node {
            // (a) The prefix is incomplete: the EOF frame stamped `expecting`.
            Node::ParseErrorKind(ParseError {
                expecting,
                position,
                ..
            }) => CompletionContext {
                expecting,
                replace_from: position,
            },
            // (b) The prefix parsed cleanly and there is no trailing bare name,
            // so there is nothing grammar-specific to offer.
            _ => CompletionContext {
                expecting: vec![ExpectedTokens::Other],
                replace_from: cursor,
            },
        }
    }

    // Returns the token used to separate arguments in functions and arrays
    // If the locale decimal separator is '.', then it is a comma ','
    // Otherwise, it is a semicolon ';'
    fn get_argument_separator_token(&self) -> TokenType {
        if self.locale.numbers.symbols.decimal == "." {
            TokenType::Comma
        } else {
            TokenType::Semicolon
        }
    }

    // Returns the token used to separate columns in arrays
    // If the locale decimal separator is '.', then it is a semicolon ';'
    fn get_column_separator_token(&self) -> TokenType {
        if self.locale.numbers.symbols.decimal == "." {
            TokenType::Semicolon
        } else {
            TokenType::Backslash
        }
    }

    // Sheet names are case-insensitive: `sheet1!A1` is `Sheet1!A1`
    fn get_sheet_index_by_name(&self, name: &str) -> Option<u32> {
        let name = name.to_uppercase();
        self.worksheets
            .iter()
            .position(|sheet| sheet.to_uppercase() == name)
            .map(|i| i as u32)
    }

    /// The name of the table whose range holds the cell being parsed, if any
    fn table_at_context(&self) -> Option<String> {
        let context_sheet = self.get_sheet_index_by_name(&self.context.sheet)?;
        let row = self.context.row;
        let column = self.context.column;
        self.tables.iter().find_map(|(name, table)| {
            if self.get_sheet_index_by_name(&table.sheet_name) != Some(context_sheet) {
                return None;
            }
            let (column1, row1, column2, row2) = parse_range(&table.reference).ok()?;
            if (row1..=row2).contains(&row) && (column1..=column2).contains(&column) {
                Some(name.clone())
            } else {
                None
            }
        })
    }

    // The sheet named `name` in any case, as (index, name as the sheet is
    // called), so that `sheet1!A1` is written back as `Sheet1!A1`.
    fn resolve_sheet(&self, name: &str) -> Option<(u32, String)> {
        let index = self.get_sheet_index_by_name(name)?;
        Some((index, self.worksheets[index as usize].clone()))
    }

    // Returns:
    //  * None: If there is no defined name by that name
    //  * Some((Some(index), formula)): If there is a defined name local to that sheet
    //  * Some(None): If there is a global defined name
    fn get_defined_name(&self, name: &str, sheet: u32) -> Option<(Option<u32>, String)> {
        for (df_name, df_scope, df_formula) in &self.defined_names {
            if name.to_lowercase() == df_name.to_lowercase() && df_scope == &Some(sheet) {
                return Some((*df_scope, df_formula.to_owned()));
            }
        }
        for (df_name, df_scope, df_formula) in &self.defined_names {
            if name.to_lowercase() == df_name.to_lowercase() && df_scope.is_none() {
                return Some((None, df_formula.to_owned()));
            }
        }
        None
    }

    fn parse_expr(&mut self) -> ParseResult<Node> {
        let mut t = self.parse_concat()?;
        let mut next_token = self.lexer.peek_token();
        while let TokenType::Compare(op) = next_token {
            self.lexer.advance_token();
            let p = self.parse_concat()?;
            t = Node::CompareKind {
                kind: op,
                left: Box::new(t),
                right: Box::new(p),
            };
            next_token = self.lexer.peek_token();
        }
        Ok(t)
    }

    fn parse_concat(&mut self) -> ParseResult<Node> {
        let mut t = self.parse_term()?;
        let mut next_token = self.lexer.peek_token();
        while next_token == TokenType::And {
            self.lexer.advance_token();
            let p = self.parse_term()?;
            t = Node::OpConcatenateKind {
                left: Box::new(t),
                right: Box::new(p),
            };
            next_token = self.lexer.peek_token();
        }
        Ok(t)
    }

    fn parse_term(&mut self) -> ParseResult<Node> {
        let mut t = self.parse_factor()?;
        let mut next_token = self.lexer.peek_token();
        while let TokenType::Addition(op) = next_token {
            self.lexer.advance_token();
            let p = self.parse_factor()?;
            t = Node::OpSumKind {
                kind: op,
                left: Box::new(t),
                right: Box::new(p),
            };

            next_token = self.lexer.peek_token();
        }
        Ok(t)
    }

    fn parse_factor(&mut self) -> ParseResult<Node> {
        let mut t = self.parse_prod()?;
        let mut next_token = self.lexer.peek_token();
        while let TokenType::Product(op) = next_token {
            self.lexer.advance_token();
            let p = self.parse_prod()?;
            t = Node::OpProductKind {
                kind: op,
                left: Box::new(t),
                right: Box::new(p),
            };
            next_token = self.lexer.peek_token();
        }
        Ok(t)
    }

    fn parse_prod(&mut self) -> ParseResult<Node> {
        let mut t = self.parse_power()?;
        let mut next_token = self.lexer.peek_token();
        while next_token == TokenType::Power {
            self.lexer.advance_token();
            let p = self.parse_power()?;
            t = Node::OpPowerKind {
                left: Box::new(t),
                right: Box::new(p),
            };
            next_token = self.lexer.peek_token();
        }
        Ok(t)
    }

    fn parse_power(&mut self) -> ParseResult<Node> {
        let mut next_token = self.lexer.peek_token();
        // Every minus is kept: two of them do not cancel out, `--x` turns `x`
        // into a number, which is what it is written for. A plus does nothing
        // at all, `+x` is `x`, text or boolean as it may be.
        let mut minus_count = 0;
        while let TokenType::Addition(op) = next_token {
            self.lexer.advance_token();
            if op == token::OpSum::Minus {
                minus_count += 1;
            }
            next_token = self.lexer.peek_token();
        }

        let mut t = self.parse_intersection()?;
        for _ in 0..minus_count {
            t = Node::UnaryKind {
                kind: token::OpUnary::Minus,
                right: Box::new(t),
            }
        }
        next_token = self.lexer.peek_token();
        while next_token == TokenType::Percent {
            self.lexer.advance_token();
            t = Node::UnaryKind {
                kind: token::OpUnary::Percentage,
                right: Box::new(t),
            };
            next_token = self.lexer.peek_token();
        }
        Ok(t)
    }

    // The intersection operator is the space between two references:
    // `A1:C5 B2:D8`. Only `:` binds tighter.
    //
    // A space is that operator only where a reference ends and what follows
    // can start another one, which was a syntax error before. Anywhere else
    // it is just a space: `A1 +A2`, `SUM(A1, A2 )`, `IF(A1 =1, 2)`
    fn parse_intersection(&mut self) -> ParseResult<Node> {
        let mut t = self.parse_range()?;
        while is_reference_node(&t) && self.lexer.has_whitespace_ahead() {
            if !matches!(
                self.lexer.peek_token(),
                TokenType::Reference { .. }
                    | TokenType::Range { .. }
                    | TokenType::StructuredReference { .. }
                    | TokenType::Ident(_)
                    | TokenType::QualifiedIdent { .. }
                    | TokenType::LeftParenthesis
                    // `A1:A4 #REF!`, after the cells of a reference are deleted
                    | TokenType::Error(token::Error::REF)
            ) {
                break;
            }
            let p = self.parse_range()?;
            t = Node::OpIntersectKind {
                left: Box::new(t),
                right: Box::new(p),
            };
        }
        Ok(t)
    }

    // The union operator is the comma (the argument separator of the locale)
    // between references: `(A1:A5,C1:C5)`. It binds less than anything else.
    // It is read inside parentheses and at the top level of a formula, the
    // two places where a comma is not already the separator of something.
    // `first` is what was parsed before the separator, if there is one.
    fn parse_union(&mut self, first: Node) -> ParseResult<Node> {
        let separator = self.get_argument_separator_token();
        if self.lexer.peek_token() != separator {
            return Ok(first);
        }
        let mut areas = Vec::new();
        push_area(&mut areas, first);
        while self.lexer.peek_token() == separator {
            self.lexer.advance_token();
            let p = self.parse_expr()?;
            push_area(&mut areas, p);
        }
        Ok(Node::OpUnionKind(areas))
    }

    fn parse_range(&mut self) -> ParseResult<Node> {
        let t = self.parse_implicit()?;
        let next_token = self.lexer.peek_token();
        if next_token == TokenType::Colon {
            self.lexer.advance_token();
            let p = self.parse_primary()?;
            return Ok(Node::OpRangeKind {
                left: Box::new(t),
                right: Box::new(p),
            });
        }
        Ok(t)
    }

    fn parse_implicit(&mut self) -> ParseResult<Node> {
        let next_token = self.lexer.peek_token();
        if next_token == TokenType::At {
            self.lexer.advance_token();
            let t = self.parse_primary()?;
            return Ok(Node::ImplicitIntersection {
                automatic: false,
                child: Box::new(t),
            });
        }
        let primary = self.parse_primary()?;
        let next_token = self.lexer.peek_token();
        if next_token == TokenType::Spill {
            self.lexer.advance_token();
            return Ok(Node::SpillRangeOperator {
                child: Box::new(primary),
            });
        }
        Ok(primary)
    }

    fn parse_array_row(&mut self) -> ParseResult<Vec<ArrayNode>> {
        let mut row = Vec::new();
        let column_separator_token = self.get_argument_separator_token();
        // and array can only have numbers, string or booleans
        // otherwise it is a syntax error
        let first_element = match self.parse_expr()? {
            Node::BooleanKind(s) => ArrayNode::Boolean(s),
            Node::NumberKind(s) => ArrayNode::Number(s),
            Node::StringKind(s) => ArrayNode::String(s),
            Node::ErrorKind(kind) => ArrayNode::Error(kind),
            Node::UnaryKind {
                kind: OpUnary::Minus,
                right,
            } => {
                if let Node::NumberKind(n) = *right {
                    ArrayNode::Number(-n)
                } else {
                    return Err(ParseError {
                        formula: self.lexer.get_formula(),
                        expecting: vec![ExpectedTokens::Other],
                        message: "Invalid value in array".to_string(),
                        position: self.lexer.get_position() as usize,
                    });
                }
            }
            _ => {
                return Err(ParseError {
                    formula: self.lexer.get_formula(),
                    expecting: vec![ExpectedTokens::Other],
                    message: "Invalid value in array".to_string(),
                    position: self.lexer.get_position() as usize,
                });
            }
        };
        row.push(first_element);
        let mut next_token = self.lexer.peek_token();
        while next_token == column_separator_token {
            self.lexer.advance_token();
            let value = match self.parse_expr()? {
                Node::BooleanKind(s) => ArrayNode::Boolean(s),
                Node::NumberKind(s) => ArrayNode::Number(s),
                Node::StringKind(s) => ArrayNode::String(s),
                Node::ErrorKind(kind) => ArrayNode::Error(kind),
                Node::UnaryKind {
                    kind: OpUnary::Minus,
                    right,
                } => {
                    if let Node::NumberKind(n) = *right {
                        ArrayNode::Number(-n)
                    } else {
                        return Err(ParseError {
                            formula: self.lexer.get_formula(),
                            expecting: vec![ExpectedTokens::Other],
                            message: "Invalid value in array".to_string(),
                            position: self.lexer.get_position() as usize,
                        });
                    }
                }
                _ => {
                    return Err(ParseError {
                        formula: self.lexer.get_formula(),
                        expecting: vec![ExpectedTokens::Other],
                        message: "Invalid value in array".to_string(),
                        position: self.lexer.get_position() as usize,
                    });
                }
            };
            row.push(value);
            next_token = self.lexer.peek_token();
        }
        Ok(row)
    }

    fn parse_primary(&mut self) -> ParseResult<Node> {
        let mut next_token = self.lexer.next_token();
        // In a cell of a table, `[Amount]` and `[[#This Row],[Amount]]` refer
        // to that table, as `Table1[Amount]` does (Excel writes them so in a file)
        if next_token == TokenType::LeftBracket && self.lexer.is_a1_mode() {
            if let Some(table_name) = self.table_at_context() {
                next_token = self
                    .lexer
                    .consume_unqualified_structured_reference(&table_name);
            }
        }
        let node = match next_token {
            TokenType::LeftParenthesis => {
                let t = self.parse_expr()?;
                // `(A1,C1:C3)` is a union of references
                let t = self.parse_union(t)?;

                if let Err(err) = self.lexer.expect(TokenType::RightParenthesis) {
                    return Err(ParseError {
                        formula: self.lexer.get_formula(),
                        expecting: vec![ExpectedTokens::Other],
                        position: err.position,
                        message: err.message,
                    });
                }
                t
            }
            TokenType::Number(s) => Node::NumberKind(s),
            TokenType::String(s) => Node::StringKind(s),
            TokenType::LeftBrace => {
                // It's an array. It's a collection of rows all of the same dimension
                let column_separator_token = self.get_column_separator_token();

                let first_row = self.parse_array_row()?;
                let length = first_row.len();

                let mut matrix = Vec::new();
                matrix.push(first_row);
                let mut next_token = self.lexer.peek_token();
                while next_token == column_separator_token {
                    self.lexer.advance_token();
                    let row = self.parse_array_row()?;
                    next_token = self.lexer.peek_token();
                    if row.len() != length {
                        return Err(ParseError {
                            formula: self.lexer.get_formula(),
                            expecting: vec![ExpectedTokens::Other],
                            position: self.lexer.get_position() as usize,
                            message: "All rows in an array should be the same length".to_string(),
                        });
                    }
                    matrix.push(row);
                }

                if let Err(err) = self.lexer.expect(TokenType::RightBrace) {
                    return Err(ParseError {
                        formula: self.lexer.get_formula(),
                        expecting: vec![ExpectedTokens::Other],
                        position: err.position,
                        message: err.message,
                    });
                }
                Node::ArrayKind(matrix)
            }
            TokenType::Reference {
                sheet,
                row,
                column,
                absolute_column,
                absolute_row,
            } => {
                let context = &self.context;
                let (sheet_index, sheet) = match sheet {
                    Some(name) => match self.resolve_sheet(&name) {
                        Some((index, name)) => (Some(index), Some(name)),
                        None => (None, Some(name)),
                    },
                    None => (self.get_sheet_index_by_name(&context.sheet), None),
                };
                let a1_mode = self.lexer.is_a1_mode();
                let row = if absolute_row || !a1_mode {
                    row
                } else {
                    row - context.row
                };
                let column = if absolute_column || !a1_mode {
                    column
                } else {
                    column - context.column
                };
                match sheet_index {
                    Some(index) => Node::ReferenceKind {
                        sheet_name: sheet,
                        sheet_index: index,
                        row,
                        column,
                        absolute_row,
                        absolute_column,
                    },
                    None => Node::WrongReferenceKind {
                        sheet_name: sheet,
                        row,
                        column,
                        absolute_row,
                        absolute_column,
                    },
                }
            }
            TokenType::Range { sheet, left, right } => {
                let context = &self.context;
                let (sheet_index, sheet) = match sheet {
                    Some(name) => match self.resolve_sheet(&name) {
                        Some((index, name)) => (Some(index), Some(name)),
                        None => (None, Some(name)),
                    },
                    None => (self.get_sheet_index_by_name(&context.sheet), None),
                };
                let mut row1 = left.row;
                let mut column1 = left.column;
                let mut row2 = right.row;
                let mut column2 = right.column;

                let mut absolute_column1 = left.absolute_column;
                let mut absolute_column2 = right.absolute_column;
                let mut absolute_row1 = left.absolute_row;
                let mut absolute_row2 = right.absolute_row;

                if self.lexer.is_a1_mode() {
                    if row1 > row2 {
                        (row2, row1) = (row1, row2);
                        (absolute_row2, absolute_row1) = (absolute_row1, absolute_row2);
                    }
                    if column1 > column2 {
                        (column2, column1) = (column1, column2);
                        (absolute_column2, absolute_column1) = (absolute_column1, absolute_column2);
                    }
                }

                if self.lexer.is_a1_mode() {
                    if !absolute_row1 {
                        row1 -= context.row
                    };
                    if !absolute_column1 {
                        column1 -= context.column
                    };
                    if !absolute_row2 {
                        row2 -= context.row
                    };
                    if !absolute_column2 {
                        column2 -= context.column
                    };
                }

                match sheet_index {
                    Some(index) => Node::RangeKind {
                        sheet_name: sheet,
                        sheet_index: index,
                        row1,
                        column1,
                        row2,
                        column2,
                        absolute_column1,
                        absolute_column2,
                        absolute_row1,
                        absolute_row2,
                    },
                    None => Node::WrongRangeKind {
                        sheet_name: sheet,
                        row1,
                        column1,
                        row2,
                        column2,
                        absolute_column1,
                        absolute_column2,
                        absolute_row1,
                        absolute_row2,
                    },
                }
            }
            TokenType::Ident(name) => {
                let next_token = self.lexer.peek_token();
                // If this identifier is the last token before the cursor (its
                // peek is EOF), the user is mid-typing a name here. Record it so
                // `parse_at_cursor` can offer function/name completion. We are in
                // a name/operand position by construction, so this never fires
                // for an identifier glued to a completed operand: the `m` in
                // `1m` is leftover input, never reached as a primary.
                if next_token == TokenType::EOF {
                    let end = self.lexer.get_position() as usize;
                    let start = end.saturating_sub(name.chars().count());
                    self.trailing_name = Some((name.clone(), start));
                }
                if next_token == TokenType::LeftParenthesis {
                    self.lexer.advance_token();
                    // It's a function call "SUM(.."
                    // _xlfn.LAMBDA(_xlpm.a,_xlpm.b, SQRT(_xlpm.a*_xlpm.a+_xlpm.b*_xlpm.b))(3,4)
                    if &name == "_xlfn.LAMBDA" || &name.to_uppercase() == "LAMBDA" {
                        return self.parse_lambda();
                    }
                    // The user-facing name, without the xlsx import prefixes.
                    let display_name = name
                        .trim_start_matches("_xlfn._xlws.")
                        .trim_start_matches("_xlfn.")
                        .trim_start_matches("_xlpm.")
                        .trim_start_matches("_xludf.")
                        .to_string();
                    let args = self.parse_call_args(&display_name)?;
                    // We should do this *only* importing functions from xlsx: Implicit Intersection
                    if &name == "_xlfn.SINGLE" {
                        if args.len() != 1 {
                            return Err(ParseError {
                                formula: self.lexer.get_formula(),
                                expecting: vec![ExpectedTokens::Other],
                                position: self.lexer.get_position() as usize,
                                message: "Implicit Intersection requires just one argument"
                                    .to_string(),
                            });
                        }
                        return Ok(Node::ImplicitIntersection {
                            automatic: false,
                            child: Box::new(args[0].clone()),
                        });
                    }
                    // We should do this *only* importing functions from xlsx: Spill Range Operator
                    if &name == "_xlfn.ANCHORARRAY" {
                        if args.len() != 1 {
                            return Err(ParseError {
                                formula: self.lexer.get_formula(),
                                expecting: vec![ExpectedTokens::Other],
                                position: self.lexer.get_position() as usize,
                                message: "ANCHORARRAY requires one argument".to_string(),
                            });
                        }
                        return Ok(Node::SpillRangeOperator {
                            child: Box::new(args[0].clone()),
                        });
                    }
                    // xludf: a function that is not built-in, even if a
                    // built-in function of this language is called the same
                    // (`TRUE()` typed in Spanish, where it is `VERDADERO`).
                    // It is how Excel writes a function it does not know.
                    if let Some(name) = name.strip_prefix("_xludf.") {
                        return Ok(Node::NamedFunctionKind {
                            name: name.to_string(),
                            args,
                            id: None,
                        });
                    }
                    // We should do this *only* importing functions from xlsx
                    if let Some(function_kind) = self
                        .language
                        .functions
                        .lookup(name.trim_start_matches("_xlfn._xlws."))
                    {
                        return Ok(Node::FunctionKind {
                            kind: function_kind,
                            args,
                        });
                    }

                    if let Some(function_kind) = self
                        .language
                        .functions
                        .lookup(name.trim_start_matches("_xlfn."))
                    {
                        return Ok(Node::FunctionKind {
                            kind: function_kind,
                            args,
                        });
                    }
                    return Ok(Node::NamedFunctionKind {
                        name: name.trim_start_matches("_xlpm.").to_string(),
                        args,
                        id: None,
                    });
                }
                let context = &self.context;

                let context_sheet_index = match self.get_sheet_index_by_name(&context.sheet) {
                    Some(i) => i,
                    None => {
                        return Err(ParseError {
                            formula: self.lexer.get_formula(),
                            expecting: vec![ExpectedTokens::Other],
                            position: 0,
                            message: format!("sheet not found: {}", context.sheet),
                        });
                    }
                };

                // A parameter of the named function this is the body of.
                // Matching is case-sensitive, like the evaluation.
                if self.bound_names.contains(&name) {
                    return Ok(Node::NamedVariableKind { name, id: None });
                }

                // Could be a defined name or a table
                if let Some((scope, formula)) = self.get_defined_name(&name, context_sheet_index) {
                    return Ok(Node::DefinedNameKind {
                        name,
                        scope,
                        formula,
                        sheet: None,
                    });
                }
                let name_lower = name.to_lowercase();
                for table_name in self.tables.keys() {
                    if table_name.to_lowercase() == name_lower {
                        return Ok(Node::TableNameKind(name));
                    }
                }
                // xlpm: Excel Lambda Parameter
                let name = name.trim_start_matches("_xlpm.").to_string();
                Node::NamedVariableKind { name, id: None }
            }
            // A defined name qualified with a sheet: Sheet1!MyName
            // It is the name local to that sheet if there is one, the
            // workbook name otherwise.
            TokenType::QualifiedIdent { sheet, name } => {
                let (sheet_index, sheet) = match self.resolve_sheet(&sheet) {
                    Some(resolved) => resolved,
                    None => {
                        return Err(ParseError {
                            formula: self.lexer.get_formula(),
                            expecting: vec![ExpectedTokens::Other],
                            position: 0,
                            message: format!("sheet not found: {sheet}"),
                        });
                    }
                };
                // An unknown name keeps the scope of the sheet, and evaluates
                // to #NAME?
                let (name, (scope, formula)) = match self.get_defined_name(&name, sheet_index) {
                    Some(defined_name) => (name, defined_name),
                    None => {
                        // A named function qualified with a sheet takes its
                        // defined name
                        let name = self
                            .named_function_name(&name, Some(sheet_index))
                            .unwrap_or(name);
                        (name, (Some(sheet_index), String::new()))
                    }
                };
                let display_name = name.clone();
                let defined_name = Node::DefinedNameKind {
                    name,
                    scope,
                    formula,
                    sheet: Some((sheet_index, sheet)),
                };
                // A call of a named function qualified with a sheet: `Sheet1!MyFn(3)`
                if self.lexer.peek_token() == TokenType::LeftParenthesis {
                    self.lexer.advance_token();
                    let args = self.parse_call_args(&display_name)?;
                    return Ok(Node::LambdaCallKind {
                        lambda: Box::new(defined_name),
                        args,
                    });
                }
                defined_name
            }
            TokenType::Error(kind) => Node::ErrorKind(kind),
            TokenType::Illegal(error) => {
                return Err(ParseError {
                    formula: self.lexer.get_formula(),
                    expecting: vec![ExpectedTokens::Other],
                    position: error.position,
                    message: error.message,
                })
            }
            TokenType::EOF => {
                return Err(ParseError {
                    formula: self.lexer.get_formula(),
                    // The deepest frame to reach EOF knows what it was expecting.
                    expecting: self.expecting_here.clone(),
                    position: self.lexer.get_position() as usize,
                    message: "Unexpected end of input.".to_string(),
                });
            }
            TokenType::Boolean(value) => {
                // Could be a function call "TRUE()"
                let next_token = self.lexer.peek_token();
                if next_token == TokenType::LeftParenthesis {
                    self.lexer.advance_token();
                    // We parse all the arguments, although technically this is moot
                    // But is has the upside of transforming `=TRUE( 4 )` into `=TRUE(4)`
                    let fn_name = if value { "TRUE" } else { "FALSE" };
                    let args = self.parse_function_args(fn_name)?;
                    if let Err(err) = self.lexer.expect(TokenType::RightParenthesis) {
                        return Err(ParseError {
                            formula: self.lexer.get_formula(),
                            expecting: vec![ExpectedTokens::Other],
                            position: err.position,
                            message: err.message,
                        });
                    }
                    if value {
                        return Ok(Node::FunctionKind {
                            kind: Function::True,
                            args,
                        });
                    } else {
                        return Ok(Node::FunctionKind {
                            kind: Function::False,
                            args,
                        });
                    }
                }
                Node::BooleanKind(value)
            }
            TokenType::Compare(_) => {
                // A primary Node cannot start with an operator
                return Err(ParseError {
                    formula: self.lexer.get_formula(),
                    expecting: vec![ExpectedTokens::Other],
                    position: 0,
                    message: "Unexpected token: 'COMPARE'".to_string(),
                });
            }
            TokenType::Addition(_) => {
                // A primary Node cannot start with an operator
                return Err(ParseError {
                    formula: self.lexer.get_formula(),
                    expecting: vec![ExpectedTokens::Other],
                    position: 0,
                    message: "Unexpected token: 'SUM'".to_string(),
                });
            }
            TokenType::Product(_) => {
                // A primary Node cannot start with an operator
                return Err(ParseError {
                    formula: self.lexer.get_formula(),
                    expecting: vec![ExpectedTokens::Other],
                    position: 0,
                    message: "Unexpected token: 'PRODUCT'".to_string(),
                });
            }
            TokenType::Power => {
                // A primary Node cannot start with an operator
                return Err(ParseError {
                    formula: self.lexer.get_formula(),
                    expecting: vec![ExpectedTokens::Other],
                    position: 0,
                    message: "Unexpected token: 'POWER'".to_string(),
                });
            }
            TokenType::At => {
                // A primary Node cannot start with an operator
                return Err(ParseError {
                    formula: self.lexer.get_formula(),
                    expecting: vec![ExpectedTokens::Other],
                    position: 0,
                    message: "Unexpected token: '@'".to_string(),
                });
            }
            TokenType::RightParenthesis
            | TokenType::RightBracket
            | TokenType::Colon
            | TokenType::Semicolon
            | TokenType::Backslash
            | TokenType::RightBrace
            | TokenType::Comma
            | TokenType::Bang
            | TokenType::And
            | TokenType::Spill
            | TokenType::Percent => {
                return Err(ParseError {
                    formula: self.lexer.get_formula(),
                    expecting: vec![ExpectedTokens::Other],
                    position: 0,
                    message: format!("Unexpected token: '{next_token:?}'"),
                })
            }
            TokenType::LeftBracket => {
                return Err(ParseError {
                    formula: self.lexer.get_formula(),
                    expecting: vec![ExpectedTokens::Other],
                    position: 0,
                    message: "Unexpected token: '['".to_string(),
                })
            }
            TokenType::StructuredReference {
                table_name,
                specifier,
                table_reference,
            } => {
                // We will try to convert to a normal reference
                // table_name[column_name] => cell1:cell2
                // table_name[[#This Row], [column_name]:[column_name]] => cell1:cell2
                let context = &self.context;
                let context_sheet_index = match self.get_sheet_index_by_name(&context.sheet) {
                    Some(i) => i,
                    None => {
                        return Err(ParseError {
                            formula: self.lexer.get_formula(),
                            expecting: vec![ExpectedTokens::Other],
                            position: 0,
                            message: format!("sheet not found: {}", context.sheet),
                        });
                    }
                };
                // table-name => table
                let table = match self.tables.get(&table_name) {
                    Some(t) => t,
                    None => {
                        let message = format!(
                            "Table not found: '{table_name}' at '{}!{}{}'",
                            context.sheet,
                            number_to_column(context.column)
                                .unwrap_or(format!("{}", context.column)),
                            context.row
                        );
                        return Err(ParseError {
                            formula: self.lexer.get_formula(),
                            expecting: vec![ExpectedTokens::Other],
                            position: 0,
                            message,
                        });
                    }
                };
                let table_sheet_index = match self.get_sheet_index_by_name(&table.sheet_name) {
                    Some(i) => i,
                    None => {
                        return Err(ParseError {
                            formula: self.lexer.get_formula(),
                            expecting: vec![ExpectedTokens::Other],
                            position: 0,
                            message: format!("table sheet not found: {}", table.sheet_name),
                        });
                    }
                };

                let sheet_name = if table_sheet_index == context_sheet_index {
                    None
                } else {
                    Some(table.sheet_name.clone())
                };

                // context must be with tables.reference
                #[allow(clippy::expect_used)]
                let (column_start, mut row_start, column_end, mut row_end) =
                    parse_range(&table.reference).expect("Failed parsing range");

                let totals_row_count = table.totals_row_count as i32;
                let header_row_count = table.header_row_count as i32;
                row_end -= totals_row_count;

                match specifier {
                    Some(token::TableSpecifier::ThisRow) => {
                        row_start = context.row;
                        row_end = context.row;
                    }
                    Some(token::TableSpecifier::Totals) => {
                        if totals_row_count != 0 {
                            row_start = row_end + 1;
                            row_end = row_start;
                        } else {
                            // Table1[#Totals] is #REF! if Table1 does not have totals
                            return Ok(Node::ErrorKind(token::Error::REF));
                        }
                    }
                    Some(token::TableSpecifier::Headers) => {
                        row_end = row_start;
                    }
                    Some(token::TableSpecifier::Data) => {
                        row_start += header_row_count;
                    }
                    Some(token::TableSpecifier::All) => {
                        if totals_row_count != 0 {
                            row_end += 1;
                        }
                    }
                    Some(token::TableSpecifier::HeadersData) => {}
                    Some(token::TableSpecifier::DataTotals) => {
                        row_start += header_row_count;
                        if totals_row_count != 0 {
                            row_end += 1;
                        }
                    }
                    None => {
                        // skip the headers
                        row_start += header_row_count;
                    }
                }
                match table_reference {
                    None => Node::RangeKind {
                        sheet_name,
                        sheet_index: table_sheet_index,
                        absolute_row1: true,
                        absolute_column1: true,
                        row1: row_start,
                        column1: column_start,
                        absolute_row2: true,
                        absolute_column2: true,
                        row2: row_end,
                        column2: column_end,
                    },
                    Some(TableReference::ColumnReference(s)) => {
                        let column_index = match get_table_column_by_name(&s, table) {
                            Some(s) => s + column_start,
                            None => {
                                return Err(ParseError {
                                    formula: self.lexer.get_formula(),
                                    expecting: vec![ExpectedTokens::Other],
                                    position: self.lexer.get_position() as usize,
                                    message: format!("Expecting column: {s} in table {table_name}"),
                                });
                            }
                        };
                        if row_start == row_end {
                            return Ok(Node::ReferenceKind {
                                sheet_name,
                                sheet_index: table_sheet_index,
                                absolute_row: true,
                                absolute_column: true,
                                row: row_start,
                                column: column_index,
                            });
                        }
                        Node::RangeKind {
                            sheet_name,
                            sheet_index: table_sheet_index,
                            absolute_row1: true,
                            absolute_column1: true,
                            row1: row_start,
                            column1: column_index,
                            absolute_row2: true,
                            absolute_column2: true,
                            row2: row_end,
                            column2: column_index,
                        }
                    }
                    Some(TableReference::RangeReference((left, right))) => {
                        let left_column_index = match get_table_column_by_name(&left, table) {
                            Some(f) => f + column_start,
                            None => {
                                return Err(ParseError {
                                    formula: self.lexer.get_formula(),
                                    expecting: vec![ExpectedTokens::Other],
                                    position: self.lexer.get_position() as usize,
                                    message: format!(
                                        "Expecting column: {left} in table {table_name}"
                                    ),
                                });
                            }
                        };

                        let right_column_index = match get_table_column_by_name(&right, table) {
                            Some(f) => f + column_start,
                            None => {
                                return Err(ParseError {
                                    formula: self.lexer.get_formula(),
                                    expecting: vec![ExpectedTokens::Other],
                                    position: self.lexer.get_position() as usize,
                                    message: format!(
                                        "Expecting column: {right} in table {table_name}"
                                    ),
                                });
                            }
                        };
                        Node::RangeKind {
                            sheet_name,
                            sheet_index: table_sheet_index,
                            absolute_row1: true,
                            absolute_column1: true,
                            row1: row_start,
                            column1: left_column_index,
                            absolute_row2: true,
                            absolute_column2: true,
                            row2: row_end,
                            column2: right_column_index,
                        }
                    }
                }
            }
        };
        Ok(node)
    }

    /// Parses the arguments of a call to `fn_name` and its closing
    /// parenthesis, once the opening one is consumed.
    fn parse_call_args(&mut self, fn_name: &str) -> ParseResult<Vec<Node>> {
        let args = self.parse_function_args(fn_name)?;
        if let Err(err) = self.lexer.expect(TokenType::RightParenthesis) {
            // `SUM(A1` parses a complete argument and then fails to
            // find the `)`. If we ran out of input we are still
            // inside the call, sitting right after a complete
            // argument: report the (correct) argument index so the
            // signature tooltip works, but NOT `Range` — a fresh
            // reference cannot begin after a complete operand. (A
            // separator or `)` is what is expected here.)
            let at_eof = err.position >= self.lexer.get_formula().chars().count();
            let expecting = if at_eof {
                let index = (args.len() as u32).max(1);
                vec![ExpectedTokens::Argument(fn_name.to_string(), index)]
            } else {
                vec![ExpectedTokens::Other]
            };
            return Err(ParseError {
                formula: self.lexer.get_formula(),
                expecting,
                position: err.position,
                message: err.message,
            });
        }
        Ok(args)
    }

    fn parse_function_args(&mut self, fn_name: &str) -> ParseResult<Vec<Node>> {
        let arg_separator_token = &self.get_argument_separator_token();
        let mut args: Vec<Node> = Vec::new();
        let mut next_token = self.lexer.peek_token();
        if next_token == TokenType::RightParenthesis {
            return Ok(args);
        }
        // The cursor is currently in the first argument of `fn_name`.
        self.set_argument_hint(fn_name, 1);
        if &self.lexer.peek_token() == arg_separator_token {
            args.push(Node::EmptyArgKind);
        } else {
            let t = self.parse_expr()?;
            args.push(t);
        }
        next_token = self.lexer.peek_token();
        let mut arg_index = 1;
        while &next_token == arg_separator_token {
            self.lexer.advance_token();
            arg_index += 1;
            self.set_argument_hint(fn_name, arg_index);
            if &self.lexer.peek_token() == arg_separator_token {
                args.push(Node::EmptyArgKind);
                next_token = arg_separator_token.clone();
            } else if self.lexer.peek_token() == TokenType::RightParenthesis {
                args.push(Node::EmptyArgKind);
                return Ok(args);
            } else {
                let p = self.parse_expr()?;
                next_token = self.lexer.peek_token();
                args.push(p);
            }
        }
        Ok(args)
    }

    /// Records that the position currently being parsed *starts* argument
    /// `index` (1-based) of `fn_name`: a fresh operand goes here, so a `Range`
    /// is a valid completion. Reported if an EOF lands on this empty slot (e.g.
    /// `SUM(` or `SUM(A1,`). Once the argument is complete the unclosed-call
    /// path in `parse_primary` reports the argument context without `Range`.
    fn set_argument_hint(&mut self, fn_name: &str, index: u32) {
        self.expecting_here = vec![
            ExpectedTokens::Argument(fn_name.to_string(), index),
            ExpectedTokens::Range,
        ];
    }
}
