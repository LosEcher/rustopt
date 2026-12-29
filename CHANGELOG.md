# Changelog

## 0.1.0 — 2026-12-29

First public release.

- `plan`: measure a matrix of release-profile variants with real builds, guard
  the unsafe ones (e.g. `panic = "abort"`), and recommend the smallest safe
  variant; `--variants a,b,c`, `--dry-run`, `--work-dir`, `--offline`.
- `check`: compare the shipped profile's artifact size with `--budget`
  (`0` within budget · `1` over · `2` could not judge); `--build-profile` names
  the profile that actually ships.
- `current` passes no `--config` overrides and therefore measures the manifest's
  effective `[profile.release]`; pinned by `tests/fixtures/profile`
  (`current` 323,616 B vs `default` 431,328 B on the fixture).
- `ledger`: read the event-sourced run log; `clean`: reclaim work dirs.
- `plan` exits `2` for `partial`/`error` verdicts (the whole matrix was not
  judged), and `0` only for `ok`/`dry-run`.
