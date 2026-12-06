# Humanifest landing page

Static HTML/CSS with no browser-side dependencies. No analytics, remote fonts, JavaScript, forms or
model integrations. Relative assets work at either a project Pages path or a
custom domain. Repository links and install commands use ducks/humanifest.

Preview from the repository root:

```sh
make site-preview
```

The preview target renders `SPEC.md` into `site/spec.html` and
`docs/GETTING_STARTED.md` into `site/get-started.html` using Python
Markdown (included in the Nix shells and scripts/requirements-validation.txt).
Run `make site-build` after editing the spec during an existing preview session.
The generated pages are ignored by Git; edit SPEC.md, docs/GETTING_STARTED.md,
or scripts/templates/document.html,
never the output. CI and Pages regenerate it from the checked-out revision.
Relative document links resolve to the GitHub repository; section anchors stay local.

Visit http://127.0.0.1:8094. The server binds only to loopback.

The manual `pages.yml` workflow uploads this directory. After approval, push the
reviewed changes, enable GitHub Pages with GitHub Actions as its source, and run
“Deploy Humanifest landing page.” The workflow does not enable Pages automatically
and does not run on push. Domain/DNS configuration and HTTPS enforcement are
separate deployment steps. No CNAME file is committed before the domain is
configured with GitHub. Nothing here changes DNS or publishes by itself.

The local preview currently runs as the transient user service
`humanifest-preview.service`, independent of tool sessions. To stop it, run
`systemctl --user stop humanifest-preview`. Rebuild pages with `make site-build`;
the running server serves the updated files without a restart.
