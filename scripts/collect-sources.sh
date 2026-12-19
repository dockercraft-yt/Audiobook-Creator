#!/usr/bin/env bash
# Collects the source code of the copyleft packages (GPL/LGPL/MPL) in the Docker image – for the GitHub release.
# Based on the package database of the image: for each package exactly that revision of the Alpine build recipe (aports).
# Usage: scripts/collect-sources.sh <image> <output-folder>
set -euo pipefail
image="${1:?image missing}"
mkdir -p "${2:?output folder missing}"
out="$(cd "$2" && pwd)"

docker run --rm -u root "$image" sh -c 'cat /lib/apk/db/installed 2>/dev/null || cat /usr/lib/apk/db/installed' > "$out/apk-db.txt"
# Package list: name, version, license, origin package, aports commit
awk -F: -v OFS='\t' '
  $1=="P"{p=$2} $1=="V"{v=$2} $1=="L"{l=substr($0,3)} $1=="o"{o=$2} $1=="c"{c=$2}
  /^$/ { if (p!="") print p,v,l,o,c; p=v=l=o=c="" }
  END  { if (p!="") print p,v,l,o,c }' "$out/apk-db.txt" | sort > "$out/packages.tsv"
rm "$out/apk-db.txt"
awk -F'\t' -v OFS='\t' '$3 ~ /GPL|MPL/ {print $4,$5}' "$out/packages.tsv" | sort -u > "$out/copyleft.tsv"
[ -s "$out/copyleft.tsv" ] || { echo "No packages found – check the package database" >&2; exit 1; }

docker run --rm -i -v "$out:/out" -e OWNER="$(id -u):$(id -g)" alpine:3.25 sh -eu <<'INNER'
apk add --no-cache -q abuild git
# Fetch from Alpine's own mirror first (some upstream servers are very slow); abuild falls back to the original URL.
export DISTFILES_MIRROR="https://distfiles.alpinelinux.org/distfiles/v$(cut -d. -f1,2 /etc/alpine-release)"
# Official GitHub mirror of aports: gitlab.alpinelinux.org rejects GitHub's runners (HTTP 418).
git clone -q --filter=blob:none --no-checkout https://github.com/alpinelinux/aports.git /aports
cd /aports
mkdir -p /work/sources
while IFS="$(printf '\t')" read -r origin commit; do
  dir=""
  for repo in main community; do
    git cat-file -e "$commit:$repo/$origin/APKBUILD" 2>/dev/null && dir="$repo/$origin" && break
  done
  [ -n "$dir" ] || { echo "APKBUILD missing: $origin ($commit)" >&2; exit 1; }
  echo "== $origin ($commit)"
  git archive "$commit" "$dir" | tar -x -C /work/sources
  (cd "/work/sources/$dir" && SRCDEST="$PWD/distfiles" abuild -F -q fetch verify </dev/null)
done < /out/copyleft.tsv
# Symbolic links (abuild creates them under src/) are not needed.
rm -rf /work/sources/*/*/src
tar -C /work -cf /out/docker-image-sources.tar sources
chown -R "$OWNER" /out
INNER
rm "$out/copyleft.tsv"
ls -la "$out"
