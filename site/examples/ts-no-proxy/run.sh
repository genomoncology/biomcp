env -u no_proxy NO_PROXY='localhost,::1,10.0.0.0/8' biomcp --offline health \
  | jq '{status, notices: (.result.configuration.notices // [])}'
