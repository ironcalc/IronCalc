import test from 'node:test';
import assert from 'node:assert'
import { Model } from "../pkg-nodejs/wasm.js";

const DEFAULT_ROW_HEIGHT = 25;

test('Frozen rows and columns', () => {
    let model = new Model('Workbook1', 'en', 'UTC', 'en');
    assert.strictEqual(model.getFrozenRowsCount(0), 0);
    assert.strictEqual(model.getFrozenColumnsCount(0), 0);

    model.setFrozenColumnsCount(0, 4);
    model.setFrozenRowsCount(0, 3)

    assert.strictEqual(model.getFrozenRowsCount(0), 3);
    assert.strictEqual(model.getFrozenColumnsCount(0), 4);
});

test('Row height', () => {
    let model = new Model('Workbook1', 'en', 'UTC', 'en');
    assert.strictEqual(model.getRowHeight(0, 3), DEFAULT_ROW_HEIGHT);

    model.setRowsHeight(0, 3, 3, 32);
    assert.strictEqual(model.getRowHeight(0, 3), 32);

    model.undo();
    assert.strictEqual(model.getRowHeight(0, 3), DEFAULT_ROW_HEIGHT);

    model.redo();
    assert.strictEqual(model.getRowHeight(0, 3), 32);

    model.setRowsHeight(0, 3, 3, 320);
    assert.strictEqual(model.getRowHeight(0, 3), 320);
});

test('Row and column sizes', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    assert.deepStrictEqual(model.getRowSizes(0), { default_size: 25, runs: [] });
    assert.deepStrictEqual(model.getColumnSizes(0), { default_size: 90, runs: [] });

    model.setRowsHeight(0, 3, 4, 40);
    model.setRowsHidden(0, 6, 6, true);
    model.setColumnsWidth(0, 2, 3, 120);
    model.setColumnsHidden(0, 5, 5, true);

    assert.deepStrictEqual(model.getRowSizes(0), {
        default_size: 25,
        runs: [
            { first: 3, last: 3, size: 40 },
            { first: 4, last: 4, size: 40 },
            { first: 6, last: 6, size: 0 },
        ],
    });
    const columns = model.getColumnSizes(0);
    assert.strictEqual(columns.default_size, 90);
    // The engine keeps one record per column
    assert.deepStrictEqual(columns.runs, [
        { first: 2, last: 2, size: 120 },
        { first: 3, last: 3, size: 120 },
        { first: 5, last: 5, size: 0 },
    ]);
    // The runs agree with the per-row and per-column queries
    for (let i = 1; i <= 8; i += 1) {
        const row = model.getRowSizes(0).runs.find((r) => r.first <= i && i <= r.last);
        assert.strictEqual(row ? row.size : 25, model.getRowHeight(0, i));
        const column = columns.runs.find((c) => c.first <= i && i <= c.last);
        assert.strictEqual(column ? column.size : 90, model.getColumnWidth(0, i));
    }

    assert.throws(() => model.getRowSizes(3));
});

test('Evaluates correctly', (t) => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 1, 1, "23");
    model.setUserInput(0, 1, 2, "=A1*3+1");

    const result = model.getFormattedCellValue(0, 1, 2);
    assert.strictEqual(result, "70");
});

const DEFAULT_STYLE = {
    num_fmt: 'general',
    fill: { },
    font: { sz: 12, name: 'Inter', family: 2, scheme: 'minor' },
    border: {},
    quote_prefix: false,
};

test('Styles work', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    let extended = model.getCellStyle(0, 1, 1);
    assert.deepEqual(extended.style, DEFAULT_STYLE);
    assert.strictEqual(extended.icon, undefined);
    assert.strictEqual(extended.data_bar, undefined);
    assert.strictEqual(extended.custom_icon, undefined);

    model.setUserInput(0, 1, 1, "'=1+1");
    extended = model.getCellStyle(0, 1, 1);
    assert.deepEqual(extended.style, { ...DEFAULT_STYLE, quote_prefix: true });
});

