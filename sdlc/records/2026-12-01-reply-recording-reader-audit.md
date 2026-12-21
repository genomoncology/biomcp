# Reply recording reader audit

Ticket [1338](../tickets/1338-sweep-unread-reply-recordings.md) follows the case-input cleanup in [1326](../tickets/1326-delete-unread-native-case-inputs.md).

The inventory starts with tracked `<replay>/<source>/<request hash>.json` paths under `tests/replies`. Of 689 replay roots, 569 are named by a case's replay field, including cases explicitly selectable from `tests/retained-cases`. The table covers the other 120 roots. The transport opens one source directory under the selected root. A replay at a parent path therefore gives no evidence about separately recorded child roots.

For the remaining roots, the search followed exact paths, source file references, and paths assembled from names in code or data loaded by the proof runner. The introducing commits and adjacent READMEs helped locate former readers. General fixture traversal for licensing, packaging, or structure does not count as a behavioral reader. The license proof's explicit PMC evidence reference counts because it depends on that particular reply.

Each `None` entry identifies the data removed. Five entries identify a specific source directory so the other recordings under that path stay available. The shared results README documents the retained card recordings. The audit concerns replay directories and preserves provenance and sidecars for retained recordings.

The `unread_replies` check in `make ratchets` keeps this true. It fails on a folder of recordings that no case replay, quoted path or quoted `replies/` path names. A parent path never names a child folder, so the nested SEER and eligibility recordings stay separate. Folders that code reaches by joining a name at runtime, such as the key-check statuses, PDF failure names and saved-search snapshots, are listed with their code in the check itself. The check works per folder: a reader of one source folder counts for its siblings, so source folders such as `trial/gene/ctgov` were found by this audit, not by the check.

## Readers outside declared case replays

Paths in the first column are relative to `tests/replies`.

