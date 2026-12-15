---
# ISNOT-wcbr
title: Lens for plyr.fm tracks
status: completed
type: feature
priority: normal
created_at: 2026-12-15T09:19:09Z
updated_at: 2026-12-15T09:27:18Z
parent: ISNOT-kgev
---

fm.plyr.track records are tracks people publish on plyr.fm. The subject is the track: type `music-track`, titled `title (artist)` like the rocksky song lens. No external identifiers on the record. plyr.fm track pages declare `at:canonical`, so pasting a link finds the record.

- [x] Vendor the published lexicon and add the lens
- [x] Fixture from a real record

## Summary of Changes

Added the `fm.plyr.track` lens, its vendored lexicon and a fixture. Also fixed the TypeScript fixture walk for checkouts whose path contains a space.
