#![allow(clippy::unwrap_used)]

use crate::model::DefinedNameEntry;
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

// A union needs no parentheses in a cell, but it is still not a value
#[test]
fn union_without_parentheses() {
    let mut model = new_empty_model();
    model._set("B1", "1");
    model._set("C1", "2");
    model._set("A1", "=B1,C1");
    model._set("A2", "=B1:B5,C6:C10 C4:C8");
    model._set("A3", "=SUM(B1,C1),5");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#VALUE!");
    assert_eq!(model._get_text("A2"), "#VALUE!");
    assert_eq!(model._get_text("A3"), "#VALUE!");
    // it is written back with them
    assert_eq!(model._get_formula("A1"), "=(B1,C1)");
    assert_eq!(model._get_formula("A2"), "=(B1:B5,C6:C10 C4:C8)");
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

// SUM takes a union: every area is added
#[test]
fn sum_of_a_union() {
    let mut model = model_with_grid();
    model._set("G1", "=SUM((B2:B5,D2:D5))");
    model._set("G2", "=SUM((B2:B5,D2:D5,E5))");
    // a cell that is in two areas is added twice
    model._set("G3", "=SUM((B2:B4,B3:B5))");
    model._set("G4", "=SUM(B2:B5)");
    model._set("G5", "=SUM(1,(B2,C2),D2)");
    model._set("G6", "=SUM(((B2,C2),D2))");
    model._set("G7", "=SUM((B2,B2,B2))");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "64");
    assert_eq!(model._get_text("G2"), "80");
    assert_eq!(model._get_text("G3"), "42");
    assert_eq!(model._get_text("G4"), "28");
    assert_eq!(model._get_text("G5"), "7");
    assert_eq!(model._get_text("G6"), "6");
    assert_eq!(model._get_text("G7"), "3");
}

#[test]
fn sum_of_a_union_with_text_and_errors() {
    let mut model = model_with_grid();
    model._set("C3", "text");
    model._set("G1", "=SUM((B3:C3,D3:E3))");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "20");

    model._set("D3", "=1/0");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "#DIV/0!");
}

// The areas of a union are in one sheet
#[test]
fn union_in_another_sheet() {
    let mut model = model_with_grid();
    model.add_sheet("Other").unwrap();
    model._set("Other!A1", "100");
    model._set("Other!C3", "200");
    model._set("G1", "=SUM((Other!A1,Other!C3))");
    model._set("G2", "=SUM((B2,Other!A1))");
    model._set("G3", "=AREAS((B2,Other!A1))");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "300");
    assert_eq!(model._get_text("G2"), "#VALUE!");
    assert_eq!(model._get_text("G3"), "#VALUE!");
}

// The areas of a union are references
#[test]
fn union_takes_references() {
    let mut model = model_with_grid();
    model._set("G1", "=SUM((1,2))");
    model._set("G2", "=SUM((B2,\"a\"))");
    model._set("G3", "=SUM((B2,INDIRECT(\"nothing\")))");
    model._set("G4", "=SUM((B2,INDIRECT(\"C2:D2\"),OFFSET(B2,3,3)))");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "#VALUE!");
    assert_eq!(model._get_text("G2"), "#VALUE!");
    assert_eq!(model._get_text("G3"), "#REF!");
    assert_eq!(model._get_text("G4"), "22");
}

// A union is not a value: where a function has not been taught to take one
// it is #VALUE!, never a wrong number
#[test]
fn union_is_not_a_value() {
    let mut model = model_with_grid();
    model._set("G1", "=(B2,C2)");
    model._set("G2", "=(B2,C2)+1");
    model._set("G3", "=-(B2,C2)");
    model._set("G4", "=(B2,C2)&\"a\"");
    model._set("G5", "=(B2,C2)=1");
    model._set("G6", "=ABS((B2,C2))");
    model._set("G7", "=IF(TRUE,(B2,C2))");
    model._set("G8", "=ISERROR((B2,C2))");
    model._set("G9", "=ROWS((B2,C2))");
    model._set("G10", "=@(B2,C2)");
    model._set("G11", "=LEN((B2,C2))");
    model._set("G12", "=SUMPRODUCT((B2:B3,C2:C3))");
    model._set("G13", "=CONCAT((B2,C2))");
    model._set("G14", "=AND((B2,C2))");
    model.evaluate();
    for row in 1..=14 {
        let cell = format!("G{row}");
        if row == 8 {
            assert_eq!(model._get_text(&cell), "TRUE");
        } else {
            assert_eq!(model._get_text(&cell), "#VALUE!", "{cell}");
        }
    }
}

