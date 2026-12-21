biomcp search trial --condition 'uveal melanoma' --phase 3 --limit 3 \
  --save-as uveal-phase3 | jq -c '{status, total: .page.total}'
biomcp saved list add braf-genes --entity gene BRAF | jq -c '{status}'
biomcp saved note braf-genes --item BRAF 'Check V600E trials' \
  | jq -c '{status}'
biomcp saved show | jq '.result | del(.searches[].request_key)'
biomcp saved changed uveal-phase3 \
  | jq -c '.result.changes[] | {search, state, total: .to.total}'
