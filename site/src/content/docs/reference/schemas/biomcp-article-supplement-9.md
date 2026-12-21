---
title: Reply of biomcp article supplement (biomcp.article-supplement/9)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp article supplement:
  the fields of schema biomcp.article-supplement/9."
goal: "Parse the biomcp.article-supplement/9 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.article-supplement/9
kind: reference
verified: 2026-12-12
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp article supplement`](/reference/commands/article-supplement/) replies with `schema` set to `biomcp.article-supplement/9`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.article-supplement/9` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_ArticleSupplementResult](#reply_articlesupplementresult). `query` holds [Reply_ArticleSupplement](#reply_articlesupplement). `query` repeats the request as BioMCP read it.

### Reply_ArticleSupplementResult

One supplement reader answer.

| Field | Type | Meaning |
| --- | --- | --- |
| `content` | [Reply_Section_SupplementContent](#reply_section_supplementcontent) | Independently licensed supplement content. |
| `pmcid` | [Reply_Pmcid](/reference/schemas/types/#reply_pmcid) or null | Resolved PMC identity. Optional. |

### Reply_ArticleSupplement

Read a checked supplement file or page its original rows.

| Field | Type | Meaning |
| --- | --- | --- |
| `file` | [Reply_Text](/reference/schemas/types/#reply_text) | Exact file name from the supplements section. |
| `find` | [Reply_Text](/reference/schemas/types/#reply_text) | Text to find, matched as typed, ignoring case. Optional. |
| `input` | [Reply_ArticleInput](/reference/schemas/types/#reply_articleinput) | A PubMed ID such as 39214094 or a PMC ID such as PMC5606870. |
| `offset` | integer (uint32) | Matching-row or text-fragment offset. Optional. |
| `replace` | boolean | Replace an existing destination only when explicitly requested with save. Optional. |
| `rows` | [Reply_SheetRows](#reply_sheetrows) | Inclusive original row range. Optional. |
| `save` | [Reply_Text](/reference/schemas/types/#reply_text) | Save the whole original document to an explicit file or existing folder. Example: --save article-output. Optional. |
| `sheet` | [Reply_Text](/reference/schemas/types/#reply_text) | Sheet name for row selection. Optional. |
| `variant` | [Reply_Text](/reference/schemas/types/#reply_text) | Explicit protein substitution. Optional. |

### Other types in this reply

8 more types appear only in this reply: [Reply_CellFragment](#reply_cellfragment), [Reply_Section_SupplementContent](#reply_section_supplementcontent), [Reply_SheetRow](#reply_sheetrow), [Reply_SheetRows](#reply_sheetrows), [Reply_SupplementCellText](#reply_supplementcelltext), [Reply_SupplementContent](#reply_supplementcontent), [Reply_SupplementSheet](#reply_supplementsheet), [Reply_SupplementSheetRow](#reply_supplementsheetrow). Open the list below to read their fields.

<details>
<summary>Fields of the 8 other types</summary>

### Reply_CellFragment

A bounded portion of one original first-row or selected-row cell.

| Field | Type | Meaning |
| --- | --- | --- |
| `column` | integer (uint32) | Original one-based column. |
| `first_row` | boolean | Whether the cell belongs to the first source row. |
| `offset` | integer (uint32) | Unicode character offset within this cell. |
| `text` | [Reply_SupplementCellText](#reply_supplementcelltext) | Original cell text at this offset. |

### Reply_Section_SupplementContent

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_SupplementContent](#reply_supplementcontent)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_SheetRow

One original sparse row with its numbered first source row.

| Field | Type | Meaning |
| --- | --- | --- |
| `cells` | list of [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) | The row's cells as the file holds them, empty cells before filled columns included;<br />a reader that shows the row in pieces may leave them out. Optional. |
| `first_row` | [Reply_SupplementSheetRow](#reply_supplementsheetrow) | First original row, including empty cells; never inferred column headings. Its cells are<br />left out when represented by cell fragments. |
| `fragment` | [Reply_CellFragment](#reply_cellfragment) or null | Sparse source cell fragment when the complete row exceeds the output bound. Optional. |
| `row` | integer (uint32) | The row's one-based number in its sheet. |
| `sheet` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Name of the sheet holding the row, when the row is given apart from its sheet. Optional. |

### Reply_SheetRows

Inclusive original one-based row range. The parser additionally requires the end to be at least the start and fewer than 200 rows after it.

Type: string.

### Reply_SupplementCellText

All or part of one cell's text in a supplementary file, as the file holds it.

Type: string.

### Reply_SupplementContent

Downloaded bounded file contents or an unsupported format's original URL.

| Field | Type | Meaning |
| --- | --- | --- |
| `forms` | list of string or null | Explicit variant spellings searched. Optional. |
| `license` | [Reply_License](/reference/schemas/types/#reply_license) | Article license. |
| `reason` | [Reply_Reason](/reference/schemas/types/#reply_reason) or null | Typed unsupported reason. Optional. |
| `rows` | list of [Reply_SheetRow](#reply_sheetrow) or null | Selected original rows. Optional. |
| `saved` | [Reply_ArticleSaved](/reference/schemas/types/#reply_articlesaved) or null | Explicit original-byte save receipt. Optional. |
| `search_message` | string or null | Explicit absence of matching text from the returned search page. Optional. |
| `sha256` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Hash of the original downloaded bytes; absent when no download occurred. Optional. |
| `sheets` | list of [Reply_SupplementSheet](#reply_supplementsheet) or null | Original sheet dimensions. Optional. |
| `url` | [Reply_SupplementUrl](/reference/schemas/types/#reply_supplementurl) or null | Unsupported file URL, returned without downloading it. Optional. |

### Reply_SupplementSheet

One sheet of a supplementary spreadsheet.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) | The sheet's name in the workbook, or the reader's name for a text file's only sheet. |
| `rows` | integer (uint32) | The sheet's last one-based row number, counting empty rows between filled ones. |

### Reply_SupplementSheetRow

One row of a supplementary spreadsheet, its cells in column order.

| Field | Type | Meaning |
| --- | --- | --- |
| `cells` | list of [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) | The row's cells as the file holds them, empty cells before filled columns included;<br />a reader that shows the row in pieces may leave them out. Optional. |
| `row` | integer (uint32) | The row's one-based number in its sheet. |
| `sheet` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Name of the sheet holding the row, when the row is given apart from its sheet. Optional. |

</details>

## Next

[`biomcp article supplement`](/reference/commands/article-supplement/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
