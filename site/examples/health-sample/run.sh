biomcp health \
  | jq -r '.result.sources[]
    | select(.source | IN("hgnc","clinvar","ctgov","pubmed","oncokb"))
    | [.source, .use, .state, (.reason // "")] | @tsv'
