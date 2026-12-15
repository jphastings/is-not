---
# ISNOT-6tt5
title: Lens for webcomics on BlamPow
status: completed
type: feature
priority: normal
created_at: 2026-12-15T09:19:09Z
updated_at: 2026-12-15T09:27:18Z
parent: ISNOT-kgev
---

work.sequential.series is a webcomic series (BlamPow is the reader and publisher). New subject type `webcomic`. The title is an array of `{lang, text}`, which the dotted title paths can't reach, so the paths learn to index arrays and the lens uses the first title the author lists. BlamPow series pages declare `at:canonical`. Chapters (work.sequential.chapter) are out of scope.

- [x] Title paths can index into arrays
- [x] Vendor the published lexicon and add the lens
- [x] Fixtures from real records
- [x] `webcomic` in the review lexicon's knownValues

## Summary of Changes

Added the `work.sequential.series` lens and the `webcomic` type. Title paths accept a numeric segment for arrays. A series titled in several languages uses whichever its author lists first, not `nativeLanguage`. `lexicons/at/isnot/review.json` still has to be republished with `goat lex publish ./lexicons` for the new known value to reach the network.
