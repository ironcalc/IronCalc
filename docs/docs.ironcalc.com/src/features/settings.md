---
layout: doc
outline: deep
lang: en-US
---

# Settings

The **Settings** drawer lets you change the locale and timezone of your workbook (the regional settings), the date system, and the cell the workbook opens on.

## About Locale, Timezone and Language

Locales and timezones are a **workbook** property. If you create a new workbook, it will use the default locale and timezone, not those of your previous workbook.

IronCalc allows you to have a different display language for the engine (formulas) than your locale. This means your locale might be `it-IT` but your formulas will still be in English. The language is not a property of the workbook. Two people can be looking at the same workbook in _different_ languages. This has some profound consequences. For instance the formulas `INFO` and `CELL` **always** take their parameters in English independently of the language.

## How to Change the Locale

1. Click the **settings icon** (the gear) in the bottom-right corner of the canvas.
   - A **Settings** drawer will open on the right side. The locale and timezone are in the **Regional settings** section at the top.
2. Select the **locale** for your workbook.
   - This will affect how numbers, dates, and times are displayed. For instance, the number `1,234.56` in **en-GB** will appear as `1.234,56` in **es-ES**.
   - The box under the locale shows an example of how a number, a date and time, and the formula delimiter look with the selected locale.
3. Click **Save** at the bottom of the drawer to apply your changes.

![Settings drawer](./settings01.png)

## How to Change the Timezone

By default, IronCalc uses your browser's timezone. To change it, open the **Settings** drawer, pick a different **Timezone** in the **Regional settings** section and click **Save**.

Changing the timezone will affect date- and time-related functions, such as `TODAY()` and `NOW()`.

## Date System

A **date system** defines how a serial number relates to a date. The **Date system** section of the drawer offers three options:

- **LibreOffice/IronCalc** (the default): 1 is December 31, 1899. From 61 onward it coincides with Excel 1900, and you can use it with negative numbers.
- **Excel 1900**: 1 is January 1, 1900. It assumes, incorrectly, that 1900 was a leap year. This is Excel's default.
- **Excel 1904**: 1 is January 2, 1904. Older Excel for Mac workbooks use it.

Changing the date system does not convert the dates already in the workbook.

## Open at a Specific Cell

Turn on **Open at a specific cell** in the drawer to choose the sheet and the cell this workbook opens on. Two fields appear: pick the **Sheet** from the dropdown and type a cell reference, such as `B7`, in the **Cell** field. If the reference is not valid, the drawer shows an **Invalid cell reference** message. Click **Save** to apply it.

![Open at a specific cell](./settings02.png)
