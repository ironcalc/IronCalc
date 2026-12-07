---
layout: doc
outline: deep
lang: en-US
---

# Sharing Files

::: info
This page is about the IronCalc web application. The [widget](/web-application/about#the-web-application-and-the-widget) that you can embed in other products does not include this feature.
:::

IronCalc allows you to share your spreadsheets with others via a URL or QR code. What you share is a **read-only copy** of the spreadsheet.

## How Sharing Works

- **A read-only snapshot**:  
   The shared URL opens a **snapshot** of the sheet as it was when you clicked **Share**. The people who open the link can look at it, but they cannot edit it.

- **Editing needs a copy of their own**:  
   If someone wants to edit the spreadsheet, they click **Save a copy**. This creates their own copy of the workbook, stored in their browser's [IndexedDB](https://developer.mozilla.org/en-US/docs/Web/API/IndexedDB_API), which they can edit freely. Their edits **will not** affect your original or the shared version.

- **Changes you make later are not shared**:  
   Links you have already shared keep showing the snapshot from the moment you shared it. If you change your spreadsheet afterwards, those links **will not** show the changes. To share the new version, click **Share** again and send the new link.

- **Who can open it**:  
   Anyone with the link can access a copy of the workbook. Shared links can't be deleted.

## How to Share a File

1. **Click the Share button**:  
   In the top-right corner of the screen, click the **Share** button. This will open a small dialog.

   ![Share dialog](./sharing-files01.png)

2. **Copy the URL**:  
   The dialog shows the sharing URL and a **QR code**. Click **Copy URL** to copy the link to your clipboard (the button briefly changes to **Copied!**), or scan the **QR code** with your phone for quick access.

3. **Share the URL**:  
   Paste the URL into a message, email, or browser to share or open the sheet.

## Opening a Shared Link

When you open a shared link, IronCalc shows the spreadsheet in read-only mode. A bar under the menu says *You're viewing a read-only workbook. Save a copy to edit it.* Click **Save a copy** to add the workbook to your own workbooks, which are stored in your browser's IndexedDB. From then on it is a normal workbook that you can edit, and it appears in the [Workbook Sidebar](/web-application/managing-workbooks).

::: info
Each time you click **Share**, you get a new link. Sharing again never changes the links you shared before.
:::

::: warning
IronCalc is still before version 1.0, so we cannot guarantee that shared workbooks will be kept. Download your workbooks to keep your own copy, and avoid sharing sensitive or private data.
:::
