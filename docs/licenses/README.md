# Exact-source license evidence supplement

This supplement records follow-up evidence for six Cargo archives that declared a license but contained no detected license/notice file. It is separate from the archive-only inventory produced by `make-cargo-sbom.py`; that inventory still correctly reports its original 453 collected files and 10 review flags. No first-party license has been selected, and this is not publisher approval for redistribution.

[Machine-readable package/file provenance](upstream-manifest.json) records the exact package version, registry archive checksum, repository, package VCS commit, retrieved paths, Git blob SHA-1 and file SHA-256. Retrieval used the official repositories through GitHub on 2026-11-28. All 11 saved files reproduce the corresponding upstream blob hashes. Four archive `Cargo.toml.orig` files also matched their exact upstream blobs; the two objc2 packages inherit workspace settings and were not marked as manifest-matched by that check.

## Findings

| Package/version | Declared license | Follow-up evidence | Remaining work |
| --- | --- | --- | --- |
| `jni-sys-macros 0.4.1` | MIT OR Apache-2.0 | [Actual MIT text](upstream/jni-rs--jni-sys/LICENSE-MIT), [Apache text](upstream/jni-rs--jni-sys/LICENSE-APACHE), and [matching crate manifest](upstream/jni-rs--jni-sys/jni-sys-macros--Cargo.toml), at [source commit](https://github.com/jni-rs/jni-sys/tree/64d77b7a5f119d7b55b4e2c169a4668067ff59e6) | Text gap has source evidence; publisher must still select the permitted alternative and determine build/runtime notice coverage. |
| `objc2-core-foundation 0.3.2` | Zlib OR Apache-2.0 OR MIT | [Root licensing policy](upstream/madsmtm--objc2/LICENSE.md), explicitly linked by the package README, at [source commit](https://github.com/madsmtm/objc2/tree/7b1abfd750a2cacaea71d6a56ecfb83cb7de560b) | Open: upstream flags uncertainty about deriving/distributing bindings from Apple SDKs. Generic license templates do not resolve that issue. Establish actual target inclusion and review before any relevant distribution. |
| `objc2-system-configuration 0.3.2` | Zlib OR Apache-2.0 OR MIT | Same exact objc2 policy/commit | Same open source-policy and target review. |
| `r-efi 6.0.0` | MIT OR Apache-2.0 OR LGPL-2.1-or-later | Exact upstream manifest matched the archive original; [repository root](https://github.com/r-efi/r-efi/tree/7e1b0322d31d625f81a5656096330934f9cd835d) and [README licensing declaration](https://github.com/r-efi/r-efi/blob/7e1b0322d31d625f81a5656096330934f9cd835d/README.md) inspected | Open: no root license-text file found at that commit. Review source/header/AUTHORS notices and target inclusion; no substitute text or license selection was invented. |
| `valuable 0.1.1` | MIT | [Actual license](upstream/tokio-rs--valuable/LICENSE) and [matching crate manifest](upstream/tokio-rs--valuable/valuable--Cargo.toml), at [source commit](https://github.com/tokio-rs/valuable/tree/9efc29b6e58cef28f6566a47aa7e142a55fead77) | Text gap has source evidence; verify exact shipped component/notice coverage. |
| `wasite 1.0.2` | Apache-2.0 OR BSL-1.0 OR MIT | [Apache](upstream/ardaku--wasite/LICENSE_APACHE_2_0.txt), [Boost](upstream/ardaku--wasite/LICENSE_BOOST_1_0.txt), [MIT](upstream/ardaku--wasite/LICENSE_MIT.txt), [README copyright/scope](upstream/ardaku--wasite/README.md) and [matching manifest](upstream/ardaku--wasite/Cargo.toml), at [source commit](https://github.com/ardaku/wasite/tree/3f7d6ad926848cd52c8d2142fdb2f43ab01ae8ec) | Text gap has source evidence; preserve the README's contributor copyright as appropriate, select the permitted alternative and verify target inclusion. |

The copied upstream manifests are evidence files, not Wingman workspace dependencies. Original relative links in copied upstream documentation have not been rewritten. Use the source URLs in the provenance manifest to review their original context.

## Boundaries and release use

These files substantiate the missing-text follow-up for three packages and expose additional uncertainty for the others. They do not prove that all six packages are inside an Android APK or Linux service binary. Cargo's resolved graph includes platform-specific and build/development dependencies; target/binary composition must be established separately.

Keep this supplement with the source review evidence. A production notices assembly must deliberately combine applicable archive notices and these verified upstream texts, record any allowed alternative selected by the publisher, preserve required copyright/notice information, and recheck against the final artifact. The current archive-only notice generator has not been silently changed to treat this supplement as automatic legal clearance. Other bundled native/data/source-header obligations remain outside this focused six-package follow-up.

To check copied-file integrity locally:

```sh
python3 - <<'PY'
import hashlib, json
from pathlib import Path
root = Path.cwd()
record = json.loads((root / 'docs/licenses/upstream-manifest.json').read_text())
for item in record['files']:
    content = (root / item['local_path']).read_bytes()
    assert len(content) == item['bytes']
    assert hashlib.sha256(content).hexdigest() == item['sha256']
    blob = b'blob ' + str(len(content)).encode() + b'\0' + content
    assert hashlib.sha1(blob).hexdigest() == item['upstream_blob_sha1']
print('Verified', len(record['files']), 'upstream evidence files')
PY
```

Revisit this evidence after any corresponding package/archive/VCS change. Do not replace the immutable source references with a moving branch or a generic license website.
