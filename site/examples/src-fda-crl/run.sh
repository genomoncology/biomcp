biomcp search drug tolebrutinib --source fda-crl \
  | jq '{status, total: .result.total,
    items: [.result.items[] | {application_numbers, letter_date,
      letter_type, approval_status, company_name}]}'
