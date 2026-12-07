---
layout: doc
outline: deep
lang: en-US
---

# Merge Cells

Merging combines several cells into one larger cell. It is often used for titles and headings that span multiple columns.

<video src="./merge-cells.webm" autoplay loop muted playsinline controls aria-label="Merging and centering a title over several columns"></video>

## How to Merge Cells

1. Select the range of cells you want to merge.
2. Click the **Merge cells** button in the toolbar, or open its dropdown to choose another option.

![Merge cells options](./merge-cells01.png)

- **Merge cells**: merge the whole selection into a single cell.
- **Merge & center**: merge the selection and center the content horizontally.
- **Merge across**: merge each row of the selection separately.
- **Merge down**: merge each column of the selection separately.
- **Unmerge cells**: split a merged cell back into individual cells.

Options that do not apply to your selection are disabled. For example, **Unmerge cells** is disabled when the selection has no merged cells, and **Merge down** is disabled when the selection is a single row.

## What Happens to the Content

The merged cell takes the position of the top-left cell of the range. At most **one** cell of the range can have content: its value, link and style move to the merged cell. If more than one cell has content, the cells are not merged, so clear or move the extra content first.

A single cell cannot be merged, and a range that overlaps an existing merged cell cannot be merged either. Merging is one step in the undo history, so **Undo** restores the original cells.

## Merged Cells and the Focus Cell

When [Focus Cell](/features/using-styles#focus-cell) is on, selecting a merged cell shades all the rows and columns it covers.
