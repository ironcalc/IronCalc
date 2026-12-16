import test from 'ava'

import {
  UserModel,
  Model,
  CellType,
  columnNameFromNumber,
  columnNumberFromName,
  quoteName,
  getAllTimezones,
  getSupportedLocales,
} from '../index.js';

test('User Model smoke test', (t) => {
  const model = new UserModel("Workbook1", "en", "UTC", "en");

  model.setUserInput(0, 1, 1, "=1+1");
  t.is(model.getFormattedCellValue(0, 1, 1), '2');
});


test('Raw API smoke test', (t) => {
  const model = new Model("Workbook1", "en", "UTC", "en");

  model.setUserInput(0, 1, 1, "=1+1");
  model.evaluate();
  t.is(model.getFormattedCellValue(0, 1, 1), '2');
});

test('constructor arguments are optional', (t) => {
  const model = new UserModel("Workbook1");
  model.setUserInput(0, 1, 1, "=2*3");
  t.is(model.getFormattedCellValue(0, 1, 1), '6');
});

test('cell types', (t) => {
  const model = new UserModel("Workbook1");
  model.setUserInput(0, 1, 1, "42");
  model.setUserInput(0, 1, 2, "Hello");
  model.setUserInput(0, 1, 3, "true");
  t.is(model.getCellType(0, 1, 1), CellType.Number);
  t.is(model.getCellType(0, 1, 2), CellType.Text);
  t.is(model.getCellType(0, 1, 3), CellType.LogicalValue);
});

test('raw cell values', (t) => {
  const model = new Model("Workbook1");
  model.updateCellWithNumber(0, 1, 1, 3.5);
  model.updateCellWithText(0, 1, 2, "Hello");
  model.updateCellWithBool(0, 1, 3, true);
  model.updateCellWithFormula(0, 1, 4, "=A1*2");
  model.evaluate();
  t.is(model.getCellValue(0, 1, 1), 3.5);
  t.is(model.getCellValue(0, 1, 2), "Hello");
  t.is(model.getCellValue(0, 1, 3), true);
  t.is(model.getCellValue(0, 1, 4), 7);
  t.is(model.getCellValueByRef("Sheet1!A1"), 3.5);
  t.is(model.getCellFormula(0, 1, 4), "=A1*2");
  t.is(model.getCellValue(0, 2, 1), null);
  t.true(model.isEmptyCell(0, 2, 1));
});

test('styles', (t) => {
  const model = new UserModel("Workbook1");
  model.updateRangeStyle(0, 1, 1, 2, 2, "font.b", "true");
  const style = model.getCellStyle(0, 1, 1);
  t.true(style.font.b);

  model.setAreaWithBorder(0, 1, 1, 2, 2, {
    item: { style: "thin", color: "#FF0000" },
    type: "All",
  });
  t.deepEqual(model.getCellStyle(0, 1, 1).border.top, {
    style: "thin",
    color: "#FF0000",
  });
});

test('named styles', (t) => {
  const model = new UserModel("Workbook1");
  const style = model.getCellStyle(0, 1, 1);
  style.font.i = true;
  model.createNamedStyle("italics", style, null);
  t.true(model.getNamedStyleList().includes("italics"));
  t.true(model.getNamedStyle("italics").font.i);
});

