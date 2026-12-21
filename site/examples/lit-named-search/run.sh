biomcp search article "BRAF V600E resistance to vemurafenib" \
  --source litsense --limit 2 \
  | jq '[.result.items[] | {pmid, section: .sentence.section,
    sentence: .sentence.text}]'
biomcp search article vemurafenib --source pubtator --limit 2 \
  | jq '{total: .page.total, items: [.result.items[] | {pmid,
    title: .header.title}]}'
