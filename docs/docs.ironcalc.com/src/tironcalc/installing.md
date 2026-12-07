---
layout: doc
outline: deep
lang: en-US
---

# Installing TironCalc

TironCalc is written in Rust. You need the [Rust toolchain](https://www.rust-lang.org/tools/install) to install it.

## Install from crates.io

```
cargo install tironcalc
```

This installs a program called `tiron`. Cargo puts it in `~/.cargo/bin`, which the Rust installer adds to your `PATH`. To update TironCalc to a newer version, run the same command again.

## Build from Source

```
git clone https://github.com/ironcalc/TironCalc
cd TironCalc
cargo build --release
```

You will find the program at `./target/release/tiron`.

## Running TironCalc

To start with an empty workbook:

```
tiron
```

To open an existing Excel file:

```
tiron example.xlsx
```

Large files take a moment to load, and a spinner is shown meanwhile.

When you quit, TironCalc asks for the name of the file to save. The suggested name is the name of the file you opened, or `model.xlsx` if you started with an empty workbook. See [Saving and Quitting](/tironcalc/using-tironcalc#saving-and-quitting).

## Terminal Support

TironCalc works in any modern terminal. A few shortcuts depend on what your terminal can report. In terminals that support the [kitty keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/), such as kitty, **Ctrl + I** toggles italic. In other terminals, for example the macOS Terminal app, Ctrl + I cannot be told apart from **Tab**, so use **Tab** instead.

To use **Option + Right** and **Option + Left** on a Mac, set your terminal to send the Option key as Alt (often called "Use Option as Meta key").
