---
layout: doc
outline: deep
lang: en-US
---

# Hamilton

**Hamilton** is a version of the IronCalc web application that runs entirely in your browser, with no server. It is made for very large spreadsheets: you can open files that are several gigabytes in size.

Open it at [hamilton.ironcalc.com](https://hamilton.ironcalc.com).

## How to Use It

1. Go to [hamilton.ironcalc.com](https://hamilton.ironcalc.com).
2. Drop your `.xlsx` file on the page.

The file is read in your browser, and it is not uploaded anywhere, so your data stays on your computer.

## Why It Exists

IronCalc can run a 1.4 GB Excel workbook that contains the whole GPT-2 inference model, in the browser. Hamilton was created to make that possible for anyone to try. The idea is described in the GitHub issue [spreadsheets are all you need](https://github.com/ironcalc/IronCalc/issues/23).

Hamilton uses code by [Brian Hung](https://github.com/BrianHung) to import files in the browser.

For everyday work with smaller files, use the [web application](/web-application/about).

::: info
Hamilton is named in honor of [Margaret Hamilton](https://en.wikipedia.org/wiki/Margaret_Hamilton_%28software_engineer%29), the software engineer who led the development of the on-board flight software for NASA's Apollo program.
:::