test("Add sheets", (t) => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.newSheet();
    model.renameSheet(1, "NewName");
    let props = model.getWorksheetsProperties();
    assert.deepEqual(props, [{
        name: 'Sheet1',
        sheet_id: 1,
        state: 'visible'
    },
    {
        name: 'NewName',
        sheet_id: 2,
        state: 'visible'
    }
    ]);
});

test("invalid sheet index throws an exception", () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    assert.throws(() => {
        model.setRowsHeight(1, 1, 1, 100);
    }, {
        name: 'Error',
        message: 'Invalid sheet index',
    });
});

test("invalid column throws an exception", () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    assert.throws(() => {
        model.setRowsHeight(0, -1, 0, 100);
    }, {
        name: 'Error',
        message: "Row number '-1' is not valid.",
    });
});

test("floating column numbers get truncated", () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setRowsHeight(0.8, 5.2, 5.5, 125);

    assert.strictEqual(model.getRowHeight(0.11, 5.99), 125);
    assert.strictEqual(model.getRowHeight(0, 5), 125);
});

test("autofill", () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 1, 1, "23");
    model.autoFillRows({sheet: 0, row: 1, column: 1, width: 1, height: 1}, 2);

    const result = model.getFormattedCellValue(0, 2, 1);
    assert.strictEqual(result, "23");
});

test("format painter", () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.updateRangeStyle({sheet: 0, row: 1, column: 1, width: 1, height: 1}, "font.b", "true");
    model.setSelectedCell(1, 3);
    model.paintFormat({sheet: 0, row: 1, column: 1, width: 1, height: 1});

    assert.strictEqual(model.getCellStyle(0, 1, 3).style.font.b, true);
});

test('insertRows shifts cells', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 1, 1, '42');
    model.insertRows(0, 1, 1);

    assert.strictEqual(model.getCellContent(0, 1, 1), '');
    assert.strictEqual(model.getCellContent(0, 2, 1), '42');
});

test('insertColumns shifts cells', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 1, 1, 'A');
    model.setUserInput(0, 1, 2, 'B');

    model.insertColumns(0, 2, 1);

    assert.strictEqual(model.getCellContent(0, 1, 2), '');
    assert.strictEqual(model.getCellContent(0, 1, 3), 'B');
});

test('deleteRows removes cells', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 1, 1, '1');
    model.setUserInput(0, 2, 1, '2');

    model.deleteRows(0, 1, 1);

    assert.strictEqual(model.getCellContent(0, 1, 1), '2');
    assert.strictEqual(model.getCellContent(0, 2, 1), '');
});

test('deleteColumns removes cells', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 1, 1, 'A');
    model.setUserInput(0, 1, 2, 'B');

    model.deleteColumns(0, 1, 1);

    assert.strictEqual(model.getCellContent(0, 1, 1), 'B');
    assert.strictEqual(model.getCellContent(0, 1, 2), '');
});

test("move rows", () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 3, 5, "=G3");
    model.setUserInput(0, 4, 5, "=G4");
    model.setUserInput(0, 5, 5, "=SUM(G3:J3)");
    model.setUserInput(0, 6, 5, "=SUM(G3:G3)");
    model.setUserInput(0, 7, 5, "=SUM(G4:G4)");
    model.evaluate();

    model.moveRows(0, 3, 1, 1);
    model.evaluate();

    assert.strictEqual(model.getCellContent(0, 3, 5), "=G3");
    assert.strictEqual(model.getCellContent(0, 4, 5), "=G4");
    assert.strictEqual(model.getCellContent(0, 5, 5), "=SUM(G4:J4)");
    assert.strictEqual(model.getCellContent(0, 6, 5), "=SUM(G4:G4)");
    assert.strictEqual(model.getCellContent(0, 7, 5), "=SUM(G3:G3)");
});

test("move columns", () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 3, 5, "=G3");
    model.setUserInput(0, 4, 5, "=H3");
    model.setUserInput(0, 5, 5, "=SUM(G3:J7)");
    model.setUserInput(0, 6, 5, "=SUM(G3:G7)");
    model.setUserInput(0, 7, 5, "=SUM(H3:H7)");
    model.evaluate();

    model.moveColumns(0, 7, 1, 1);
    model.evaluate();

    assert.strictEqual(model.getCellContent(0, 3, 5), "=H3");
    assert.strictEqual(model.getCellContent(0, 4, 5), "=G3");
    assert.strictEqual(model.getCellContent(0, 5, 5), "=SUM(H3:J7)");
    assert.strictEqual(model.getCellContent(0, 6, 5), "=SUM(H3:H7)");
    assert.strictEqual(model.getCellContent(0, 7, 5), "=SUM(G3:G7)");
});

