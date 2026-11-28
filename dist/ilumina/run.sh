#!/bin/bash
# Ilumina - Drawing App for Children
# This script runs the application from the current directory

SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
cd "$SCRIPT_DIR"

# Run the application
./ilumina "$@"
