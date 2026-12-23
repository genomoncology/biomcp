# How does BioMCP reach AlphaGenome?

**Answer:** Through one streaming client inside `biomcp-fetch`, the only exception to [the ordinary blocking transport](what-may-make-a-network-request.md). It gives AlphaGenome's numbers for one variant, only with the user's own key and under the publisher's terms, with no plots or images.

The client makes one attempt with no retries, holds one quota permit per stream, and keeps the shared deadline, cache, recording and key rules. Only `biomcp-fetch` may depend on the streaming packages.

**Why:** Ian, October 27, 2026: "make alphagenome work". It is the one source that offers only a streaming interface, and 0.9.3 already shipped the same packages.
