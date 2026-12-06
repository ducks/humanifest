# Humanifest landing page

Dependency-free static HTML/CSS. No analytics, remote fonts, JavaScript, forms or
model integrations. Relative assets work at either a project Pages path or a
custom domain. Repository links intentionally use the existing whoami-spec remote
until the owner approves its rename. Update links and install commands together.

Preview from the repository root:

```sh
make site-preview
```

Visit http://127.0.0.1:8094. The server binds only to loopback.

The manual `pages.yml` workflow uploads this directory. After approval, push the
reviewed changes, enable GitHub Pages with GitHub Actions as its source, and run
“Deploy Humanifest landing page.” The workflow does not enable Pages automatically
and does not run on push. Domain/DNS configuration and HTTPS enforcement are
separate deployment steps. No CNAME file is committed before the domain is
configured with GitHub. Nothing here changes DNS or publishes by itself.