test('Cell links', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    assert.strictEqual(model.getCellLink(0, 2, 2), undefined);

    model.setCellLink(0, 2, 2, { type: "External", target: "https://www.ironcalc.com/" });
    const link = model.getCellLink(0, 2, 2);
    assert.strictEqual(link.type, "External");
    assert.strictEqual(link.target, "https://www.ironcalc.com/");

    model.setCellLink(0, 5, 1, { type: "Internal", location: "Sheet1!A30", tooltip: "Jump!" });
    const links = model.getLinks(0);
    assert.strictEqual(links.length, 2);
    assert.strictEqual(links[0].row, 2);
    assert.strictEqual(links[0].column, 2);
    assert.strictEqual(links[0].target, "https://www.ironcalc.com/");
    assert.strictEqual(links[1].row, 5);
    assert.strictEqual(links[1].column, 1);
    assert.strictEqual(links[1].location, "Sheet1!A30");
    assert.strictEqual(links[1].tooltip, "Jump!");

    // links are undoable
    model.undo();
    model.undo();
    assert.strictEqual(model.getCellLink(0, 2, 2), undefined);
    model.redo();
    assert.strictEqual(model.getCellLink(0, 2, 2).target, "https://www.ironcalc.com/");

    model.deleteCellLink(0, 2, 2);
    assert.strictEqual(model.getCellLink(0, 2, 2), undefined);

    // invalid cell
    assert.throws(() => model.setCellLink(0, 0, 1, { type: "External", target: "https://x" }));
});

test('Cell link label and style are one undo step', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setCellLink(0, 2, 2, { type: "External", target: "https://www.ironcalc.com/" }, "IronCalc");
    assert.strictEqual(model.getFormattedCellValue(0, 2, 2), "IronCalc");
    assert.strictEqual(model.getCellStyle(0, 2, 2).style.font.u, true);

    // one undo reverts the link, the content and the style together
    model.undo();
    assert.strictEqual(model.getCellLink(0, 2, 2), undefined);
    assert.strictEqual(model.getFormattedCellValue(0, 2, 2), "");
    assert.ok(!model.getCellStyle(0, 2, 2).style.font.u);
    assert.strictEqual(model.canUndo(), false);

    // one redo restores everything
    model.redo();
    assert.strictEqual(model.getFormattedCellValue(0, 2, 2), "IronCalc");
    assert.strictEqual(model.getCellStyle(0, 2, 2).style.font.u, true);
    assert.strictEqual(model.getCellLink(0, 2, 2).target, "https://www.ironcalc.com/");
});

test('Named functions', () => {
    let model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.newNamedFunction({
        name: "PROFIT",
        formula: "(revenue - cost) / revenue",
        parameters: [{ name: "revenue", description: "Total revenue" }, { name: "cost" }],
        description: "Profit margin",
    });
    model.setUserInput(0, 1, 1, "=PROFIT(200, 50)");
    assert.strictEqual(model.getFormattedCellValue(0, 1, 1), "0.75");
    const functions = model.getNamedFunctionList();
    assert.strictEqual(functions.length, 1);
    assert.strictEqual(functions[0].name, "PROFIT");
    assert.strictEqual(functions[0].formula, "(revenue-cost)/revenue");
    assert.deepStrictEqual(functions[0].parameters, [
        { name: "revenue", description: "Total revenue", optional: false },
        { name: "cost", description: "", optional: false },
    ]);
    assert.strictEqual(model.namedFunctionUsageCount("PROFIT", undefined), 1);

    const check = model.checkNamedFunction({ name: "profit", formula: "revenue - price", parameters: [{ name: "revenue" }] });
    assert.strictEqual(check.name, "A function or defined name called PROFIT already exists.");
    assert.deepStrictEqual(check.formula, ['"price" isn\'t an argument. Add it above or check the spelling.']);
    const ok = model.checkNamedFunction({ name: "profit", formula: "revenue", parameters: [{ name: "revenue" }] }, "PROFIT", undefined);
    assert.strictEqual(ok.name, undefined);

    model.updateNamedFunction("PROFIT", undefined, { name: "MARGIN", formula: "(revenue - cost) / revenue", parameters: [{ name: "revenue" }, { name: "cost" }] });
    assert.strictEqual(model.getCellContent(0, 1, 1), "=MARGIN(200,50)");
    model.undo();
    assert.strictEqual(model.getCellContent(0, 1, 1), "=PROFIT(200,50)");
    assert.strictEqual(model.getNamedFunctionList()[0].hidden, false);
    model.deleteNamedFunction("PROFIT", undefined);
    assert.strictEqual(model.getFormattedCellValue(0, 1, 1), "#NAME?");

    // A hidden function is called like any other
    model.newNamedFunction({ name: "TWICE", formula: "2*x", parameters: [{ name: "x" }], hidden: true });
    model.setUserInput(0, 2, 1, "=TWICE(21)");
    assert.strictEqual(model.getFormattedCellValue(0, 2, 1), "42");
    assert.strictEqual(model.getNamedFunctionList()[0].hidden, true);
});

