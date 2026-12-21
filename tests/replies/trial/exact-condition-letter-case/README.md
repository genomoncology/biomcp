# Exact condition in other letter cases

BioMCP recorded these ClinicalTrials.gov replies live with `--record` on 2026-12-08. Each exact-condition search first reads one broad condition page of 100 rows for the spellings trials register, then searches the typed condition with its lower, title and sentence case. `breast cancer` and `Breast Cancer` both search the same three spellings and both return 13,707; `lung cancer` and `Lung Cancer` both return 9,797. The broad and exact searches for `qqzx unregistered condition` return nothing.

The search replies were edited in one way: the registry's `nextPageToken` was removed, because the secret scan reads these random cursors as keys and this case never asks for a second page. Every other byte is as recorded.
