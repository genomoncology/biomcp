# 1644 — The connection address has a small copy icon

Status: COMPLETE.
Landed: ce39de419144bd40cfb852da8f1e6a1e8472c32e

## Outcome

The connection address on the homepage, Connect your AI app and Claude Desktop has the same small copy icon as the code blocks, on the same line as the address, also on a phone.

## Why

Owner feedback on phone pictures, December 21, 2026: "The copy address button's a little goofy. I like the little copy icon instead."

## Decisions

- Use the code blocks' own icon, size, border and position, so the two look alike. Change `Address.astro` and `components.css` only as needed; `components.css` still depends on nothing in Starlight.
- The address and icon stay on one line down to 320 px.
- The button is named "Copy address" for screen readers, has a touch area of at least 44 by 44 px, and shows briefly that it copied, in sight and for screen readers. If copying is blocked, it selects the address and says so.
- It works with a keyboard and shows focus.

## Keeps

The address text, the patient warning, and the code blocks' own buttons.

## Proof

- In a browser at 320, 390, 820 and 1440 px, light and dark: the icon's top and bottom lie within the address line, a tap copies `https://biomcp.org/mcp`, the copied sign shows and goes, and axe reports nothing. The one-line check fails on main at 390 px.
- `make docs-check` and `make site-build` pass.