test('Merged cells', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 2, 2, "5");
    model.setUserInput(0, 3, 3, "hello");

    // merging a range where more than one cell has content fails
    assert.throws(
        () => model.mergeCells({ sheet: 0, row: 2, column: 2, width: 2, height: 2 }),
        /more than one cell has content/,
    );
    assert.deepEqual(model.getMergedCells(0), []);

    // with a single cell with content, its content moves to the anchor
    model.setUserInput(0, 2, 2, "");
    model.mergeCells({ sheet: 0, row: 2, column: 2, width: 2, height: 2 });
    assert.deepEqual(model.getMergedCells(0), [{ row: 2, column: 2, width: 2, height: 2 }]);
    assert.strictEqual(model.getFormattedCellValue(0, 2, 2), "hello");
    assert.strictEqual(model.getFormattedCellValue(0, 3, 3), "");
    // covered cells cannot be edited
    assert.throws(() => model.setUserInput(0, 3, 3, "42"));

    model.undo();
    assert.deepEqual(model.getMergedCells(0), []);
    assert.strictEqual(model.getFormattedCellValue(0, 2, 2), "");
    assert.strictEqual(model.getFormattedCellValue(0, 3, 3), "hello");

    model.redo();
    model.unmergeCells({ sheet: 0, row: 1, column: 1, width: 10, height: 10 });
    assert.deepEqual(model.getMergedCells(0), []);
    model.setUserInput(0, 3, 3, "42");
    assert.strictEqual(model.getFormattedCellValue(0, 3, 3), "42");
});

test('Merge cells variants', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');

    // merge & center: merging and centering are a single undo step
    model.setUserInput(0, 2, 2, "5");
    model.mergeCellsCenter({ sheet: 0, row: 2, column: 2, width: 2, height: 2 });
    assert.deepEqual(model.getMergedCells(0), [{ row: 2, column: 2, width: 2, height: 2 }]);
    assert.strictEqual(model.getCellStyle(0, 2, 2).style.alignment.horizontal, "center");
    model.undo();
    assert.deepEqual(model.getMergedCells(0), []);
    assert.strictEqual(model.getCellStyle(0, 2, 2).style.alignment, undefined);
    model.undo();

    // merge across: one merged cell per row, a single undo step
    model.mergeCellsAcross({ sheet: 0, row: 2, column: 2, width: 2, height: 3 });
    assert.deepEqual(model.getMergedCells(0), [
        { row: 2, column: 2, width: 2, height: 1 },
        { row: 3, column: 2, width: 2, height: 1 },
        { row: 4, column: 2, width: 2, height: 1 },
    ]);
    model.undo();
    assert.deepEqual(model.getMergedCells(0), []);

    // merge down: one merged cell per column, a single undo step
    model.mergeCellsDown({ sheet: 0, row: 2, column: 2, width: 2, height: 3 });
    assert.deepEqual(model.getMergedCells(0), [
        { row: 2, column: 2, width: 1, height: 3 },
        { row: 2, column: 3, width: 1, height: 3 },
    ]);
    model.undo();
    assert.deepEqual(model.getMergedCells(0), []);
});

