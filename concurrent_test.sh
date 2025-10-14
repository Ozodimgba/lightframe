#!/bin/bash

FUNC_ID_1="_eu3b1h2oT"
FUNC_ID_2="IbsKrsgjPY"
FUNC_ID_3="CMhsZ1w87o"

# Execute all three functions simultaneously
echo "Launching 3 concurrent executions..."

curl -X POST http://127.0.0.1:8080/functions/$FUNC_ID_1/execute \
  -H "Content-Type: application/json" -d '{"args": "request-1"}' &

curl -X POST http://127.0.0.1:8080/functions/$FUNC_ID_2/execute \
  -H "Content-Type: application/json" -d '{"args": "request-2"}' &

curl -X POST http://127.0.0.1:8080/functions/$FUNC_ID_3/execute \
  -H "Content-Type: application/json" -d '{"args": "request-3"}' &

wait

echo "All executions completed"