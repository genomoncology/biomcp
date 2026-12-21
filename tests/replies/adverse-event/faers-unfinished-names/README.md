# FAERS drug-name lookup failures

The FAERS replies and the ChEMBL copy for valsartan come from the public replies in
`faers-names-by-default` and `faers-widened-names`. The HTTP 503 replies are authored
to reproduce a name-source outage while FAERS stays available. They carry no fetch
time and introduce no artificial delay.
