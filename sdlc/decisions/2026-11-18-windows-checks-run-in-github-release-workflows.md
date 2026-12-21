# Where do Windows checks run?

**Answer:** In the GitHub Windows release jobs, after the local checks pass. Windows-only fixes and reruns happen there too, at release time. There is no Windows machine of our own.

**Why:** Ian, November 18, 2026, asked whether to run only the Windows part on GitHub: "Yeah, go ahead ... make that happen." The virtual machine had failed for its own reasons, not the product's.
