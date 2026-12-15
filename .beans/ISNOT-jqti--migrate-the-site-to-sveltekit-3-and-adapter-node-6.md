---
# ISNOT-jqti
title: Migrate the site to SvelteKit 3 and adapter-node 6
status: todo
type: task
priority: deferred
created_at: 2026-12-15T09:09:29Z
updated_at: 2026-12-15T09:09:29Z
parent: ISNOT-kgev
---

Waiting for a stable TypeScript 7.1 (JP's decision). SvelteKit 3 and svelte-check accept TypeScript `^6 || ^7.1`, not 7.0, so do the TypeScript 7 upgrade in the same piece of work.

The security advisories still open against SvelteKit 2 concern remote functions, `query.batch`, prerendered pages and routes that match a leading `//`, none of which the site uses. If that changes, this stops being deferrable.

Known to affect us, from the changelog (not tried):

- `$lib` becomes `#lib` with explicit file extensions, across most of `web/src`.
- External redirects are forbidden by default, which breaks the sign-in redirect to the PDS in `web/src/routes/oauth/login/+server.ts`.
- adapter-node 6 serves static files from a table built at adapt time instead of sirv: check `/.well-known/did.json` and `/.well-known/atproto-did`, and the CLAUDE.md note about sirv.
- `fail()` statuses become the real HTTP status.
- adapter-node drops its `ORIGIN` variable. We read `WEB_ORIGIN` through `envPrefix: 'WEB_'`, and `oauth.ts` reads it too.
- `RequestEvent` and `Cookies` move to `$app/server`.
- The tsconfig is written somewhere else.
- Enhanced cross-page form actions now navigate to the action's page.