test('defined names', (t) => {
  const model = new UserModel("Workbook1");
  model.newDefinedName({ name: "myname", formula: "Sheet1!$A$1" });
  model.newDefinedName({ name: "localname", scope: 0, formula: "Sheet1!$B$2" });
  const names = model.getDefinedNameList();
  t.is(names.length, 2);
  t.is(names[0].name, "myname");
  t.is(names[0].formula, "Sheet1!$A$1");
  // a global name has no scope property (not even null)
  t.false("scope" in names[0]);
  t.is(names[1].name, "localname");
  t.is(names[1].scope, 0);
  t.false(names[0].hidden);
  t.is(names[0].comment, "");

  // hidden names
  model.newDefinedName({ name: "secret", formula: "Sheet1!$C$3", hidden: true });
  t.true(model.getDefinedNameList()[2].hidden);
  // update replaces every field: hidden goes back to its default
  model.updateDefinedName("secret", null, { name: "secret", formula: "Sheet1!$C$3" });
  t.false(model.getDefinedNameList()[2].hidden);

  // comments
  model.newDefinedName({ name: "rate", formula: "Sheet1!$D$4", comment: "Tax rate" });
  t.is(model.getDefinedNameList()[3].comment, "Tax rate");
  model.updateDefinedName("rate", null, { name: "rate", formula: "Sheet1!$D$4", comment: "VAT" });
  t.is(model.getDefinedNameList()[3].comment, "VAT");
  t.throws(() => model.newDefinedName({ name: "long", formula: "Sheet1!$E$5", comment: "x".repeat(256) }));
});

test('named functions', (t) => {
  const model = new UserModel("Workbook1");
  model.newNamedFunction({
    name: "PROFIT",
    formula: "(revenue - cost) / revenue",
    parameters: [{ name: "revenue", description: "Total revenue" }, { name: "cost" }],
    description: "Profit margin",
  });
  model.setUserInput(0, 1, 1, "=PROFIT(200, 50)");
  t.is(model.getFormattedCellValue(0, 1, 1), "0.75");
  const functions = model.getNamedFunctionList();
  t.is(functions.length, 1);
  t.is(functions[0].name, "PROFIT");
  // a workbook function has no scope property
  t.false("scope" in functions[0]);
  t.is(functions[0].description, "Profit margin");
  t.false(functions[0].hidden);
  t.is(functions[0].formula, "(revenue-cost)/revenue");
  t.deepEqual(functions[0].parameters, [
    { name: "revenue", description: "Total revenue", optional: false },
    { name: "cost", description: "", optional: false },
  ]);
  t.is(model.namedFunctionUsageCount("PROFIT", null), 1);

  // a LAMBDA defined name is a named function
  model.newDefinedName({ name: "Twice", formula: "=LAMBDA(x, 2*x)" });
  t.is(model.getDefinedNameList().length, 0);
  t.is(model.getNamedFunctionList()[1].formula, "2*x");

  // a hidden function is called like any other
  model.newNamedFunction({ name: "THRICE", formula: "3*x", parameters: [{ name: "x" }], hidden: true });
  model.setUserInput(0, 2, 1, "=THRICE(2)");
  t.is(model.getFormattedCellValue(0, 2, 1), "6");
  t.true(model.getNamedFunctionList()[2].hidden);

  // the check reports problems field by field
  const check = model.checkNamedFunction({ name: "profit", formula: "revenue - price", parameters: [{ name: "revenue" }] });
  t.is(check.name, "A function or defined name called PROFIT already exists.");
  t.deepEqual(check.formula, ['"price" isn\'t an argument. Add it above or check the spelling.']);
  const ok = model.checkNamedFunction({ name: "profit", formula: "revenue", parameters: [{ name: "revenue" }] }, "PROFIT", null);
  t.is(ok.name, null);
  t.deepEqual(ok.formula, []);

  // update renames in the cells, delete leaves #NAME?
  model.updateNamedFunction("PROFIT", null, { name: "MARGIN", formula: "(revenue - cost) / revenue", parameters: [{ name: "revenue" }, { name: "cost" }] });
  t.is(model.getCellContent(0, 1, 1), "=MARGIN(200,50)");
  model.deleteNamedFunction("MARGIN", null);
  t.is(model.getFormattedCellValue(0, 1, 1), "#NAME?");
  t.throws(() => model.newNamedFunction({ name: "SUM", formula: "1" }));
});

