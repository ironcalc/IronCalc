---
layout: doc
outline: deep
lang: en-US
---

# Important Unsupported Features

Although IronCalc is ready for use, it’s important to understand its current limitations. Below, we list the most significant missing features of a modern spreadsheet engine. If you can live without these features for now, IronCalc might be the product you’re looking for.

## **Collaboration** <Badge type="info" text="Work in progress" />

Real-time collaboration (that is, where multiple users can view and edit the same spreadsheet simultaneously) is not yet available in IronCalc. Currently, spreadsheets cannot be edited concurrently from different devices or by different users. Work on it is in progress, and it is planned for version 1.0.

## **Charts** <Badge type="info" text="Work in progress" />

Charts are an essential feature for any serious spreadsheet program, and they are not yet available in IronCalc. Work on them is in progress, and they are planned for version 1.0.


## **Tables** <Badge type="info" text="Planned" />

Excel tables (structured tables with their own styling, filter buttons and totals row) are only partially supported. IronCalc reads the tables of a workbook and calculates formulas that use them, such as `=SUM(Sales[Amount])`, but it cannot create or show them, and it does not keep them when you save as `.xlsx`. The formulas are saved as plain ranges. To sort and filter a table, use a [sheet filter](/features/filters) or the [`SORT`](/functions/lookup_and_reference/sort) and [`FILTER`](/functions/lookup_and_reference/filter) functions. Full support for tables is planned for version 1.0.

## **Pivot Tables** <Badge type="info" text="Planned" />

Pivot Tables are highly customizable summary tables that let you reorganize and aggregate data in flexible ways. Support for them is planned for a future release.

::: info
More planned features can be found in our [roadmap](https://www.ironcalc.com/roadmap.html).
:::
