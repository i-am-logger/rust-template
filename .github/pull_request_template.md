## What does this change and why?

<!-- The "why" matters more than the "what" — the diff already shows what changed. -->

## Checklist

- [ ] `dev-ci` passes locally (see [CONTRIBUTING.md](../CONTRIBUTING.md)) — every gate
- [ ] Commits were made with `dev-commit` and follow [Conventional Commits](https://www.conventionalcommits.org/) with a scope, so radicle-release computes the right version bump
- [ ] Any new check was added as a `tasks."test:*"` entry in `devenv.nix` and named in `enterTest`
- [ ] No hand-edited version numbers — radicle-release owns `Cargo.toml`'s version and `CHANGELOG.md`