test('Cells block', () => {
    let model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 1, 1, 'hello');
    model.setUserInput(0, 2, 2, '=1+1');
    model.updateRangeStyle({ sheet: 0, row: 2, column: 1, width: 1, height: 1 }, 'fill.fg_color', '#FF0000');

    // A1:B2
    const block = model.getCellsBlock(0, 1, 1, 2, 2);
    assert.strictEqual(block.row, 1);
    assert.strictEqual(block.column, 1);
    assert.strictEqual(block.width, 2);
    assert.strictEqual(block.height, 2);
    // A1, B1, B2 are plain and share a style; A2 has its own
    assert.strictEqual(block.styles.length, 2);
    assert.strictEqual(block.style_indices.length, 4);
    assert.strictEqual(block.style_indices[0], block.style_indices[1]);
    assert.strictEqual(block.style_indices[1], block.style_indices[3]);
    assert.notStrictEqual(block.style_indices[2], block.style_indices[0]);
    const a2 = block.styles[block.style_indices[2]];
    assert.strictEqual(a2.style.fill.color, '#FF0000');
    assert.deepStrictEqual(a2, model.getCellStyle(0, 2, 1));
    assert.deepStrictEqual(block.texts, [
        { row: 1, column: 1, text: 'hello', cell_type: 2 },
        { row: 2, column: 2, text: '2', cell_type: 1 },
    ]);
    assert.deepStrictEqual(block.fills, [
        { row: 1, column: 1, width: 2, color: '' },
        { row: 2, column: 1, width: 1, color: '#FF0000' },
        { row: 2, column: 2, width: 1, color: '' },
    ]);

    assert.throws(() => model.getCellsBlock(0, 1, 1, 0, 1));
    assert.throws(() => model.getCellsBlock(3, 1, 1, 1, 1));
});

test('date system', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    assert.strictEqual(model.getDateSystem(), 'IronCalc');
    model.setUserInput(0, 1, 1, '=YEAR(0)');
    model.evaluate();
    assert.strictEqual(model.getFormattedCellValue(0, 1, 1), '1899');

    // The values do not change, their meaning does
    model.setDateSystem('Excel1904');
    assert.strictEqual(model.getDateSystem(), 'Excel1904');
    assert.strictEqual(model.getFormattedCellValue(0, 1, 1), '1904');

    model.undo();
    assert.strictEqual(model.getDateSystem(), 'IronCalc');
    assert.strictEqual(model.getFormattedCellValue(0, 1, 1), '1899');
    model.redo();
    assert.strictEqual(model.getDateSystem(), 'Excel1904');

    assert.throws(() => model.setDateSystem('Excel2000'));
    assert.strictEqual(model.getDateSystem(), 'Excel1904');

    // It is saved with the workbook
    const model2 = Model.fromBytes(model.toBytes(), 'en');
    assert.strictEqual(model2.getDateSystem(), 'Excel1904');
});

test('focus on open', () => {
    let model = new Model('Workbook1', 'en', 'UTC', 'en');
    assert.strictEqual(model.getFocusOnOpen(), undefined);
    model.newSheet();
    model.setFocusOnOpen(1, 5, 3);
    assert.deepStrictEqual(model.getFocusOnOpen(), { sheet: 1, row: 5, column: 3 });
    assert.throws(() => model.setFocusOnOpen(7, 1, 1));

    // The workbook opens on that cell
    model = Model.fromBytes(model.toBytes(), 'en');
    assert.deepStrictEqual(Array.from(model.getSelectedCell()), [1, 5, 3]);

    model.clearFocusOnOpen();
    assert.strictEqual(model.getFocusOnOpen(), undefined);
    model = Model.fromBytes(model.toBytes(), 'en');
    assert.deepStrictEqual(Array.from(model.getSelectedCell()), [0, 1, 1]);
});

