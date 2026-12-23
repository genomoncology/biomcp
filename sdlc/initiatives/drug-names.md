# One answer to which drug a name means

Status: an idea for after 1.0.1. Ian paused it on December 20, 2026: "I'm fine with that decision around the design. Go ahead and pause that ticket."

**What:** One place decides which drug a typed name means, and every drug command and source gets the same answer with its reason. Today about 7,500 lines in 25 files guess it live, source by source, and 60 changes touched them in 30 days.

**Done when:**

- Every row of the recorded table, 1,058 real names with the right drug or the right refusal, gives its answer.
- The old paths are gone, and a lookup makes no more requests than before.
- Public commands, arguments and reply formats are unchanged.

## Design

**Try a local table of drug names first.** A trial on December 20, 2026, ran 694 typed names through a table built from FDA's UNII names and substance records, FDA's NDC product list and RxNorm's prescribable subset. It gave one answer for 656, several for 6 and none for 32. Of 451 rows that could be checked, 415 agreed, 20 were missing and 16 differed.

- Missing: combination packs, products no longer sold in the US and new code names.
- Product lists come before substance names. FDA's substance names give Ziac and Lotensin HCT one ingredient.
- The useful data is about 9 MB compressed. openFDA's data is CC0 unless marked otherwise, and the prescribable RxNorm subset needs no licence. Full RxNorm does, and isn't used.

The [earlier design](../designs/1608-drug-names.md) keeps the live reads and joins them into one decision. Its rules for ranking and for what an adapter must report hold either way. [What a build must keep and prove](../ideas/1608-one-place-decides-which-drug-a-name-means.md) is written down for when this starts.

Open: what counts as the same drug across brands, salts, combinations and countries, decided once for every source.
