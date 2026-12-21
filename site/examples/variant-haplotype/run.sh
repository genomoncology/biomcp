biomcp variant assertions clinvar:441268 --source clinvar \
  --assertion VCV000441268 --version 5 \
  | jq '.result.assertions[0].statement
    | {subject, classification: .classification.label}'