#[test]
fn areas() {
    let mut model = model_with_grid();
    model._set("G1", "=AREAS((B2:B5,D2:D5))");
    model._set("G2", "=AREAS(B2:E5)");
    model._set("G3", "=AREAS((B2:B5,D2:D5,E2:E5,B2:B3))");
    model._set("G4", "=AREAS(B2)");
    model._set("G5", "=AREAS(((B2,C2),(D2,E2)))");
    model._set("G6", "=AREAS(B2:E3 C2:D5)");
    model._set("G7", "=AREAS((B2:B5,D2:D5) B3:E4)");
    model._set("G8", "=AREAS((B2:B5,D2:D5) B3:C4)");
    model._set("G9", "=AREAS(INDIRECT(\"nothing\"))");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "2");
    assert_eq!(model._get_text("G2"), "1");
    assert_eq!(model._get_text("G3"), "4");
    assert_eq!(model._get_text("G4"), "1");
    assert_eq!(model._get_text("G5"), "4");
    assert_eq!(model._get_text("G6"), "1");
    assert_eq!(model._get_text("G7"), "2");
    assert_eq!(model._get_text("G8"), "1");
    assert_eq!(model._get_text("G9"), "#REF!");
}

#[test]
fn isref_of_a_union() {
    let mut model = model_with_grid();
    model._set("G1", "=ISREF((B2,C2))");
    model._set("G2", "=ISREF((B2,1))");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "TRUE");
    assert_eq!(model._get_text("G2"), "FALSE");
}