test('Typed setters keep text as text, through undo and redo', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    const texts = ["001", "=1+1", "3/4"];
    texts.forEach((text, index) => model.setCellText(0, index + 1, 1, text));
    texts.forEach((text, index) => {
        assert.strictEqual(model.getCellType(0, index + 1, 1), 2);
        assert.strictEqual(model.getFormattedCellValue(0, index + 1, 1), text);
    });

    texts.forEach(() => model.undo());
    texts.forEach((_, index) => assert.strictEqual(model.getCellContent(0, index + 1, 1), ''));
    assert.strictEqual(model.canUndo(), false);

    texts.forEach(() => model.redo());
    texts.forEach((text, index) => {
        assert.strictEqual(model.getCellType(0, index + 1, 1), 2);
        assert.strictEqual(model.getFormattedCellValue(0, index + 1, 1), text);
    });
});

test('Typed setters store numbers and booleans as they are', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    const numbers = [42, -3.5, 0.000001, 123456789.125, 1e20];
    numbers.forEach((number, index) => model.setCellNumber(0, index + 1, 1, number));
    model.setCellBoolean(0, 1, 2, true);
    model.setCellBoolean(0, 2, 2, false);
    model.setCellsBatch(0, [{ row: 3, column: 2, kind: "formula", value: "=AND(B1,NOT(B2))" }]);

    numbers.forEach((number, index) => {
        assert.strictEqual(model.getCellType(0, index + 1, 1), 1);
        assert.strictEqual(Number(model.getCellContent(0, index + 1, 1)), number);
    });
    assert.strictEqual(model.getCellType(0, 1, 2), 4);
    assert.strictEqual(model.getFormattedCellValue(0, 1, 2), "TRUE");
    assert.strictEqual(model.getFormattedCellValue(0, 2, 2), "FALSE");
    assert.strictEqual(model.getFormattedCellValue(0, 3, 2), "TRUE");
});

test('Typed setters keep the style of the cell', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.updateRangeStyle({ sheet: 0, row: 1, column: 1, width: 1, height: 3 }, "font.b", "true");
    model.updateRangeStyle({ sheet: 0, row: 1, column: 1, width: 1, height: 1 }, "num_fmt", "0.00");
    model.setCellNumber(0, 1, 1, 3);
    model.setCellText(0, 2, 1, "001");
    model.setCellBoolean(0, 3, 1, true);

    assert.strictEqual(model.getFormattedCellValue(0, 1, 1), "3.00");
    assert.strictEqual(model.getCellStyle(0, 1, 1).style.num_fmt, "0.00");
    for (let row = 1; row <= 3; row += 1) {
        assert.strictEqual(model.getCellStyle(0, row, 1).style.font.b, true);
    }
    // A text that would read as a number gets a quote prefix, which undo takes away
    assert.strictEqual(model.getCellStyle(0, 2, 1).style.quote_prefix, true);
    model.undo();
    model.undo();
    assert.strictEqual(model.getCellStyle(0, 2, 1).style.quote_prefix, false);
    assert.strictEqual(model.getCellStyle(0, 2, 1).style.font.b, true);
});

test('setCellsBatch sets cells like setUserInput, as one undo step', () => {
    const cells = [];
    for (let row = 1; row <= 2000; row += 1) {
        cells.push({ row, column: 1, kind: "number", value: row * 1.5 });
        cells.push({ row, column: 2, kind: "text", value: `item ${row}` });
        cells.push({ row, column: 3, kind: "boolean", value: row % 3 === 0 });
        cells.push({ row, column: 4, kind: "formula", value: `=IF(C${row},A${row}*2,LEN(B${row}))` });
        cells.push({ row, column: 5, kind: "formula", value: `=SUM(A$1:A${row})` });
    }
    assert.strictEqual(cells.length, 10000);
    const batched = new Model('Workbook1', 'en', 'UTC', 'en');
    batched.setCellsBatch(0, cells);

    // The same cells typed in
    const typed = new Model('Workbook1', 'en', 'UTC', 'en');
    typed.pauseEvaluation();
    for (const { row, column, kind, value } of cells) {
        const input = kind === "boolean" ? (value ? "TRUE" : "FALSE") : String(value);
        typed.setUserInput(0, row, column, input);
    }
    typed.evaluate();

    const check = () => {
        for (const { row, column } of cells) {
            assert.strictEqual(batched.getCellType(0, row, column), typed.getCellType(0, row, column));
            assert.strictEqual(
                batched.getFormattedCellValue(0, row, column),
                typed.getFormattedCellValue(0, row, column),
            );
        }
    };
    check();
    assert.strictEqual(batched.getFormattedCellValue(0, 4, 5), "15");

    batched.undo();
    assert.strictEqual(batched.canUndo(), false);
    for (const { row, column } of cells) {
        assert.strictEqual(batched.getCellContent(0, row, column), '');
    }
    batched.redo();
    check();
});

