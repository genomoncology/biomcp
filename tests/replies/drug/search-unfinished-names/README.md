# Drug search with unfinished name lookups

The metformin recall response was recorded from the public source in
`drug/recall-widened-names`. The MyChem HTTP 503 responses are authored for the
recorded name requests, including the ChEMBL copy read through MyChem. The
authored responses carry no fetch time or artificial delay.

The EMA medicine and referral rows are the synthetic rows copied from
`drug/ema-synthetic`, with the two Tibsovo rows named `Tibsovo tablet` and
`Tibsovo capsule` so searching `Tibsovo` exercises the non-exact EMA name
widening path. The MyChem HTTP 503 responses for Tibsovo are authored the
same way as those for metformin.
