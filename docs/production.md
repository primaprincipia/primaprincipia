# Production

The site runs at <https://primaprincipia.org>, on
[Bunny](https://dash.bunny.net). A container renders the pages, and a CDN in
front of it answers most requests. A database has the accounts of our readers,
and what they have finished.

This file has what the code can't tell, mostly settings in Bunny's dashboard.
Change it together with them.

## Deployment

Every push to `main` is deployed, if all checks pass. In
`.github/workflows/check.yml`:

1. `image` builds the container image from the files that the browsers have
   checked, and tests that it runs.
2. `publish` pushes it to `ghcr.io/primaprincipia/primaprincipia`, tagged with
   the commit and as `latest`.
3. `deploy` runs `.github/deploy.sh`. It tells Bunny to use the new image, and
   waits until Bunny has finished the update and `/api/version` only answers
   with the new commit. Then it clears old pages from the CDN.

Bunny starts new containers before it stops old ones. If a new one doesn't get
healthy within ten minutes, Bunny brings the old ones back, and then tries
again. The job fails after 15 minutes.

Without clearing them, old pages would stay for up to an hour, and refer to
files that the new container doesn't have. Only answers with the tag `changing`
are cleared, which the server sets in `cdn-tag`. Files with a hash in their name
stay, for readers who still have an older page open. The CDN may forget them at
any time though, so this doesn't always help.

### Going back to an older version

Every commit on `main` since the first deployment has an image. Either choose
its tag in the container settings of the app, or run this with a token:

    APP=8ODK78U0F9WJJHN ZONE=7277518 SITE=https://primaprincipia.org \
        BUNNY_TOKEN=<token> .github/deploy.sh <full commit hash>

Images from before `/api/version` existed work too, but the script can't see
them, and fails after 15 minutes. Clear the cache by hand then, with "Purge
Cache" in the pull zone. The next push to `main` deploys the newest version
again, so revert the commit as well.

## Container

| Setting | Value |
| --- | --- |
| App | `8ODK78U0F9WJJHN` |
| Containers in the app | One, or else `deploy.sh` stops |
| Port | 8080 |
| Readiness check | HTTP GET, `/api/health`, port 8080 |

The image contains all settings that the server needs, see `Containerfile`. It
has no shell, so Bunny's console can't open one.

## Database

Bunny Database, which is still a public preview. Data is stored in Frankfurt.
"Add Secrets to Magic Container App" on its Access page sets the address and the
token in the container. Without them the site runs as well, only without
accounts. The log says which one it is.

When the server starts, it makes all changes to the tables that are still
missing, see `backend/src/database.rs`. Going back to an older image doesn't undo
them.

There are no backups yet.

## Logging in

Anyone can create an account, even though the site is a prototype. It still
needs backups and a privacy policy.

Without a database, or without the settings of at least one provider, no page
offers to log in:

| Provider | Settings | Where to get them |
| --- | --- | --- |
| GitHub | `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` | [New OAuth app](https://github.com/settings/applications/new), better in the organisation |
| Google | `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` | [Google Cloud](https://console.cloud.google.com/auth/clients), a client of the type "Web application" |

Both ask for the address that they lead back to, which has to match exactly:
`https://primaprincipia.org/api/login/github/callback`, and the same with
`google`. Logins only work on `primaprincipia.org`, which `www` redirects to.

To try it locally, create separate apps with `http://localhost:3000` instead, and
put the settings into `.env`, which `just serve` reads.

Never set `LOGIN_TEST_SERVER`. It is for our checks, and lets anyone in as
anyone.

## CDN

The pull zone is `7277518`. Its hostnames are `primaprincipia.org`,
`www.primaprincipia.org` and `mc-mh26d034ap.bunny.run`, which Bunny chose. New
ones belong into the same zone. The domain is registered at Namecheap, and its
DNS is at Bunny, still without DNSSEC.

An edge rule redirects `*://www.primaprincipia.org*` to
`https://primaprincipia.org{{path}}`, which includes the query string. The
address that Bunny chose shows the site itself, but nobody can log in there.

The server decides what may be kept and for how long, in `backend/src/site.rs`.
The CDN only has to follow that:

| Setting | Value | Why |
| --- | --- | --- |
| Smart Cache | Off | It never keeps pages or WebAssembly |
| Request Coalescing | Off | It gives one reader's answer to others |
| Disable Cookies | Off | It removes cookies from answers, so nobody could log in |

The CDN ignores query strings, so `/en?a` and `/en?b` get the same answer. What
an answer depends on has to be in the path. What a page shows is at `/content`
followed by the path of the page for that reason.

Request Coalescing looks useful, but also applies to answers that must not be
shared. When we tried it, German readers who opened `/` at the same time as
English ones were sent to the English page. With accounts, it could show
someone else's data.

To see what the CDN does, look at `cdn-cache` in its answers:

    curl -sI https://primaprincipia.org/en | grep -i cache

The second request for a page should say `HIT`. `/` and everything below `/api`
should always say `MISS`, with `cache-control: no-store`.

## Secrets

| Name | Where | What it may do |
| --- | --- | --- |
| `BUNNY_TOKEN` | GitHub, environment `production` | `MagicContainers.Update` for the app, `PullZone.Purge` for the zone |
| `BUNNY_DATABASE_AUTH_TOKEN` | Container settings in Bunny | Read and write the database |
| `GITHUB_CLIENT_SECRET`, `GOOGLE_CLIENT_SECRET` | Container settings in Bunny | Ask the providers who logs in |

Only jobs on `main` can use the environment. `BUNNY_TOKEN` is a
[scoped API key](https://dash.bunny.net/account/scoped-api-keys), and these
expire. Deployments fail from then on, so replace it in time. They can't be
changed either, so new permissions need a new key.

GitHub creates the token for GHCR by itself.

## While it is a prototype

Every page says that it is a prototype, and the server asks search engines not
to list anything. To change that, remove `Prototype` in `frontend/src/pages.rs`
with its styles, translation and check, and `unlisted` in `backend/src/site.rs`.