test('setCellsBatch sets nothing if a cell is bad', () => {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    model.setUserInput(0, 1, 1, 'kept');
    assert.throws(() => model.setCellsBatch(0, [
        { row: 1, column: 1, kind: "number", value: 1 },
        { row: 2, column: 1, kind: "text", value: "two" },
        { row: 3, column: 1, kind: "number", value: "three" },
        { row: 4, column: 1, kind: "number", value: 4 },
    ]), { name: 'Error', message: 'Cell 2: a number cell needs a value of that type' });
    assert.throws(() => model.setCellsBatch(0, [
        { row: 1, column: 1, kind: "text", value: "one" },
        { row: 2, column: 1, kind: "input", value: "two" },
    ]), { name: 'Error', message: 'Cell 1: unknown kind "input"' });
    assert.throws(() => model.setCellsBatch(0, [
        { row: 1, column: 1.5, kind: "text", value: "one" },
    ]), { name: 'Error', message: 'Cell 0: column must be a whole number' });
    // A cell the engine refuses
    assert.throws(() => model.setCellsBatch(0, [
        { row: 5, column: 1, kind: "text", value: "five" },
        { row: 0, column: 1, kind: "text", value: "zero" },
    ]), { name: 'Error', message: "Cell 1: Invalid row" });
    assert.throws(() => model.setCellsBatch(0, [
        { row: 5, column: 1, kind: "formula", value: "1+1" },
    ]), { name: 'Error', message: 'Cell 0: "1+1" is not a valid formula' });

    assert.strictEqual(model.getFormattedCellValue(0, 1, 1), "kept");
    for (let row = 2; row <= 5; row += 1) {
        assert.strictEqual(model.getCellContent(0, row, 1), "");
    }
    // The input of "kept" is the only undo step
    model.undo();
    assert.strictEqual(model.canUndo(), false);
});

test('setCellFormula reads English whatever the locale, also on redo and on peers', () => {
    const model = new Model('Workbook1', 'de', 'UTC', 'de');
    const peer = new Model('Workbook1', 'fr', 'UTC', 'fr');
    model.setCellNumber(0, 1, 1, 1.5);
    model.setCellNumber(0, 2, 1, 2.25);
    model.setCellFormula(0, 1, 2, '=SUM(A1,A2,0.25)');
    model.setCellsBatch(0, [{ row: 2, column: 2, kind: "formula", value: '=IF(A1>1,"big","small")' }]);

    assert.strictEqual(model.getFormattedCellValue(0, 1, 2), '4');
    assert.strictEqual(model.getFormattedCellValue(0, 2, 2), 'big');
    // What the user sees and types is localised
    assert.strictEqual(model.getCellContent(0, 1, 2), '=SUMME(A1;A2;0,25)');
    model.setUserInput(0, 3, 2, '=SUMME(A1;A2;0,25)');
    assert.strictEqual(model.getFormattedCellValue(0, 3, 2), '4');

    model.undo();
    model.undo();
    model.undo();
    assert.strictEqual(model.getCellContent(0, 1, 2), '');
    model.redo();
    assert.strictEqual(model.getCellContent(0, 1, 2), '=SUMME(A1;A2;0,25)');
    assert.strictEqual(model.getFormattedCellValue(0, 1, 2), '4');

    peer.applyExternalDiffs(model.flushSendQueue());
    assert.strictEqual(peer.getCellContent(0, 1, 2), '=SOMME(A1;A2;0,25)');
    assert.strictEqual(peer.getFormattedCellValue(0, 1, 2), '4');
    assert.strictEqual(peer.getCellContent(0, 2, 2), '');
});
