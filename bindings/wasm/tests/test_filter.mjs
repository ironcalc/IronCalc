import test from 'node:test';
import assert from 'node:assert';
import { Model } from '../pkg-nodejs/wasm.js';

// A1:B6 with a header and five rows
const ROWS = [
    ['Name', 'Amount'],
    ['c', '30'],
    ['a', '10'],
    ['e', '50'],
    ['b', '20'],
    ['d', '40'],
];

function buildModel() {
    const model = new Model('Workbook1', 'en', 'UTC', 'en');
    ROWS.forEach(([name, amount], index) => {
        model.setUserInput(0, index + 1, 1, name);
        model.setUserInput(0, index + 1, 2, amount);
    });
    return model;
}

// The names in A2:A6, in brackets if the row is hidden
function state(model) {
    return [2, 3, 4, 5, 6]
        .map((row) => {
            const name = model.getFormattedCellValue(0, row, 1);
            return model.getRowHeight(0, row) === 0 ? `(${name})` : name;
        })
        .join(' ');
}

const GREATER_THAN_20 = {
    column: 1,
    filter: {
        type: 'Custom',
        and: false,
        conditions: [{ operator: 'GreaterThan', value: '20' }],
    },
};

test('Filter: no autofilter initially', () => {
    const model = buildModel();
    assert.strictEqual(model.getAutoFilter(0), undefined);
});

test('Filter: set and get', () => {
    const model = buildModel();
    const autoFilter = {
        range: 'A1:B6',
        sort: { column: 0, descending: true },
        columns: [
            { column: 0, filter: { type: 'Values', values: ['a', 'b'], blanks: true } },
            GREATER_THAN_20,
        ],
    };
    model.setAutoFilter(0, autoFilter);
    assert.deepEqual(model.getAutoFilter(0), autoFilter);
});

test('Filter: setting the filter applies it', () => {
    const model = buildModel();
    model.setAutoFilter(0, { range: 'A1:B6', columns: [GREATER_THAN_20] });
    assert.strictEqual(state(model), 'c (a) e (b) d');
});

test('Filter: values of a column', () => {
    const model = buildModel();
    assert.throws(() => model.getAutoFilterColumnValues(0, 0));
    model.setAutoFilter(0, { range: 'A1:B6', columns: [GREATER_THAN_20] });
    assert.deepEqual(model.getAutoFilterColumnValues(0, 0), [
        { value: 'c', hidden: false },
        { value: 'a', hidden: true },
        { value: 'e', hidden: false },
        { value: 'b', hidden: true },
        { value: 'd', hidden: false },
    ]);
    assert.ok(model.getAutoFilterColumnValues(0, 1).every((v) => !v.hidden));
    assert.throws(() => model.getAutoFilterColumnValues(0, 2));
});

test('Filter: sort is optional', () => {
    const model = buildModel();
    model.setAutoFilter(0, { range: 'A1:B6', columns: [] });
    const autoFilter = model.getAutoFilter(0);
    assert.strictEqual(autoFilter.range, 'A1:B6');
    assert.deepEqual(autoFilter.columns, []);
    assert.ok(autoFilter.sort === undefined || autoFilter.sort === null);

    model.setAutoFilter(0, { range: 'A1:B6', sort: null, columns: [] });
    assert.strictEqual(model.getAutoFilter(0).range, 'A1:B6');
});

test('Filter: apply again after the cells change', () => {
    const model = buildModel();
    model.setAutoFilter(0, { range: 'A1:B6', columns: [GREATER_THAN_20] });
    model.setUserInput(0, 3, 2, '100');
    assert.strictEqual(state(model), 'c (a) e (b) d');
    model.applyAutoFilter(0);
    assert.strictEqual(state(model), 'c a e (b) d');
});

test('Filter: sort and filters', () => {
    const model = buildModel();
    model.setAutoFilter(0, {
        range: 'A1:B6',
        sort: { column: 0, descending: false },
        columns: [GREATER_THAN_20],
    });
    assert.strictEqual(state(model), '(a) (b) c d e');
});

test('Filter: delete shows all the rows', () => {
    const model = buildModel();
    model.setAutoFilter(0, { range: 'A1:B6', columns: [GREATER_THAN_20] });
    model.deleteAutoFilter(0);
    assert.strictEqual(model.getAutoFilter(0), undefined);
    assert.strictEqual(state(model), 'c a e b d');
});

test('Filter: undo and redo', () => {
    const model = buildModel();
    model.setAutoFilter(0, {
        range: 'A1:B6',
        sort: { column: 0, descending: false },
        columns: [GREATER_THAN_20],
    });
    assert.strictEqual(state(model), '(a) (b) c d e');
    // Setting and applying is a single action
    model.undo();
    assert.strictEqual(state(model), 'c a e b d');
    assert.strictEqual(model.getAutoFilter(0), undefined);
    model.redo();
    assert.strictEqual(state(model), '(a) (b) c d e');
});

test('Filter: follows inserted rows', () => {
    const model = buildModel();
    model.setAutoFilter(0, { range: 'A1:B6', columns: [GREATER_THAN_20] });
    model.insertRows(0, 1, 2);
    assert.strictEqual(model.getAutoFilter(0).range, 'A3:B8');
});

test('Filter: invalid input throws', () => {
    const model = buildModel();
    // wrong sheet
    assert.throws(() => model.getAutoFilter(99));
    assert.throws(() => model.applyAutoFilter(99));
    assert.throws(() => model.setAutoFilter(99, { range: 'A1:B6', columns: [] }));
    // wrong range
    assert.throws(() => model.setAutoFilter(0, { range: 'not_a_range', columns: [] }));
    // column out of range
    assert.throws(() =>
        model.setAutoFilter(0, { range: 'A1:B6', columns: [{ ...GREATER_THAN_20, column: 2 }] }),
    );
    // not an autofilter
    assert.throws(() => model.setAutoFilter(0, { columns: [] }));
    assert.throws(() =>
        model.setAutoFilter(0, {
            range: 'A1:B6',
            columns: [{ column: 0, filter: { type: 'Unknown' } }],
        }),
    );
    assert.strictEqual(model.getAutoFilter(0), undefined);
});
