# What may make a network request?

**Answer:** Only `biomcp-fetch`. It owns the clients, deadlines, quotas, retries, size limits, reply cache, recording, replay and file downloads. An adapter declares its source and reads replies. It makes no client, never sleeps and never reads the environment.

- Ordinary requests use one blocking client. [AlphaGenome's stream](how-does-biomcp-reach-alphagenome.md) is the one exception, inside the same crate.
- Quotas belong to a declared source, never to an address.
- A source that needs a key gets no request without it.
- Replay serves recordings and reports a missing one. Offline mode sends nothing.
- An explicit proxy wins over the environment's. Added certificates extend the platform's.

**Why:** Ian, October 23, 2026. 0.9 had 29 private request helpers and 3 retry paths, so a fix in one missed the rest.
