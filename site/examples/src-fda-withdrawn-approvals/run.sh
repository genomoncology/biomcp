biomcp search drug tazemetostat --source fda-withdrawn-approvals \
  | jq '{status, items: [.result.items[] | {drug, approval_date,
    withdrawal_date, indication: (.indication[0:90] + "...")}]}'
