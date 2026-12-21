# Download the gencc bundle first when this machine lacks it and a read cannot
# fetch it in time; the page shows show.sh.
biomcp get disease MONDO:0007947 gene-validity --source gencc --section-limit 1 2> /dev/null \
  | jq -e '.status != "failed"' > /dev/null || biomcp sync gencc > /dev/null
bash show.sh
