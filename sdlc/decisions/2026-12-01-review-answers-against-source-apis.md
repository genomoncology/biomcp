# Review BioMCP answers against the source APIs

Ian, December 1, 2026, on the fourteen questions in the [quality review](../records/2026-11-29-quality-and-test-review.md#questions-for-a-clinical-reviewer).

> This is just a proxy server, so there's not any interpretation needed. All you need to do is clearly specify whether the API is generating the right answer. And if the question doesn't mirror exactly what the API is responding with, then it's a bad question.

Compare the caller’s question, the actual upstream request and response, and the answer BioMCP returns. Use the source documentation to check what a field or an endpoint means. Fix a verified mismatch in BioMCP. Rewrite an evaluation question that asks for something the source does not answer. If source evidence is missing, identify what still needs to be checked.

This replaces the instruction to refer these questions to a clinical reviewer in the [November 30 decision](2026-11-30-fix-every-review-finding.md).
