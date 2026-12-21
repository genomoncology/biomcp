# 1646 — One BioMCP icon, on a purple tile

Status: COMPLETE.
Landed: e341351ffeaef46162277bac86daf0d42e406e85

## Outcome

BioMCP has one icon: the microscope on a purple tile. It is easy to see on light and dark browser tabs and on a phone's home screen.

## Why

The site's icon is pale with no background, so it almost disappears on a light tab. The owner chose the purple tile on December 21, 2026: "Yeah, the purple tile one's fine."

## Decisions

- The microscope is `site/src/assets/biomcp-mark-dark.svg` with its shapes and colors unchanged, centered on a `#5B21B6` tile with rounded corners.
- Serve `/favicon.svg`, `/favicon.ico` (16, 32 and 48 px) and `/apple-touch-icon.png` (180 px, square corners, no transparency), and link them from every page. Browsers ask for the last two by name and get a 404 today.
- The header logo does not change.
- The small sizes are made from the SVG by a script in the repository.

## Proof

- Pictures at 16, 32 and 180 px on light and dark. The site check fails if a page lacks an icon link or a linked icon is missing.
- `make docs-check` and `make site-build` pass.
