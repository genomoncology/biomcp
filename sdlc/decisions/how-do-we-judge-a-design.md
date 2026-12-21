# How do we judge a design or a change?

**Answer:** By three tests of equal weight: the least code we own, the easiest to maintain, and fast. A reviewer rejects a layer, wrapper, copy, type or dependency the behavior doesn't need.

A dependency isn't free. The commit that adds one says what code it saves, what upkeep it adds and whether it is on a hot path. Case by case, depend on a mature crate, copy in MIT or Apache code, or write our own. No GPL, LGPL or AGPL code.

**Why:** Ian, for all his projects: "I want the cleanest best approach, least code, easiest to maintain and fast." Then: "That's what I want for everything."
