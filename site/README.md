# Site

The documentation site, built with Astro and Starlight. It builds to `site/dist/`.

## What a clean machine needs

- The Node version and site packages pinned in `release/toolchain.json`, and npm.
- The Rust toolchain from `rust-toolchain.toml`, to build the program.
- `bash`, `jq` and `curl`. Most examples pipe through `jq`; the server examples call `curl`.
- The explicit live-example refresh needs network access to its permitted public sources and bundle hosts. Routine builds rerun metadata-only examples in an empty cache and render saved permitted outputs.
- On a network that needs a proxy or a private certificate authority, a BioMCP config file for the examples (see `SITE_EXAMPLE_CONFIG` below).

## Build

1. Build the program from this commit: `cargo build --locked -p biomcp --bin biomcp` in the repository root.
2. Install the site's packages: `npm ci` in `site/`.
3. Run every example and save its output: `npm run examples`. Only this command changes files in `examples/`.
4. Build and check the site: `npm run build`. The build regenerates the answer pages from the question list and saved runs.

`npm run dev` serves the site while you write. `npm run readme` renders the facts and example output in the repository README; the build only checks them.

## Environment variables

- `SITE_EXAMPLE_CONFIG`: the path of a BioMCP `config.json` that the examples and the reference generator use. Each copies only its `proxy` and `ca_bundle` settings to `biomcp/config.json` in a temporary config folder. Keys and unrelated settings never reach an example. Most live examples disable the `noncommercial` and `licensed` groups. Exact examples and live examples marked `source-defaults` use the default source policy. Use it for machine settings such as `proxy` and `ca_bundle`, never for keys. Keep the file outside the repository; never commit a machine's config.

## How the site is made

- `src/content/docs/` holds every page. Each page's front matter carries its brief: `title`, `description`, `goal`, `reader`, `kind` and `verified`. `title` is the visible heading; `head` holds the browser title that search results show, which is complete and may differ.
- `examples/<id>/run.sh` is an example the build runs against `../target/debug/biomcp` (or `BIOMCP_SITE_BIN_DIR`). Pages include an example with `<Example id="..." />`. The files in an example's folder:
  - `show.<ext>`, when present, is what the page shows; `run.sh` runs it.
  - `output.txt`, `exit` and `ran` (the day of the run) hold the last saved run. `npm run examples` writes them; never edit them by hand. A run that fails a rule below is not saved.
  - `expect-status` names a top-level reply status the example shows on purpose, such as `failed` for a missing key or bundle. The run must produce it.
  - `unverified` holds the reason, for readers, that the build does not run this example. The page shows the command and the reason. `npm run examples -- ID` still runs it when named.
  - `needs` lists example ids that must run before this one, one per line.
  - `exact` marks an example whose output reads no live source: help, keys, usage errors, offline health, skill and MCP configuration output. The build compares its output and exit byte for byte with the saved run, so a program change that alters it fails the build until the example is rerun and its page reviewed. Mark every such example.
