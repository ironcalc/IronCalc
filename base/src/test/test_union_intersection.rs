#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn formulas_are_kept_as_written() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM((B1:B5,D1:D5))");
    model._set("A2", "=SUM(B1:D3 C2:E5)");
    model._set("A3", "=SUM( (B1:B5 , D1:D5)  B2:D2 )");
    model._set("A4", "=C:C 7:7");
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=SUM((B1:B5,D1:D5))");
    assert_eq!(model._get_formula("A2"), "=SUM(B1:D3 C2:E5)");
    assert_eq!(model._get_formula("A3"), "=SUM((B1:B5,D1:D5) B2:D2)");
    assert_eq!(model._get_formula("A4"), "=C:C 7:7");
}

// A union of references is not a value
#[test]
fn union_in_a_cell() {
    let mut model = new_empty_model();
    model._set("B1", "1");
    model._set("C1", "2");
    model._set("A1", "=(B1,C1)");
    model._set("A2", "=(B1,C1)+1");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#VALUE!");
    assert_eq!(model._get_text("A2"), "#VALUE!");
}

#[test]
fn a_comma_without_parentheses_is_an_error() {
    let mut model = new_empty_model();
    model._set("A1", "=B1,C1");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#ERROR!");
    assert_eq!(model._get_formula("A1"), "=B1,C1");
}

#[test]
fn inserting_rows_and_columns() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM((B5:B9,D5:D9))");
    model._set("A2", "=SUM(B5:F5 D2:D9)");
    model.evaluate();

    model.insert_rows(0, 4, 2).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=SUM((B7:B11,D7:D11))");
    assert_eq!(model._get_formula("A2"), "=SUM(B7:F7 D2:D11)");

    model.insert_columns(0, 3, 1).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=SUM((B7:B11,E7:E11))");
    assert_eq!(model._get_formula("A2"), "=SUM(B7:G7 E2:E11)");
}

