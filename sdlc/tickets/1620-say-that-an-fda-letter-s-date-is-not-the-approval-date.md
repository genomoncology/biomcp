# 1620 — Say that an FDA letter's date is not the approval date

Status: COMPLETE.
Landed: 3266c3136d8f910501936547c66cac3dce81ebc0

## Outcome

A drug approvals reply says that the dates on FDA's documents are not the decision dates, whenever the two differ on the page.

On December 18 an agent told a user that Welgemda (NDA220905) was approved on November 24, 2026. FDA approved it on November 23: the letter was signed that day and openFDA's status date agrees. BioMCP shows both dates, but nothing says the document's date is when FDA filed the document. In our recorded FDA replies, 4,958 of 5,337 approval letters carry a later date than the decision.

## Proof

A recorded approvals reply whose letter date differs carries the notice on the CLI and over MCP. One whose dates all agree does not.
