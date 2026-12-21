# publish-kit

Estate release orchestration: dependency-ordered publishing, rate-limit
choreography, and the preflight checks that caught real failures.

Extracted from the manual process that shipped executor-kit v0.1 through
v0.3 and uring-kit / engine-core / archive-kit releases.

## Commands (dry-run by default)

```sh
publish-kit order                  # dependency-ordered plan for this workspace
publish-kit preflight --tag v0.3.0  # local checks before anything irreversible
publish-kit publish --execute      # publish in order, waiting out rate limits
```

## What it encodes

- **Dependency order** from `cargo metadata` (dev-deps and wasm target deps
  do not constrain order; `publish = []` crates are skipped).
- **Rate-limit choreography**: crates.io's new-crate limit names its reset
  instant in the 429 message; the kit parses it and waits instead of
  failing the release.
- **Index wait**: dependents are published only after the index serves
  their dependencies.
- **Preflight**: clean tree and tag/version agreement (the checks that
  caught real mistakes).

Registry network checks (fresh-resolution consumer build, post-publish
smoke) are deliberately separate: they need network and belong to the
incident-driven gate (`inc-uring-kit-engine-core-drift`).