test('conditional formatting', (t) => {
  const model = new UserModel("Workbook1");
  model.addConditionalFormatting(0, "A1:B10", {
    type: "CellIs",
    operator: "GreaterThan",
    formula: "5",
    formula2: null,
    format: { fill: { color: "#FF0000" } },
    stop_if_true: false,
  });
  const rules = model.getConditionalFormattingList(0);
  t.is(rules.length, 1);
  t.is(rules[0].cf_rule.type, "CellIs");
  t.deepEqual(model.getDxfForConditionalFormatting(0, 0).fill, {
    color: "#FF0000",
  });
});

test('sheets', (t) => {
  const model = new UserModel("Workbook1");
  model.newSheet();
  model.renameSheet(1, "Data");
  model.setSheetColor(1, "#00FF00");
  const sheets = model.getWorksheetsProperties();
  t.is(sheets.length, 2);
  t.is(sheets[1].name, "Data");
  t.is(sheets[1].color, "#00FF00");
});

test('undo redo', (t) => {
  const model = new UserModel("Workbook1");
  t.false(model.canUndo());
  model.setUserInput(0, 1, 1, "42");
  t.true(model.canUndo());
  model.undo();
  t.is(model.getFormattedCellValue(0, 1, 1), "");
  t.true(model.canRedo());
  model.redo();
  t.is(model.getFormattedCellValue(0, 1, 1), "42");
});

test('bytes roundtrip', (t) => {
  const model = new UserModel("Workbook1");
  model.setUserInput(0, 1, 1, "=6*7");
  const clone = UserModel.fromBytes(model.toBytes());
  t.is(clone.getFormattedCellValue(0, 1, 1), "42");
});

test('collaboration diffs', (t) => {
  const model = new UserModel("Workbook1");
  const peer = UserModel.fromBytes(model.toBytes());
  model.setUserInput(0, 1, 1, "=6*7");
  peer.applyExternalDiffs(model.flushSendQueue());
  t.is(peer.getFormattedCellValue(0, 1, 1), "42");
});

