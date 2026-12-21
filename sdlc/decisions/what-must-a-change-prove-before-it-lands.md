# What must a change prove before it lands?

**Answer:** Its recorded cases, the landing gate and a review pass. A live source that is down, slow or rate limited never holds a landing: the change lands with what its recordings prove, and a follow-up captures the missing replies. The nightly live run finds drift afterwards, and each drift becomes a bug.

A change people can see (a command, option, filter, source, setting, key name, output field or tool) updates `release/notes.md` in the same change.

**Why:** The PM, October 24, 2026: an outage elsewhere says nothing about our code. On the notes, Ian, November 16, 2026: "Yeah, you can do all six of those."
