---
layout: doc
outline: deep
lang: en-US
---

# Languages

IronCalc is available in **English**, **Spanish**, **French**, **German** and **Italian**. The spreadsheet widget supports all of them, so a product that embeds it can offer the spreadsheet in the language of its users.

The language affects two things:

- **The interface**: menus, buttons, tooltips, dialogs and messages.
- **The engine**: the names of the functions in formulas and the error messages. For example, the formulas of an Italian user use the Italian names of the functions.

The language is not a property of the workbook. Two people can open the same workbook in different languages. The [locale](/features/settings), which decides how numbers, dates and currencies are displayed, is a property of the workbook and is separate from the language, see [About Locale, Timezone and Language](/features/settings#about-locale-timezone-and-language).

## Choosing the Language in the Widget

When you use the [React component](/programming/embedding#the-react-component), call `setLanguage` on the reference of the component:

```tsx
ironCalcRef.current?.setLanguage("es-ES");
```

It changes the language of the interface and of the engine together. These are the languages:

| Language | `setLanguage` |
| --- | --- |
| English | `"en-US"` or `"en-GB"` |
| Spanish | `"es-ES"` |
| French | `"fr-FR"` |
| German | `"de-DE"` |
| Italian | `"it-IT"` |

The embed script has no language option at the moment, and the spreadsheet it shows is in English.

## In the Web Application

The web application has a menu to choose the language, which also applies to the spreadsheet. See [Language selector](/web-application/language-selector).

## Adding a Language

See [Translating IronCalc](/contributing/translation-guide).