test('theme colors', (t) => {
  const model = new UserModel("Workbook1");
  model.setSheetColor(0, [4, 0.2]);
  const sheets = model.getWorksheetsProperties();
  t.deepEqual(sheets[0].color, [4, 0.2]);
  t.regex(model.resolveColor([4, 0.2]), /^#[0-9A-F]{6}$/i);
  t.is(model.resolveColor(null), "");
  t.throws(() => model.setSheetColor(0, "#ZZZ"));
});

test('utility functions', (t) => {
  t.is(columnNameFromNumber(28), "AB");
  t.is(columnNumberFromName("AB"), 28);
  t.is(quoteName("My Sheet"), "'My Sheet'");
  t.true(getAllTimezones().includes("Europe/Berlin"));
  t.true(getSupportedLocales().includes("en"));
});

test('cell links', (t) => {
  const model = new UserModel("Workbook1");
  const external = { type: "External", target: "https://www.ironcalc.com/", tooltip: null };
  const internal = { type: "Internal", location: "Sheet1!A30", tooltip: "Jump!" };

  t.is(model.getCellLink(0, 2, 2), null);

  model.setCellLink(0, 2, 2, external);
  t.deepEqual(model.getCellLink(0, 2, 2), external);

  // tooltip is optional
  model.setCellLink(0, 5, 1, { type: "Internal", location: "Sheet1!A30", tooltip: "Jump!" });
  t.deepEqual(model.getLinks(0), [
    { row: 2, column: 2, dynamic: false, ...external },
    { row: 5, column: 1, dynamic: false, ...internal },
  ]);

  model.undo();
  model.undo();
  t.is(model.getCellLink(0, 2, 2), null);
  model.redo();
  t.deepEqual(model.getCellLink(0, 2, 2), external);

  model.deleteCellLink(0, 2, 2);
  t.is(model.getCellLink(0, 2, 2), null);

  t.throws(() => model.setCellLink(0, 0, 1, external));
});

test('cell links raw model', (t) => {
  const model = new Model("Workbook1");
  const external = { type: "External", target: "mailto:hello@ironcalc.com", tooltip: null };
  model.setCellLink(0, 1, 1, { type: "External", target: "mailto:hello@ironcalc.com" });
  t.deepEqual(model.getCellLink(0, 1, 1), external);
  t.deepEqual(model.getLinks(0), [{ row: 1, column: 1, dynamic: false, ...external }]);
  model.deleteCellLink(0, 1, 1);
  t.is(model.getCellLink(0, 1, 1), null);
});

test('cell link label and style are one undo step', (t) => {
  const model = new UserModel("Workbook1");
  model.setCellLink(0, 2, 2, { type: "External", target: "https://www.ironcalc.com/" }, "IronCalc");
  t.is(model.getFormattedCellValue(0, 2, 2), "IronCalc");
  t.true(model.getCellStyle(0, 2, 2).font.u);

  // one undo reverts the link, the content and the style together
  model.undo();
  t.is(model.getCellLink(0, 2, 2), null);
  t.is(model.getFormattedCellValue(0, 2, 2), "");
  t.falsy(model.getCellStyle(0, 2, 2).font.u);
  t.false(model.canUndo());

  // one redo restores everything
  model.redo();
  t.is(model.getFormattedCellValue(0, 2, 2), "IronCalc");
  t.true(model.getCellStyle(0, 2, 2).font.u);
  t.deepEqual(model.getCellLink(0, 2, 2), {
    type: "External",
    target: "https://www.ironcalc.com/",
    tooltip: null,
  });
});

test('date system', (t) => {
  const model = new UserModel("Workbook1", "en", "UTC", "en");
  t.is(model.getDateSystem(), "IronCalc");
  model.setUserInput(0, 1, 1, "=YEAR(0)");
  t.is(model.getFormattedCellValue(0, 1, 1), "1899");
  // The values do not change, their meaning does
  model.setDateSystem("Excel1904");
  t.is(model.getDateSystem(), "Excel1904");
  t.is(model.getFormattedCellValue(0, 1, 1), "1904");
  model.undo();
  t.is(model.getDateSystem(), "IronCalc");
  t.throws(() => model.setDateSystem("Excel2000"));

  const raw = new Model("Workbook1", "en", "UTC", "en");
  raw.setDateSystem("Excel1900");
  t.is(raw.getDateSystem(), "Excel1900");
});

test('paste from clipboard takes object and Map data', (t) => {
  const model = new UserModel("Workbook1");
  model.setUserInput(0, 1, 1, "7");
  model.setUserInput(0, 1, 2, "=A1*2");
  model.setSelectedRange(1, 1, 1, 2);
  const clipboard = model.copyToClipboard();

  // As returned by copyToClipboard: object with string keys
  model.setSelectedCell(3, 3);
  model.pasteFromClipboard(clipboard.sheet, clipboard.range, clipboard.data, false);
  t.is(model.getFormattedCellValue(0, 3, 3), "7");
  t.is(model.getFormattedCellValue(0, 3, 4), "14");

  // Through JSON (the system clipboard)
  const data = JSON.parse(JSON.stringify(clipboard.data));
  model.setSelectedCell(5, 3);
  model.pasteFromClipboard(clipboard.sheet, clipboard.range, data, false);
  t.is(model.getFormattedCellValue(0, 5, 4), "14");

  // As the web app passes it to the wasm binding: Maps with number keys
  const map = new Map(
    Object.entries(clipboard.data).map(([row, cells]) => [
      Number(row),
      new Map(Object.entries(cells).map(([column, cell]) => [Number(column), cell])),
    ]),
  );
  model.setSelectedCell(7, 3);
  model.pasteFromClipboard(clipboard.sheet, clipboard.range, map, false);
  t.is(model.getFormattedCellValue(0, 7, 3), "7");
  t.is(model.getFormattedCellValue(0, 7, 4), "14");
});
