# 1653 — One theme file sets the look of the whole site

Status: OPEN.

Initiative: a simpler biomcp.org
Depends on: 1626
Depends on: 1645
Depends on: 1646
Files: site/themes/, site/product.config.mjs, site/src/styles/brand.css, site/src/styles/components.css, site/src/components/, site/scripts/icons.mjs, site/scripts/social-card.mjs, site/scripts/check.mjs, site/astro.config.mjs

## Outcome

The look of the site is one theme. Changing one line and rebuilding changes every color, font, corner and shadow, the logo, the browser icons and the social card, in light and dark.

## Why

The owner, December 21, 2026: "Make sure everything is themable so we can switch themes pretty easily."

## Decisions

- One folder per theme, `site/themes/NAME/`: `theme.css` with every token, and the mark. `product.config.mjs` names the theme in use, on one line. The default is `purple`, today's look, unchanged to the eye.
- Token names and form follow our UI handbook's shared kit: one value per token, `light-dark(LIGHT, DARK)`, and names such as `--bg`, `--card`, `--line`, `--ink`, `--muted`, `--accent`, `--accent-ink`. Add a token only when no kit token fits. Starlight's own variables and the code blocks' colors are set from these tokens in one place.
- Everything else reads tokens: pages, components, the 404, code blocks, icons, the social card and the `theme-color` tag. Scripts that draw pictures read the same `theme.css`.
- The build also writes the theme in use to a fixed address, so pages served beside the documentation can load the same file.
- A second theme, `blue`, exists to prove it. It is not published.
- Visitors keep the light, dark and auto choice they have now. This adds no choice for them.
- The GenomOncology mark keeps its own colors: it is another brand's logo.

## Proof

- The site check fails on a color, font family, corner size or shadow written outside a theme folder, and names the file and line. It fails on main.
- Both themes build every page. Every text pair is at least 4.5 to 1 and every control border and focus ring at least 3 to 1, in light and dark.
- With `blue` built, no purple is left: no purple value in any built CSS, HTML, SVG or script, and none in the icon and social card pictures.
- Pictures of the homepage, a guide, a command page and a phone menu in both themes, light and dark. `purple` matches the pictures from before this change.
- `make docs-check` and `make site-build` pass.
