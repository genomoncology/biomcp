biomcp variant population CA123643 \
  | jq '{schema, status,
    result: {population: {data: (.result.population.data
      | {dataset, exome: (.exome | {ac, an})})}},
    sources: [.sources[] | {source, state}],
    problems}'
