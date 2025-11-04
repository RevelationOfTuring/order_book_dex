#!/bin/bash

set -e 


if [ $# -eq 0 ]; then
    echo "Shell error: Please provide the exact integration test function name"
    exit 1
fi

TEST_FUNCTION_NAME=$1

echo "🚀 Run test: $TEST_FUNCTION_NAME"
echo "Execute: cargo test --package integration_tests --lib -- $TEST_FUNCTION_NAME --exact --show-output "

cargo test --package integration_tests --lib -- "$TEST_FUNCTION_NAME" --exact --show-output 