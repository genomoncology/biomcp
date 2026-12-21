# WHO eEML empty result with a rejected name lookup

BioMCP recorded these public replies in job j50697 with
`biomcp --record DIR get drug lopinavir/ritonavir essential-medicines --source who-eml`.
The WHO eEML search returned no match. MyChem rejected a name lookup.
The replay keeps the recorded responses unchanged.

The `drug-who-eml/stale-alias-miss` trial primes its isolated cache using a synthetic
empty successful MyChem reply. It then expires MyChem and replays the original
rejection, leaving the recorded WHO response current.

Attribution: WHO electronic Essential Medicines List (eEML), World Health Organization, 2020.
https://list.essentialmeds.org/ (beta version 1.0). Licence: CC BY 3.0 IGO.