// What a union shares with a reference is what each of its areas shares
#[test]
fn intersection_with_a_union() {
    let mut model = model_with_grid();
    // B3 and D3
    model._set("G1", "=SUM((B2:B5,D2:D5) B3:E3)");
    model._set("G2", "=SUM(B3:E3 (B2:B5,D2:D5))");
    // B3, B4, D3 and D4
    model._set("G3", "=SUM((B2:B5,D2:D5) (B3:E3,B4:E4))");
    // only one area is left, which is a range: B3
    model._set("G4", "=(B2:B5,D2:D5) B3:C3");
    // two are left, which is not a value
    model._set("G5", "=(B2:B5,D2:D5) B3:E3");
    // none is left
    model._set("G6", "=SUM((B2:B5,D2:D5) C2:C5)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "12");
    assert_eq!(model._get_text("G2"), "12");
    assert_eq!(model._get_text("G3"), "32");
    assert_eq!(model._get_text("G4"), "5");
    assert_eq!(model._get_text("G5"), "#VALUE!");
    assert_eq!(model._get_text("G6"), "#NULL!");
}

// A defined name can be a union, and there it needs no parentheses
#[test]
fn defined_name_that_is_a_union() {
    let mut model = model_with_grid();
    model
        .new_defined_name(DefinedNameEntry::new(
            "multi",
            "Sheet1!$B$2:$C$3,Sheet1!$D$4:$E$5",
        ))
        .unwrap();
    model
        .new_defined_name(DefinedNameEntry::new(
            "multi2",
            "(Sheet1!$B$2:$B$5,Sheet1!$E$2:$E$5)",
        ))
        .unwrap();
    model._set("G1", "=SUM(multi)");
    model._set("G2", "=AREAS(multi)");
    model._set("G3", "=multi");
    model._set("G4", "=SUM(multi C3:D4)");
    model._set("G5", "=multi C3:D4");
    model._set("G6", "=ISREF(multi)");
    model._set("G7", "=SUM(multi2)");
    model._set("G8", "=SUM((multi,multi2))");
    model._set("G9", "=AREAS((multi,multi2))");
    model._set("G10", "=multi+1");
    model.evaluate();
    // 1+2+5+6 + 11+12+15+16
    assert_eq!(model._get_text("G1"), "68");
    assert_eq!(model._get_text("G2"), "2");
    assert_eq!(model._get_text("G3"), "#VALUE!");
    // C3 and D4
    assert_eq!(model._get_text("G4"), "17");
    assert_eq!(model._get_text("G5"), "#VALUE!");
    assert_eq!(model._get_text("G6"), "TRUE");
    assert_eq!(model._get_text("G7"), "68");
    assert_eq!(model._get_text("G8"), "136");
    assert_eq!(model._get_text("G9"), "4");
    assert_eq!(model._get_text("G10"), "#VALUE!");
}

// INDEX picks an area of a union with its fourth argument
#[test]
fn index_of_a_union() {
    let mut model = model_with_grid();
    // B2:B5 is 1, 5, 9, 13 and D2:E5 starts at 3
    model._set("G1", "=INDEX((B2:B5,D2:E5),3,1,1)");
    model._set("G2", "=INDEX((B2:B5,D2:E5),3,1,2)");
    model._set("G3", "=INDEX((B2:B5,D2:E5),3,2,2)");
    // without it, the first area
    model._set("G4", "=INDEX((B2:B5,D2:E5),2,1)");
    model._set("G5", "=INDEX((B2:B5,D2:E5),2)");
    // there is no third area, and a range has only one
    model._set("G6", "=INDEX((B2:B5,D2:E5),1,1,3)");
    model._set("G7", "=INDEX(B2:B5,1,1,2)");
    model._set("G8", "=INDEX(B2:B5,2,1,1)");
    model._set("G9", "=INDEX((B2:B5,D2:E5),1,1,0)");
    // a row of the area is a range
    model._set("G10", "=SUM(INDEX((B2:B5,D2:E5),2,0,2))");
    // the column 2 is not in the first area
    model._set("G11", "=INDEX((B2:B5,D2:E5),1,2,1)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "9");
    assert_eq!(model._get_text("G2"), "11");
    assert_eq!(model._get_text("G3"), "12");
    assert_eq!(model._get_text("G4"), "5");
    assert_eq!(model._get_text("G5"), "5");
    assert_eq!(model._get_text("G6"), "#REF!");
    assert_eq!(model._get_text("G7"), "#REF!");
    assert_eq!(model._get_text("G8"), "5");
    assert_eq!(model._get_text("G9"), "#VALUE!");
    assert_eq!(model._get_text("G10"), "15");
    assert_eq!(model._get_text("G11"), "#REF!");
}

// The functions that take a list of references take a union as one of them.
// (B2:B5,D2:D5) is 1, 5, 9, 13 and 3, 7, 11, 15
#[test]
fn functions_of_a_list_of_references() {
    let mut model = model_with_grid();
    for (row, function) in [
        "SUM", "AVERAGE", "COUNT", "COUNTA", "MAX", "MIN", "PRODUCT", "MEDIAN", "STDEV.S",
        "STDEV.P", "VAR.S", "VAR.P", "AVERAGEA",
    ]
    .iter()
    .enumerate()
    {
        let row = row + 1;
        // the union, and the same areas as two arguments
        model._set(&format!("G{row}"), &format!("={function}((B2:B5,D2:D5))"));
        model._set(&format!("H{row}"), &format!("={function}(B2:B5,D2:D5)"));
        // with other arguments around it
        model._set(
            &format!("I{row}"),
            &format!("={function}(C2,(B2:B5,D2:D5),E5)"),
        );
        model._set(
            &format!("J{row}"),
            &format!("={function}(C2,B2:B5,D2:D5,E5)"),
        );
    }
    model.evaluate();
    for row in 1..=13 {
        let union = model._get_text(&format!("G{row}"));
        assert!(!union.starts_with('#'), "G{row} is {union}");
        assert_eq!(union, model._get_text(&format!("H{row}")), "row {row}");
        assert_eq!(
            model._get_text(&format!("I{row}")),
            model._get_text(&format!("J{row}")),
            "row {row}"
        );
    }
    assert_eq!(model._get_text("G1"), "64");
    assert_eq!(model._get_text("G2"), "8");
    assert_eq!(model._get_text("G3"), "8");
    assert_eq!(model._get_text("G4"), "8");
    assert_eq!(model._get_text("G5"), "15");
    assert_eq!(model._get_text("G6"), "1");
    assert_eq!(model._get_text("G8"), "8");
    assert_eq!(model._get_text("G13"), "8");
}

// A cell that is in two areas counts twice
#[test]
fn areas_that_overlap() {
    let mut model = model_with_grid();
    model._set("G1", "=COUNT((B2:B4,B3:B5))");
    model._set("G2", "=AVERAGE((B2:B4,B3:B5))");
    model._set("G3", "=PRODUCT((B2,B2,B3))");
    model._set("G4", "=LARGE((B2:B4,B3:B5),2)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "6");
    // (1+5+9 + 5+9+13)/6
    assert_eq!(model._get_text("G2"), "7");
    assert_eq!(model._get_text("G3"), "5");
    assert_eq!(model._get_text("G4"), "9");
}

// The functions of an array and a number take a union as the array
#[test]
fn functions_of_an_array() {
    let mut model = model_with_grid();
    // (B2:B5,D2:D5) is 1, 3, 5, 7, 9, 11, 13, 15, as B7:B14
    for (i, value) in [1, 5, 9, 13, 3, 7, 11, 15].iter().enumerate() {
        model._set(&format!("B{}", i + 7), &value.to_string());
    }
    for (row, (function, k)) in [
        ("LARGE", "1"),
        ("LARGE", "3"),
        ("SMALL", "1"),
        ("SMALL", "4"),
        ("PERCENTILE.INC", "0.3"),
        ("PERCENTILE.EXC", "0.3"),
        ("QUARTILE.INC", "1"),
        ("QUARTILE.EXC", "3"),
    ]
    .iter()
    .enumerate()
    {
        let row = row + 1;
        model._set(
            &format!("G{row}"),
            &format!("={function}((B2:B5,D2:D5),{k})"),
        );
        model._set(&format!("H{row}"), &format!("={function}(B7:B14,{k})"));
    }
    // k out of range is the error of the function
    model._set("G9", "=LARGE((B2:B5,D2:D5),9)");
    model.evaluate();
    for row in 1..=8 {
        let union = model._get_text(&format!("G{row}"));
        assert!(!union.starts_with('#'), "G{row} is {union}");
        assert_eq!(union, model._get_text(&format!("H{row}")), "row {row}");
    }
    assert_eq!(model._get_text("G1"), "15");
    assert_eq!(model._get_text("G2"), "11");
    assert_eq!(model._get_text("G3"), "1");
    assert_eq!(model._get_text("G4"), "7");
    assert_eq!(model._get_text("G9"), "#NUM!");
}

// What gives a union can be the argument: a name, or what a union shares
// with a reference
#[test]
fn functions_of_what_gives_a_union() {
    let mut model = model_with_grid();
    model
        .new_defined_name(DefinedNameEntry::new(
            "multi",
            "Sheet1!$B$2:$B$5,Sheet1!$D$2:$D$5",
        ))
        .unwrap();
    model._set("G1", "=AVERAGE(multi)");
    model._set("G2", "=MAX(multi)");
    model._set("G3", "=LARGE(multi,2)");
    model._set("G4", "=QUARTILE.INC(multi,4)");
    // B3:B4 and D3:D4, which is 5, 9, 7, 11
    model._set("G5", "=AVERAGE(multi B3:E4)");
    model._set("G6", "=SMALL(multi B3:E4,2)");
    model._set("G7", "=COUNT((multi,multi))");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "8");
    assert_eq!(model._get_text("G2"), "15");
    assert_eq!(model._get_text("G3"), "13");
    assert_eq!(model._get_text("G4"), "15");
    assert_eq!(model._get_text("G5"), "8");
    assert_eq!(model._get_text("G6"), "7");
    assert_eq!(model._get_text("G7"), "16");
}

// An error in a union is the error of the function
#[test]
fn functions_of_a_union_with_errors() {
    let mut model = model_with_grid();
    model.add_sheet("Other").unwrap();
    model._set("D3", "=1/0");
    model._set("G1", "=AVERAGE((B2:B5,D2:D5))");
    model._set("G2", "=LARGE((B2:B5,D2:D5),1)");
    // COUNT does not mind
    model._set("G3", "=COUNT((B2:B5,D2:D5))");
    // the areas are not in one sheet
    model._set("G4", "=AVERAGE((B2:B5,Other!A1))");
    model._set("G5", "=LARGE((B2:B5,Other!A1),1)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "#DIV/0!");
    assert_eq!(model._get_text("G2"), "#DIV/0!");
    assert_eq!(model._get_text("G3"), "7");
    assert_eq!(model._get_text("G4"), "#VALUE!");
    assert_eq!(model._get_text("G5"), "#VALUE!");
}
