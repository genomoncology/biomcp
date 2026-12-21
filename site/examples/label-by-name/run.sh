biomcp get drug minoxidil label --label-section boxed_warning \
  | jq '{status, incomplete,
    chosen: .result.identity.name, route: .result.identity.route,
    reason: .result.identity.name_resolution.reason,
    hint: .result.hint,
    next: [.next[].args | join(" ")][:2]}'
