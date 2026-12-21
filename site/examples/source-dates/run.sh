biomcp search pgx --gene CYP2D6 --source cpic --limit 1 \
  | jq -c '.sources[] | {source, state, copies}'
biomcp search drug Zelboraf --source openfda-label --limit 1 \
  | jq -c '.sources[] | {source, state,
    dates: [.notices[]? | select(.data_date) | .message]}'
