#!/usr/bin/env bash
# Exact Linux x64 build JDK; verify bytes before extracting or executing them.
set -euo pipefail

if [[ $# != 1 || "$(uname -s)" != Linux || "$(uname -m)" != x86_64 ]]; then
  echo 'Usage: bash scripts/install-build-jdk.sh /new/absolute/directory (Linux x64)' >&2
  exit 1
fi
jdk_destination=$1
if [[ "$jdk_destination" != /* || "$jdk_destination" == *$'\n'* || -e "$jdk_destination" ]]; then
  echo 'The JDK destination must be an absent absolute path without newlines.' >&2
  exit 1
fi
jdk_url='https://aka.ms/download-jdk/microsoft-jdk-21.0.13.1-1-linux-x64.tar.gz'
jdk_sha256='db216ae5c3a06bbaa0753a3ee538398da41ff6b44037f71c27a20bc4521733b7'
mkdir -p "$(dirname "$jdk_destination")"
jdk_archive=$(mktemp "$(dirname "$jdk_destination")/wingman-jdk-archive.XXXXXX")
jdk_stage=$(mktemp -d "$(dirname "$jdk_destination")/wingman-jdk-stage.XXXXXX")
trap 'rm -f "$jdk_archive"; rm -rf "$jdk_stage"' EXIT
curl --proto '=https' --proto-redir '=https' --tlsv1.2 --fail --show-error --location \
  --retry 3 --connect-timeout 30 --max-time 300 --output "$jdk_archive" "$jdk_url"
printf '%s  %s\n' "$jdk_sha256" "$jdk_archive" | sha256sum --check --status
tar --extract --gzip --file "$jdk_archive" --directory "$jdk_stage" --strip-components=1 --no-same-owner
python3 - "$jdk_stage" "$jdk_url" "$jdk_sha256" <<'PY'
import json,pathlib,sys
root=pathlib.Path(sys.argv[1])
release={key:value.strip('"') for line in (root/'release').read_text().splitlines()
         if '=' in line for key,_,value in [line.partition('=')]}
expected={'IMPLEMENTOR':'Microsoft','JAVA_VERSION':'21.0.13.1',
          'JAVA_RUNTIME_VERSION':'21.0.13.1+2-LTS','OS_ARCH':'x86_64','OS_NAME':'Linux'}
for key,value in expected.items():
    if release.get(key)!=value: raise SystemExit('Unexpected build JDK metadata: '+key)
(root/'wingman-jdk-provenance.json').write_text(json.dumps({
    'archive_url':sys.argv[2], 'archive_sha256':sys.argv[3], 'release':release
},indent=2)+'\n')
PY
"$jdk_stage/bin/java" -version
mv "$jdk_stage" "$jdk_destination"
if [[ -n "${GITHUB_ENV:-}" && -n "${GITHUB_PATH:-}" ]]; then
  printf 'JAVA_HOME=%s\n' "$jdk_destination" >> "$GITHUB_ENV"
  printf '%s/bin\n' "$jdk_destination" >> "$GITHUB_PATH"
fi
printf 'Verified build JDK: %s\n' "$jdk_destination"
