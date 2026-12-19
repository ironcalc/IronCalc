//! COUNTIF, SUMIF and the *IFS functions: many formulas over the same table.
//! The data is on Sheet1 and the formulas on a second sheet, one per row in
//! column B, with the value each looks for in column A.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod harness;

use harness::{checksum, Bench};
use ironcalc_base::Model;

/// A fixed sequence of numbers that look random.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

/// Sheet1, `rows` rows:
/// A text key (1000 distinct), B numeric id from 1000 (1000 distinct),
/// C text (2 distinct), D day 45000..45365, E amount, F flag 0 or 1.
fn data(rows: usize) -> Model<'static> {
    let mut model = Model::new_empty("bench", "en", "UTC", "en").unwrap();
    model.add_sheet("F").unwrap();
    let mut random = Lcg(42);
    for row in 1..=rows as i32 {
        let mut set = |column: i32, value: String| {
            model.set_user_input(0, row, column, value).unwrap();
        };
        set(1, format!("K{:04}", random.next(1000)));
        set(2, format!("{}", 1000 + random.next(1000)));
        let scenario = if random.next(2) == 0 {
            "Actual"
        } else {
            "Budget"
        };
        set(3, scenario.to_string());
        set(4, format!("{}", 45000 + random.next(365)));
        set(5, format!("{}", random.next(100000) as f64 / 100.0));
        set(6, format!("{}", random.next(2)));
    }
    model
}

/// One benchmark: `n` formulas over `n` rows of data. `formula` gives the
/// value for column A, if any, and the formula for column B of row `i + 1`.
fn scenario(
    bench: &mut Bench,
    name: &str,
    formula: impl Fn(usize, usize) -> (Option<String>, String),
) {
    let n = bench.size(5000, 50);
    scenario_of(bench, name, n, formula);
}

/// The same with only `formulas` formulas over the `n` rows of data, for the
/// formulas that are too slow to have one per row.
fn scenario_of(
    bench: &mut Bench,
    name: &str,
    formulas: usize,
    formula: impl Fn(usize, usize) -> (Option<String>, String),
) {
    let n = bench.size(5000, 50);
    bench.run(
        name,
        || {
            let mut model = data(n);
            for i in 0..formulas {
                let (key, formula) = formula(i, n);
                let row = i as i32 + 1;
                if let Some(key) = key {
                    model.set_user_input(1, row, 1, key).unwrap();
                }
                model.set_user_input(1, row, 2, formula).unwrap();
            }
            model
        },
        |model| model.evaluate(),
        |model| {
            checksum(
                (1..=formulas as i32).map(|row| model.get_formatted_cell_value(1, row, 2).unwrap()),
            )
        },
    );
}

fn main() {
    let mut bench = Bench::from_args("ifs");
    let b = &mut bench;
    let text_key = |i: usize| Some(format!("K{:04}", i % 1000));

    scenario(b, "control: arithmetic, no ranges", |i, _| {
        (Some(format!("{i}")), format!("=A{}+1", i + 1))
    });
    scenario(b, "countif duplicate check, numeric id", |i, n| {
        let row = i + 1;
        (
            None,
            format!("=COUNTIF(Sheet1!$B$1:$B${n},Sheet1!B{row})>1"),
        )
    });
    scenario(b, "sumif text key, whole columns", |i, _| {
        let row = i + 1;
        (
            text_key(i),
            format!("=SUMIF(Sheet1!$A:$A,$A{row},Sheet1!$E:$E)"),
        )
    });
    scenario(b, "sumifs 3 criteria, selective first", |i, _| {
        let row = i + 1;
        (
            text_key(i),
            format!(
                "=SUMIFS(Sheet1!$E:$E,Sheet1!$A:$A,$A{row},Sheet1!$C:$C,\"Actual\",Sheet1!$F:$F,1)"
            ),
        )
    });
    scenario(b, "sumifs 3 criteria, unselective first", |i, _| {
        let row = i + 1;
        (
            text_key(i),
            format!(
                "=SUMIFS(Sheet1!$E:$E,Sheet1!$C:$C,\"Actual\",Sheet1!$A:$A,$A{row},Sheet1!$F:$F,1)"
            ),
        )
    });
    scenario(b, "sumifs flag = 1 first", |i, _| {
        let row = i + 1;
        (
            text_key(i),
            format!("=SUMIFS(Sheet1!$E:$E,Sheet1!$F:$F,1,Sheet1!$A:$A,$A{row})"),
        )
    });
    scenario(b, "sumifs date window", |i, _| {
        let row = i + 1;
        (
            Some(format!("{}", 45000 + (i % 335))),
            format!(
                "=SUMIFS(Sheet1!$E:$E,Sheet1!$D:$D,\">=\"&$A{row},Sheet1!$D:$D,\"<=\"&($A{row}+30))"
            ),
        )
    });
    scenario(b, "sumifs text key and date window", |i, _| {
        let row = i + 1;
        (
            text_key(i),
            format!(
                "=SUMIFS(Sheet1!$E:$E,Sheet1!$A:$A,$A{row},Sheet1!$D:$D,\">=45100\",Sheet1!$D:$D,\"<=45200\")"
            ),
        )
    });
    scenario(b, "countif running count, growing range", |i, _| {
        let row = i + 1;
        (None, format!("=COUNTIF(Sheet1!$A$1:A{row},Sheet1!A{row})"))
    });
    scenario(b, "countif wildcard", |i, _| {
        let row = i + 1;
        (
            Some(format!("K{:03}*", i % 1000)),
            format!("=COUNTIF(Sheet1!$A:$A,$A{row})"),
        )
    });
    scenario(b, "countif, each range used twice", |i, n| {
        (
            None,
            format!("=COUNTIF(Sheet1!$A$1:$A${},\"K0001\")", n - i / 2),
        )
    });
    scenario(b, "countif, each range used once", |i, n| {
        (
            None,
            format!("=COUNTIF(Sheet1!$A$1:$A${},\"K0001\")", n - i),
        )
    });

    // A range that reaches the last row without starting at the first one.
    let few = b.size(50, 2);
    scenario_of(b, "sumif whole column, values from row 2", few, |i, n| {
        let row = i + 1;
        (
            text_key(i),
            format!("=SUMIF(Sheet1!$A:$A,$A{row},Sheet1!$E$2:$E${n})"),
        )
    });
    scenario_of(b, "sumif whole column, one cell of values", few, |i, _| {
        let row = i + 1;
        (
            text_key(i),
            format!("=SUMIF(Sheet1!$A:$A,$A{row},Sheet1!$E$2)"),
        )
    });
    scenario_of(
        b,
        "averageif whole column, values from row 2",
        few,
        |i, n| {
            let row = i + 1;
            (
                text_key(i),
                format!("=AVERAGEIF(Sheet1!$A:$A,$A{row},Sheet1!$E$2:$E${n})"),
            )
        },
    );
    scenario_of(b, "sumifs from row 2 to the last row", few, |i, _| {
        let row = i + 1;
        (
            text_key(i),
            format!("=SUMIFS(Sheet1!$E$2:$E$1048576,Sheet1!$A$2:$A$1048576,$A{row})"),
        )
    });

    bench.finish();
}
