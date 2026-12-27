#!/usr/bin/env bash
# Moved to bin/test. This goes when the plans begun before the move have landed.
exec "$(dirname "$0")/../bin/test" "$@"
