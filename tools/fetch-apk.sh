#!/bin/bash
# fetch-apk.sh <run id> <dir>: resumable download of a run's APK artifact (gh + curl)
set -e
R=${REPO:-$(gh repo view --json nameWithOwner -q .nameWithOwner)}; mkdir -p "$2"; cd "$2"
id=$(gh api repos/$R/actions/runs/$1/artifacts -q '.artifacts[]|select(.name=="apk").id')
for i in $(seq 40); do
  url=$(curl -s -o /dev/null -w '%{redirect_url}' -H @<(echo "Authorization: Bearer $(gh auth token)") https://api.github.com/repos/$R/actions/artifacts/$id/zip)
  curl -sS -f -C - --speed-limit 2000 --speed-time 20 -o apk.zip "$url" && break || sleep 2
done
unzip -oq apk.zip && ls -l
