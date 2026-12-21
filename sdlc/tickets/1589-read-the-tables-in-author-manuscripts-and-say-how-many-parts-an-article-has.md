# 1589 — Read the tables in author manuscripts and say how many parts an article has

Status: COMPLETE.
Landed: ab978fe5c3b350d62c9c37739c27d86de6c67701

## Outcome

`article text` reads and searches every table in an article, including author manuscripts, and every text reply says how many parts the article has.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `article text 29392710 --find Optional` returns `complete` with no match and the scope "PMC body sections and tables". The XML holds "Optional" in its Tables 2 and 3. They sit in `<floats-group>`, after `</body>`, and the reader skips that element without saying so. A reviewer found the same layout in three of four other author manuscripts.
- Case `hla-cbz-oxc`: one agent asked for parts 24 to 31 of an article with 24 parts, because the text replies do not state the total.

## Starts from

- `crates/biomcp-adapters/src/jats/`, which never mentions `floats-group`.

## Decisions

- PM decision 2026-12-19: tables and figure captions in `floats-group` are ordinary parts, after the body parts, with their labels.
- Each text reply gives its part number and the total. A `find` with no match says so in plain words and names what it searched.
- Never report a scope the reader did not read.

## Proof

- Cases for an article with tables in the body, one with tables only in `floats-group`, a match inside such a table, no match, and a part past the end, over the command line and MCP.

## Defers

- Reading figure images.
