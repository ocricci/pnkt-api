#!/bin/sh
# Starts pnkt-api in a container: makes sure there's an APP_KEY, runs migrations, then serves.
set -e

# Without an APP_KEY from the environment, generate one once and keep it next to the database...
if [ -z "$APP_KEY" ]; then
  key_file=/app/storage/app/.app-key
  [ -s "$key_file" ] || ./pnkt-api key:generate --show > "$key_file"
  APP_KEY="$(cat "$key_file")"
  export APP_KEY
fi

./pnkt-api migrate --force
exec ./pnkt-api "$@"
