# Agent notes

- On Windows, invoke Python as `py -3`. The reference-page check needs UTF-8 mode there: `py -3 -X utf8 tools/docs.py check`; the default cp1252 decoding can fail on the docs.
- When this checkout is inside Dropbox, keep Cargo build artifacts outside it, for example with `CARGO_TARGET_DIR=C:\Users\<you>\AppData\Local\Temp\piney-target`. Linking in the checkout can hit file locks, and the padlog test's fixed `target/padlog-live-test-*` path can be flaky for the same reason; rerun it by itself before treating that failure as real.
