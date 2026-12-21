# Exact condition follow-up recordings

BioMCP recorded both ClinicalTrials.gov replies live with `--record` in job j50774. The broad search for `neuronal ceroid lipofuscinosis` returned ten rows; the first registers `Juvenile Neuronal Ceroid Lipofuscinosis` first, and the ninth registers `Neuronal Ceroid Lipofuscinosis`. Running the emitted exact-condition command for that spelling returned 29 matches. Since the exact search also covers the condition's other letter cases (1416), BioMCP recorded that command's broad spelling read and its exact search over the three letter cases live with `--record` on 2026-12-08; it still returned 29. The replay uses the version reply captured with the broad search.

The search replies were edited in one way: the registry's `nextPageToken` was removed, because the secret scan reads these random cursors as keys and this case never asks for a second page. Without the token the replay reads each page as the last one. Every other byte is as recorded.
