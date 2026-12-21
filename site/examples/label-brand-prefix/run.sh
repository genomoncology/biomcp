biomcp get drug Wellbutrin label --label-section boxed_warning \
  | jq '{status, incomplete,
    chosen: .result.identity.name, route: .result.identity.route,
    reason: .result.identity.name_resolution.reason,
    text: (.result.label.data.text[0:120] + "...")}'
