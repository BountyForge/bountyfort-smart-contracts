#!/bin/bash
set -e

echo "Running BountyFort unit tests..."

cargo test --package bountyfort

echo "Tests complete."