#[test]
fn deleting_rows() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM((B5:B9,D7))");
    model._set("A2", "=SUM(B7:F7 D2:D9)");
    model.evaluate();

    // The row 7 is gone: a range gets shorter, a cell is lost
    model.delete_rows(0, 7, 1).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=SUM((B5:B8,#REF!))");
    assert_eq!(model._get_formula("A2"), "=SUM(#REF! D2:D8)");
}

#[test]
fn renaming_a_sheet() {
    let mut model = new_empty_model();
    model.add_sheet("Data").unwrap();
    model._set("A1", "=SUM((Data!B1:B5,Data!D1:D5))");
    model._set("A2", "=SUM(Data!B1:D3 Data!C2:E5)");
    model.evaluate();

    model.rename_sheet("Data", "Other data").unwrap();
    model.evaluate();
    assert_eq!(
        model._get_formula("A1"),
        "=SUM(('Other data'!B1:B5,'Other data'!D1:D5))"
    );
    assert_eq!(
        model._get_formula("A2"),
        "=SUM('Other data'!B1:D3 'Other data'!C2:E5)"
    );
}

#[test]
fn inside_let_and_lambda() {
    let mut model = new_empty_model();
    model._set("A1", "=LET(x,B1:B5,y,D1:D5,SUM((x,y)))");
    model._set("A2", "=LET(x,B1:D3,y,C2:E5,SUM(x y))");
    model._set("A3", "=LAMBDA(x,y,SUM((x,y)))(B1:B5,D1:D5)");
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=LET(x,B1:B5,y,D1:D5,SUM((x,y)))");
    assert_eq!(model._get_formula("A2"), "=LET(x,B1:D3,y,C2:E5,SUM(x y))");
    assert_eq!(
        model._get_formula("A3"),
        "=LAMBDA(x,y,SUM((x,y)))(B1:B5,D1:D5)"
    );
}

#[test]
fn formulatext() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM((B4:B13,D4:D13))");
    model._set("A2", "=B4:G8 D4:E13");
    model._set("C1", "=FORMULATEXT(A1)");
    model._set("C2", "=FORMULATEXT(A2)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "=SUM((B4:B13,D4:D13))");
    assert_eq!(model._get_text("C2"), "=B4:G8 D4:E13");
}

// B2:E5 holds 1 to 16, row by row
fn model_with_grid<'a>() -> crate::Model<'a> {
    let mut model = new_empty_model();
    let mut n = 0;
    for row in 2..=5 {
        for column in ["B", "C", "D", "E"] {
            n += 1;
            model._set(&format!("{column}{row}"), &n.to_string());
        }
    }
    model
}

#[test]
fn intersection_in_a_function() {
    let mut model = model_with_grid();
    // B2:D4 C3:E5 is C3:D4
    model._set("G1", "=SUM(B2:D4 C3:E5)");
    model._set("G2", "=COUNT(B2:D4 C3:E5)");
    model._set("G3", "=ROWS(B2:E3 C2:D5)&\"x\"&COLUMNS(B2:E3 C2:D5)");
    model._set("G4", "=SUM(B2:E5 C:C 3:4)");
    model._set("G5", "=SUM($B$2:$D$4 $C$3:$E$5)");
    model._set("G6", "=MAX(B2:E5 B2:E5)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "34");
    assert_eq!(model._get_text("G2"), "4");
    assert_eq!(model._get_text("G3"), "2x2");
    assert_eq!(model._get_text("G4"), "16");
    assert_eq!(model._get_text("G5"), "34");
    assert_eq!(model._get_text("G6"), "16");
}

// A column and a row meet in one cell
#[test]
fn intersection_of_one_cell() {
    let mut model = model_with_grid();
    model._set("G1", "=C:C 4:4");
    model._set("G2", "=B3:E3 D2:D5");
    model._set("G3", "=(C:C 4:4)*2+1");
    model._set("G4", "=-B3:E3 D2:D5");
    model._set("G5", "=ISREF(C:C 4:4)");
    model._set("G6", "=ROW(C:C 4:4)&COLUMN(C:C 4:4)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "10");
    assert_eq!(model._get_text("G2"), "7");
    assert_eq!(model._get_text("G3"), "21");
    assert_eq!(model._get_text("G4"), "-7");
    assert_eq!(model._get_text("G5"), "TRUE");
    assert_eq!(model._get_text("G6"), "43");
}

// What two ranges share is a range, and a range in a cell spills
#[test]
fn intersection_spills() {
    let mut model = model_with_grid();
    model._set("G1", "=B2:D4 C3:E5");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "6");
    assert_eq!(model._get_text("H1"), "7");
    assert_eq!(model._get_text("G2"), "10");
    assert_eq!(model._get_text("H2"), "11");
    assert_eq!(model._get_text("I1"), "");
    assert_eq!(model._get_text("G3"), "");
}

#[test]
fn no_intersection_is_null() {
    let mut model = model_with_grid();
    model._set("G1", "=SUM(B2:B5 D2:D5)");
    model._set("G2", "=B2:B5 D2:D5");
    model._set("G3", "=B2 C3");
    model._set("G4", "=ISREF(B2:B5 D2:D5)");
    model._set("G5", "=ISERROR(B2:B5 D2:D5)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "#NULL!");
    assert_eq!(model._get_text("G2"), "#NULL!");
    assert_eq!(model._get_text("G3"), "#NULL!");
    assert_eq!(model._get_text("G4"), "FALSE");
    assert_eq!(model._get_text("G5"), "TRUE");
}

#[test]
fn intersection_in_another_sheet() {
    let mut model = model_with_grid();
    model.add_sheet("Other").unwrap();
    model._set("Other!C3", "100");
    model._set("G1", "=SUM(Other!B2:D4 Other!C3:E5)");
    // Cells in different sheets never meet, and that is not #NULL!
    model._set("G2", "=SUM(B2:E5 Other!C3:D4)");
    model._set("G3", "=SUM(Other!C3:D4 B2:E5)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "100");
    assert_eq!(model._get_text("G2"), "#VALUE!");
    assert_eq!(model._get_text("G3"), "#VALUE!");
}

#[test]
fn intersection_takes_references() {
    let mut model = model_with_grid();
    model._set("G1", "=SUM(B2:E5 (1+2))");
    model._set("G2", "=SUM(B2:E5 SUM(B2:B3))");
    // an error in one of them is the result
    model._set("G3", "=SUM(B2:E5 INDIRECT(\"nothing\"))");
    model._set("G4", "=SUM(INDIRECT(\"nothing\") B2:E5)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "#VALUE!");
    assert_eq!(model._get_text("G2"), "#VALUE!");
    assert_eq!(model._get_text("G3"), "#REF!");
    assert_eq!(model._get_text("G4"), "#REF!");
}

// Anything that gives a reference can be intersected
#[test]
fn intersection_of_what_gives_a_reference() {
    let mut model = model_with_grid();
    model._set("G1", "=SUM(OFFSET(B2,0,0,3,3) C3:E5)");
    model._set("G2", "=SUM(B2:D4 INDIRECT(\"C3:E5\"))");
    model._set("G3", "=LET(x,B2:D4,y,C3:E5,SUM(x y))");
    model._set("G4", "=LAMBDA(x,y,SUM(x y))(B2:D4,C3:E5)");
    model._set("G5", "=SUM(B2:E5 C2:D5 B3:E4)");
    model._set("G6", "=SUM(B2:E5 (C2:D5 B3:E4))");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "34");
    assert_eq!(model._get_text("G2"), "34");
    assert_eq!(model._get_text("G3"), "34");
    assert_eq!(model._get_text("G4"), "34");
    assert_eq!(model._get_text("G5"), "34");
    assert_eq!(model._get_text("G6"), "34");
}

#[test]
fn intersection_follows_its_cells() {
    let mut model = model_with_grid();
    model._set("G1", "=SUM(B2:D4 C3:E5)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "34");

    model._set("C3", "100");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "128");

    // B2:D4 C3:E5 becomes B2:D5 C4:E6, which is C4:D5
    model.insert_rows(0, 3, 1).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("G1"), "=SUM(B2:D5 C4:E6)");
    assert_eq!(model._get_text("G1"), "128");
}

// The same formula in another cell points at other cells
#[test]
fn intersection_of_relative_references() {
    let mut model = model_with_grid();
    model._set("G1", "=SUM(B2:D2 C2:E2)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "5");
    let extended = model.extend_to(0, 1, 7, 2, 7).unwrap();
    model._set("G2", &extended);
    model.evaluate();
    assert_eq!(model._get_formula("G2"), "=SUM(B3:D3 C3:E3)");
    assert_eq!(model._get_text("G2"), "13");
}
