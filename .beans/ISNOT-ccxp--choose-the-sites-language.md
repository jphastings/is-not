---
# ISNOT-ccxp
title: Choose the site's language
status: draft
type: feature
created_at: 2026-12-15T09:40:55Z
updated_at: 2026-12-15T09:40:55Z
parent: ISNOT-kgev
---

The site's language follows the browser's, with no way to choose another: a Spanish speaker whose browser is in English can't get Spanish, and nor can someone reading Spanish write a review in English (reviews are saved in the page's locale).

Needs a design before building. Bringing back paraglide's `cookie` strategy needs a new `cookieName`, because visitors hold `PARAGLIDE_LOCALE=en` cookies they never asked for.