- `src/data/site.json` holds each fact that appears on more than one page, such as the source count and the install lines. Pages read it with `<Fact k="..." />` and `<InstallLine />`. Text calls the product BioMCP, with no version.
- `questions/` holds the question list. `npm run answers` writes one answers page per entry marked `answers_page: true`, with the entry's `title` and `description` for search results. Each `answer` opens with the answer to its own question. An answers page is verified on the day its example last ran.
- `scripts/gen-reference.mjs` writes the reference pages and the source pages from detailed command help, schemas and the registry. `src/data/command-notes.yaml` gives each command a plain one-sentence description, and a shorter one for search results where needed; `src/data/sources.yaml` holds each source page's search title and description; the help text stays quoted on each command page, and its jargon is a product fix. `biomcp help ...` has one page, since each command's own page shows the same help. Fix a wrong reference sentence in the help text, never in the page. A page's `verified` date changes when its text changes.
- The existing `make docs-generate` command writes complete contracts to `src/data/help.json` alongside the Markdown reference. The site reads canonical reply schemas from those contracts; compact interactive help is not a complete catalog. It makes no biomedical source calls. Historical live schema captures are omitted from the release tree.
- `scripts/pages.mjs` writes each page's Markdown twin and `llms-full.txt` text. It renders every component outside code; the shared ones are there, and this site's own (`InstallLine`, `EnvelopeTable`, `SourceTable`, `KeyTable`) are in `src/lib/markdown-components.mjs`. A component without a Markdown form fails the build, and the check fails on a raw component tag in a twin or `llms-full.txt`.
- `fonts/` holds the full fonts, which are not served. After changing one, or to add a character, run `uv run scripts/cut_fonts.py` in `site/` (it needs [uv](https://docs.astral.sh/uv/)). It writes the smaller WOFF2 files in `public/fonts/`, whose names change with their contents, updates their addresses in the themes that use them, and lists the characters each cut left out in `src/data/fonts.json`. Every font is under the SIL Open Font License 1.1 and reserves no font name, so the cut files keep their names; the license files are in `public/fonts/`.
- `WRITING.md` holds the word list's reasons and the rules a check can't see. `src/data/words.json` holds the words the build rejects.
- `themes/NAME/` holds a theme, the whole look of the site; see [Themes](#themes).

## Themes

`theme` in `product.config.mjs` names the theme in use. Change that one line and rebuild to change every color, font, corner and shadow, the mark, the icons and the social card, in light and dark. `purple` is the published theme. `blue` proves that a switch works.

To add a theme:

1. Copy a folder in `themes/`, and change the values and marks in the copy. Start from `blue` for the reader's own fonts, or from `purple` for the site's.
2. Run `npm run look`. It names each token that is missing or hard to read, and says the new card is missing.
3. Draw the card: `NODE_PATH=$(npm root -g) npm run social-card`. It needs Playwright with Chromium installed globally. The site's own packages do not include them.
4. Set `theme` to the new folder's name and build.

A theme folder holds:

- `theme.css`, every token once. A color is `light-dark(LIGHT, DARK)`, or one value when both sides are the same, written as `#RRGGBB`. `TOKENS` in `src/lib/theme.mjs` says what each token paints.
- `mark-light.svg` and `mark-dark.svg`, the mark on a light and on a dark page, each drawn in a 256 by 256 box (`viewBox="0 0 256 256"`). The build draws the icons from the dark one (`src/lib/icons.mjs`).
- `social-card.png`, the link preview of every page. `npm run social-card` draws every theme's card in Chromium, through an approved isolated browser runner; the site build has no browser. Run it after changing a theme, a mark or the card's words, and commit the picture. The build fails while a card is out of date.

Everything else reads tokens. `src/styles/starlight.css` sets Starlight's own variables from them, and `ec.config.mjs` with `src/lib/code-themes.mjs` sets code blocks. The build fails on a color, font family, corner size or shadow written in any other file, and names the line; `npm run look` runs that check alone in under a second. The files that may keep their own look are listed with a reason in `src/lib/look.mjs`.

`src/styles/scheme.css` picks the light or dark side of each color. A page with `data-theme="light"` or `"dark"` on `<html>` shows that side, and a page without it follows the reader's system. The documentation's script turns the reader's choice, auto included, into that attribute. `light-dark()` needs Chrome or Edge 123, Firefox 120 or Safari 17.5. An older browser drops the theme's colors and shows every page in its own black and white. Every page prints its light side.

The build also writes the theme to `/theme/theme.css`, with `/theme/mark-light.svg` and `/theme/mark-dark.svg`, for pages served beside the documentation. Documentation pages do not load that file: their copy is inside the site's stylesheet, whose address changes with its contents, so a page never meets an older theme. The fixed address needs a short cache life with a check after it, such as `Cache-Control: public, max-age=300, must-revalidate`. A page that loads it can meet the previous theme for that long after a deploy, and stays easy to read because:

- the file changes as a whole, so text and background always come from the same theme;
- a token's name is never removed or given another meaning;
- a page that uses a newly added token names an older one as its fallback, such as `var(--new, var(--accent))`.

## How the examples run

BioMCP examples call live public services. Each example runs as `bash -o pipefail run.sh`, with standard output and standard error merged, so a failed command anywhere in a pipe fails it. An example also fails when its output holds `jq: error`, or when a JSON reply's top-level `status` is `failed` and its `expect-status` file does not name `failed`.

The examples of one build share a fresh environment: a temporary `HOME`, `XDG_CACHE_HOME`, `XDG_CONFIG_HOME` and `TMPDIR`, and `PATH` with the built program first. Bundles download once per build into that cache. No variable ending in `_API_KEY`, `_TOKEN`, `_SECRET` or `_PASSWORD` reaches an example, so pages show what a reader without keys sees. From the shell only `HTTPS_PROXY`, `HTTP_PROXY`, `NO_PROXY` and `SSL_CERT_FILE` pass through, plus `SITE_EXAMPLE_CONFIG`.

Examples that run `biomcp sync`, and every example another one `needs`, run one at a time before the rest start, so no read races a bundle download. Keyless requests to some sources are rate limited, so a failed example runs up to twice more after a pause. An example that runs longer than its limit is stopped with every process it started.

`npm run build` reruns deterministic examples marked `exact`; refresh live examples with `npm run examples`. The refresh prints the routes whose saved output changed. Review their prose before committing the recordings. The build writes its fresh output to `.example-runs/`, which git ignores. It fails when an exit code differs from the saved run, when the shape of the replies changes (the schema and status of each reply, or the keys of each JSON object), or when the output of an `exact` example differs at all. It also stops when `src/data/site.json` `version` differs from the version that `biomcp version --verbose` prints.

A scheduled job can run `make site-live-check` to check recorded live examples without updating them. The job prints which routes show changed output, and fails on exit, shape or keyless source-reason drift. Captures marked unverified still need the conditions in their notes. The site build scans every saved output for source outcomes and checks missing-key reasons against an isolated offline health probe. An example that passes source exclusions is checked with those exclusions.

## Checks

`npm run build` fails when:

- an example fails one of the rules above, or the built program's version differs from `site.json`;
- the README's facts or example output differ from `site.json` and the saved runs;
- the reference no longer matches the build;
- Astro warns;
- a link or an anchor breaks, a link needs a redirect, or a page has no incoming link;
- a page's HTML is over 400 KB or has more than 8,000 elements. Safari on a phone kept crashing on a 1.5 MB page with 28,600 elements, and its size is the likely cause. The check prints the ten largest pages;
- a file at `/schemas/NAME.json` differs from `crates/biomcp-types/schemas`;
- two source files make the same page;
- front matter is incomplete, or a rendered browser title or description is missing, repeated, not the page's own, or too long (60 characters for a title, 155 for a description);
- a rejected word appears in prose (quoted words and blockquotes are exempt), or a title, a description, prose, a code sample, an llms file or structured data names a BioMCP version. Only the upgrade and changes pages may, and a note such as "needs BioMCP 1.2 or later";
- a Markdown twin is missing or shows `goal`, `reader` or `verified`, `llms.txt` misses a guide, answer or source or lists another page, a Markdown twin, `llms-full.txt` or `llms-reference.txt` holds a raw component tag, or `llms-full.txt`, the guides only, grows past 1,000,000 bytes;
- prose beside an example or its `<Example status="…">` attribute claims a reply status that the displayed output does not show;
- a page runs an example that reads a file from its folder, and neither the page nor a page it links shows that file;
- an old address in `src/data/old-addresses.txt`, or the `.md` twin of an old page address, no longer resolves, or a redirect in `src/data/redirects.json` leads to another redirect or a missing target;
- a page uses a character that a full font has and its served cut lacks, or the served fonts, their addresses and `fonts/` do not match;
- a file outside `themes/` writes a color, font family, corner size or shadow, or a theme lacks a token, has text under 4.5 to 1 or a control border or focus ring under 3 to 1, or its social card is out of date;
- `robots.txt`, `sitemap.xml`, `stars.json`, `version.json`, the social card, or a page's `og:image` is missing, or `stars.json` isn't the saved star count.

Keep every published page in `src/data/old-addresses.txt`. Append new addresses and leave removed pages on the list. When moving a page, point its old address and every earlier alias directly to the final target in `src/data/redirects.json`. The build writes `dist/redirects.json` with a 301 status and target per address, including each Markdown twin. Include the final slash on directory targets so the server reaches the page in one step. Use plain local paths without fragments, queries, percent escapes, backslashes or dot segments. Targets must exist in the build or be one of the server pages `/privacy`, `/terms` or `/support`. Both versions of an old address go to the same server page when it has no Markdown twin.

`make site-build` then runs `scripts/check.test.mjs`, which exercises the failure cases on a temporary copy of the built site.

## Visual checks

The normal build checks content, generated reference, links, examples and the exact installer. Browser layout and screenshot checks run separately in an approved isolated browser runner; they are not prerequisites for routine site builds. After a build, `node --test scripts/address.test.mjs scripts/questions.test.mjs scripts/stars.test.mjs` tests the connection address, the homepage questions and the star count, with Playwright and axe-core on `NODE_PATH`.

## Publishing

Publish only after the release that `site.json` names has its artifacts, since every install line installs that release.

`dist/` holds every page, its Markdown twin, the reply formats at `/schemas/NAME.json`, `llms.txt` (guides, Answers, sources and the command list), `llms-full.txt` (the guides), `llms-reference.txt` (the generated reference and source pages), `robots.txt`, `sitemap-index.xml` and the same index at `sitemap.xml`, the icons, the theme in use at `/theme/`, `stars.json` (the saved star count), and `version.json` (the version, the source commit and branch, the program's build commit and the build time).

The shell installer lives at `https://biomcp.org/install.sh`. The build copies `release/install.sh` to `dist/install.sh` and refuses a missing or changed copy. Publishing preserves that file.

## GitHub stars

The header shows the count saved as `githubStars` in `src/data/site.json`. The page then asks its own site for `/stars.json`, which holds `{"stars":705}`, and shows that count instead. The build writes the saved count to `dist/stars.json`; on biomcp.org the server gives its own newer count at that address instead. If the request fails, takes over five seconds or brings no whole number of 0 or more, the saved count stays. When a request fails the browser writes its own line to the console, for example on the 404 the server gives until its first count. Neither the build nor a page asks GitHub.

Run `node site/scripts/update-stars.mjs` from the repository root when a release sets its version, so the saved count starts close. It updates only `githubStars`, and a failed request leaves the saved count as it was. Without a saved count the header shows the repository link alone.
