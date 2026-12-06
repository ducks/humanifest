# Humanifest launch plan

The intended public name is Humanifest, repository humanifest, domain humanifest.dev.
The owner subsequently approved renaming the GitHub repository to
https://github.com/ducks/humanifest. The rename is complete; the local origin,
package metadata and site links now use that name.

## Domain purchase using namecom-cli

The owner requested planning with `~/dev/namecom-cli`. Its documented workflow:

```sh
cd ~/dev/namecom-cli
./namecom buy humanifest.dev --years 1 --dry-run
# After reviewing the live quote and obtaining purchase approval:
./namecom buy humanifest.dev --years 1
./namecom show humanifest.dev
```

The dry run only quotes availability and the requested registration term. Purchase
requires an interactive terminal and exact `BUY domain PRICE USD` confirmation;
it rechecks the quote before submission. Review account defaults for contacts,
nameservers, privacy and auto-renew. Quoted USD registration pricing excludes any
applicable VAT; review renewal pricing separately. Never put credentials in this
repository, commands or documentation.

The owner approved a one-year purchase after the 2026-12-05 live quote: USD
14.99 registration, USD 22.99 quoted renewal, plus applicable VAT. Purchase
completed successfully: USD 14.99 paid, expiry 2027-12-05T20:33:58Z, privacy
and auto-renew enabled. The private receipt remains in the local Name.com
purchase journal. No DNS or hosting changes were made.
Future purchases require separate authorization. On an uncertain purchase result, inspect
the existing recovery record and Name.com orders; never blindly retry or delete
the guard. Registration alone does not configure DNS or host a website.

After ownership is confirmed, separately approve hosting/DNS, publish the schema
at its stable URL, and
review release artifacts. Keep domain/registry receipts out of the public repo.