| Recording | Reader |
| --- | --- |
| `article/annotations/synthetic-expanded-doi` | None. |
| `article/annotations/synthetic-key-domains` | `crates/biomcp-adapters/tests/mapped_refusals/members.rs` |
| `article/citations/synthetic-cap` | `crates/biomcp-adapters/tests/custom_refusals/collections.rs` |
| `article/citations/synthetic-malformed` | `crates/biomcp-adapters/tests/mapped_refusals/members.rs` |
| `article/fulltext/live-results` | scripts/article_licenses.py reads the PMC reply named in tests/replies/article/licenses.json. |
| `article/fulltext/synthetic-cut` | `crates/biomcp/tests/runner/article_save.rs` |
| `article/get/live` | None. |
| `article/litsense/combined` | None. |
| `article/litvar/combined-rsid` | `crates/biomcp-adapters/tests/custom_refusals/collections.rs` |
| `article/litvar/kras-g12c` | None. |
| `article/pdf/timeout` | crates/biomcp/tests/runner/pdf.rs joins the name in failures(). |
| `article/pdf/unavailable` | crates/biomcp/tests/runner/pdf.rs joins the name in failures(). |
| `article/pubtator/combined` | None. |
| `article/pubtator/pubtator-gene` | None. |
| `article/saves/pdf` | `crates/biomcp/tests/runner/article_save.rs` |
| `article/search/synthetic-card-step` | `crates/biomcp/tests/runner/research.rs` |
| `article/search/synthetic-deadline` | crates/biomcp-query/tests/article_search.rs joins the replay name in recordings(). |
| `article/search/synthetic-dropped-words` | None. |
| `article/search/synthetic-mixed-dropped-words` | `crates/biomcp-adapters/tests/mapped_refusals/members.rs` |
| `article/search/synthetic-pubmed-warnings` | None. |
| `article/search/synthetic-retry` | crates/biomcp-query/tests/article_search.rs joins the replay name in recordings(). |
| `article/search/synthetic-small` | `crates/biomcp/tests/runner/cache_contention/retention.rs`, `crates/biomcp/tests/runner/cache_errors.rs`, `crates/biomcp/tests/runner/replay.rs`, `crates/biomcp/tests/runner/store_clean.rs` |
| `article/semantic-scholar/synthetic-cut` | `crates/biomcp-adapters/tests/mapped_refusals/families.rs` |
| `article/supplements/synthetic-bound-directory-size` | `release/test_security.py` |
| `article/supplements/synthetic-huge-count` | None. |
| `biomarker/synthetic-bad-value` | None. |
| `biomarker/synthetic-candidates` | None. |
| `configuration-examples` | scripts/configuration_examples.py selects this replay from REPLAYS. |
| `disease/seer-synthetic/broken` | None. |
| `disease/seer-synthetic/double` | None. |
| `disease/seer-synthetic/mismatch` | None. |
| `disease/seer-synthetic/number` | None. |
| `disease/seer-synthetic/object` | None. |
| `disease/seer-synthetic/order` | None. |
| `disease/seer-synthetic/year` | None. |
| `drug/approvals-newest` | `crates/biomcp/tests/runner/drug_approvals.rs`, `scripts/configuration_examples.py` |
| `drug/label-priority` | `crates/biomcp/tests/runner/label_priority.rs` |
| `gene/civic` | `crates/biomcp-adapters/tests/mapped_refusals/members.rs`, `crates/biomcp/tests/runner/fields_sweep.rs` |
| `gene/constraint/synthetic-429` | None. |
| `gene/constraint/synthetic-500` | None. |
| `gene/constraint/synthetic-bad-flags` | None. |
| `gene/constraint/synthetic-cut` | None. |
| `gene/constraint/synthetic-deadline` | None. |
| `gene/constraint/synthetic-error-200` | None. |
| `gene/constraint/synthetic-mixed` | None. |
| `gene/constraint/synthetic-replay-miss` | None. |
| `gene/constraint/synthetic-wrong-identity` | None. |
| `gene/expression/synthetic-429` | None. |
| `gene/expression/synthetic-500` | None. |
| `gene/expression/synthetic-cut` | None. |
| `gene/expression/synthetic-deadline` | None. |
| `gene/expression/synthetic-error-200` | None. |
| `gene/expression/synthetic-mapping` | None. |
| `gene/expression/synthetic-wrong-identity` | None. |
| `gene/oncokb-synthetic/data` | `crates/biomcp-adapters/tests/mapped_refusals/members.rs`, `crates/biomcp/tests/runner/fields_sweep.rs`, `crates/biomcp/tests/runner/licensed_cache.rs`, `crates/biomcp/tests/runner/request_keys.rs` |
| `gene/pathways/synthetic-429` | None. |
| `gene/pathways/synthetic-500` | None. |
| `gene/pathways/synthetic-cut` | None. |
| `gene/pathways/synthetic-deadline` | None. |
| `gene/pathways/synthetic-empty` | None. |
| `gene/pathways/synthetic-error-200` | None. |
| `gene/pathways/synthetic-mixed` | None. |
| `gene/pathways/synthetic-union` | None. |
| `gene/protein` | None for its hgnc, mygene and uniprot source directories. `crates/biomcp-adapters/tests/mapped_refusals/records.rs` reads only the separate synthetic-optional directory. |
| `gene/protein/synthetic-optional` | `crates/biomcp-adapters/tests/mapped_refusals/records.rs` |
| `gene/synthetic-429` | None. |
| `gwas/deadline` | None. |
| `hgnc` | `crates/biomcp-adapters/tests/batch_bounds.rs` |
| `interpro/deadline` | None. |
| `key-check/could-not-check` | crates/biomcp/tests/runner/key_check.rs joins the status in provider(). |
| `key-check/rejected` | crates/biomcp/tests/runner/key_check.rs joins the status in provider(). |
| `key-check/working` | crates/biomcp/tests/runner/key_check.rs joins the status in provider() and hosted(). |
| `local/health-budget` | `crates/biomcp/tests/runner/configuration.rs` |
| `mygene` | None for `mygene/mygene`. `crates/biomcp-adapters/tests/batch_bounds.rs` and `crates/biomcp-adapters/tests/mapped_refusals/families.rs` read only the separate synthetic-twochunks directory. |
| `mygene/synthetic-twochunks` | `crates/biomcp-adapters/tests/batch_bounds.rs`, `crates/biomcp-adapters/tests/mapped_refusals/families.rs` |
| `orcid/translated-title` | `crates/biomcp-adapters/tests/mapped_refusals/source_pages.rs` |
| `paging/walks/gwas` | crates/biomcp/tests/runner/offset_walks.rs reads the replay declared in offset_walks.json. |
| `paging/walks/pathway` | crates/biomcp/tests/runner/offset_walks.rs reads the replay declared in offset_walks.json. |
| `paging/walks/pathway-both` | crates/biomcp/tests/runner/offset_walks.rs reads the replay declared in offset_walks.json. |
| `paging/walks/pgx` | crates/biomcp/tests/runner/offset_walks.rs reads the replay declared in offset_walks.json. |
| `paging/walks/protein-features` | crates/biomcp/tests/runner/offset_walks.rs reads the replay declared in offset_walks.json. |
| `paging/walks/search-trial` | crates/biomcp/tests/runner/offset_walks.rs reads the replay declared in offset_walks.json. |
| `paging/walks/variant-candidates` | crates/biomcp/tests/runner/offset_walks.rs reads the replay declared in offset_walks.json. |
| `pathway/mixed` | None. |
| `protein/broken-body` | None. |
| `protein/rate-limit` | None. |
| `protein/server-error` | None. |
| `saved/changed/day2` | crates/biomcp/tests/runner/saved_files.rs joins day2 to the saved/changed directory. |
| `trial/bad-values` | None. |
| `trial/biomarker` | None. |
| `trial/combined-phase` | None. |
| `trial/condition-id-failed` | None. |
| `trial/count-only` | None. |
| `trial/eligibility` | None for `trial/eligibility/ctgov`. The mixed-order and unknown-heading cases declare their own child replay directories. |
| `trial/exact-conjunction` | None. |
| `trial/facility` | None. |
| `trial/funder` | None. |
| `trial/gene` | crates/biomcp/tests/runner/hgnc_sync.rs reads the hgnc source directory directly. None for trial/gene/ctgov. |
| `trial/get/NCT02032823` | None. |
| `trial/get/bad-values` | None. |
| `trial/nci/facility/synthetic-matches` | None. |
| `trial/nci/facility/synthetic-mismatch` | None. |
| `trial/nci/phase-status/native` | None. |
| `trial/phase` | None. |
| `trial/references-article` | None. |
| `trial/results` | None for the search recording in trial/results/ctgov. The card replays named by cases and trial_results.rs are separate directories. |
| `trial/results/NCT07041320` | `crates/biomcp/tests/runner/trial_results.rs` |
| `trial/sex` | None. |
| `trial/sponsor` | None. |
| `trial/status` | None. |
| `trial/until` | None. |
| `trial/updated` | None. |
| `trial/wider-criteria` | None. |
| `trial/wider-full` | `crates/biomcp-adapters/tests/ctgov_refusals.rs` |
| `vaers/live-mmr` | None. |
| `variant-population/gwas-positive` | `crates/biomcp-adapters/tests/mapped_refusals/source_pages.rs` |
| `variant/adapter-values/gnomad` | `crates/biomcp-adapters/tests/mapped_refusals/families.rs` |
| `variant/search/raw` | `crates/biomcp/tests/runner/research.rs` |
| `variant/transcripts` | None. |
| `variant/typed-section-pages` | `crates/biomcp/tests/runner/typed_section_pages.rs` |
