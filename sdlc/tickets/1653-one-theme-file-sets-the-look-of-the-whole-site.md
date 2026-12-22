# 1653 — One theme file sets the look of the whole site

Status: COMPLETE.
Landed: 6e821ec88b44e6a5d58d1fd8acb40c5d50071b38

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

## Report

### Tokens

31, the same in both themes. The site check fails when a theme lacks one or adds one.

| Token | What it paints |
| --- | --- |
| `--font`, `--font-head`, `--font-brand`, `--mono` | text; headings; the product's name; code |
| `--radius` | corners of small controls: copy buttons, fields, menu links |
| `--radius-l` | corners of the search box and panels |
| `--radius-button` | corners of the main buttons |
| `--radius-code` | corners of code blocks and the address box |
| `--shadow`, `--shadow-pop` | under a small panel; under a dialog |
| `--scrim` | the cover over the page behind a dialog |
| `--bg` | the page |
| `--card` | the top bar and code blocks |
| `--surface` | a tint on the page: inline code by day, the search panel, menu hover |
| `--line`, `--line-strong` | thin rules, and inline code by night; the border of a control |
| `--ink`, `--ink-strong`, `--muted` | text; headings, menu names and bold; captions and code comments |
| `--accent`, `--accent-ink`, `--accent-soft` | the main button, focus ring and icon tile; text on it; a tint of it |
| `--link` | links, and the current page in the menu |
| `--ok-ink`, `--bad-ink` | words that say something worked, or failed. With `--bg` for its text, each also fills a box: the "Copied!" note, a button that deletes |
| `--code-ink`, `--code-string`, `--code-word`, `--code-name`, `--code-number`, `--code-key` | code: plain; quoted; words after a command; commands and options; numbers; JSON names, pipes and keywords |

Not in the shared kit, because no kit token fits: `--ink-strong`, `--scrim`, `--radius-button`, `--radius-code` and the six code colors.

### Where `purple` differs from before, and why

- Borders of the search box, the phone contents button and the copy buttons are darker by day and lighter by night. They were under 3 to 1.
- The keyboard focus ring is the accent. It was the browser's own color.
- "GenomOncology" in the footer is the heading color by day. It was a purple that would have stayed in every theme. Its mark keeps its colors; its file is shorter, which moves a few edge pixels.
- Quote marks and about 1% of the other code characters (comments, shell keywords and variables, JSON strings) take the nearest of the six code colors, instead of six more tokens.
- The phone's search icon is the heading color, a shade off before. Small corners are all 0.25rem; two were 0.2rem.
- The "Copied!" note is `--bg` on `--ok-ink`: a shade darker green by day, and dark text on light green by night.
- The social card is drawn from the smaller fonts the site serves, so some letters sit a pixel or two from before.

### Pages served beside the documentation

- Address: `/theme/theme.css`, with `/theme/mark-light.svg` and `/theme/mark-dark.svg`. It holds the fonts, all tokens and the light, dark and auto rules.
- Load it before the page's own stylesheet, delete that stylesheet's colors, fonts, corners and `prefers-color-scheme` color block, and use the token names above. Leave `data-theme` off `<html>` to follow the reader's system, or set `light` or `dark`.
- Set text and background from tokens together. Give any token added later an older one as fallback.
- Cache it for five minutes, then check: `public, max-age=300, must-revalidate`. After a deploy a page may meet the old theme for that long. The file changes as a whole and, from the day this ticket lands, names are permanent, so the page stays readable. Documentation pages never meet an old theme: their copy is in the stylesheet whose address changes with its contents.

### Changed in review

- `--bad-ink` is new, for hosted pages: a failed save, a delete button, the sign-in box.
- `--ok-bg` is gone, and `--ok-ink` now means what it means in the shared kit: words that can stand on the page. It was white, so a hosted page that used it for "Saved" would have shown nothing.
- Every pair of `--bad-ink` and `--ok-ink` with `--bg`, `--card` and `--surface` is at least 4.5 to 1, and so is `--accent` on `--card`, which the top bar's repository link uses.
- Starlight's callouts and badges take the theme's colors. No page has one yet; the first would have brought colors that stay the same in every theme.
- The look check also finds a color's name in a choice or a list, styles a script sets as text, a `<style>` in a Markdown page, `-webkit-` properties and a web app manifest.

### Printing

A dark page now prints in its light colors, code included, here and on pages that load the theme file. Before, it printed dark.
