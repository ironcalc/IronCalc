---
layout: doc
outline: deep
lang: en-US
---

# Programming IronCalc

IronCalc is a spreadsheet _engine_ first. This means you can load the engine from a myriad of places. The very same computational engine that you use in the [browser](https://app.ironcalc.com) you can use from your favourite programming language.

Using IronCalc programmatically means you can create spreadsheets on the fly. Maybe you want to create reports for your users or maybe you want to run the spreadsheet with a series of inputs and use the outputs.

## API Documentation

The developer documentation lives at [ironcalc.dev](https://ironcalc.dev), with a reference for each language:

- [Rust](https://ironcalc.dev/rust)
- [Python](https://ironcalc.dev/python)
- [WebAssembly](https://ironcalc.dev/wasm), for the browser
- [Node.js](https://ironcalc.dev/nodejs)

## The Widget

If you want to put the spreadsheet itself in your product, use the widget: the toolbar, formula bar, grid, sheet tabs and side drawers, without the top bar and workbook browser of the web application. See [Embedding IronCalc](/programming/embedding), and [The Web Application and the Widget](/web-application/about#the-web-application-and-the-widget) for what each one includes.
