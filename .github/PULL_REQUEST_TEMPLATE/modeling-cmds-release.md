## Changes included in this release

<!-- Link the API feature PRs included in this version. -->

## Release checklist

- [ ] Confirm the listed API feature PRs are merged and included in this release.
- [ ] If an Engine PR is required, confirm it is ready under the applicable workflow in the [contribution guide](https://github.com/KittyCAD/modeling-api/blob/main/CONTRIBUTING.md).
- [ ] Merge this release PR.
- [ ] Run `just finish-release modeling-cmds` while the release commit is at the tip of `main`.
- [ ] Confirm Cargo can resolve the published crate version from crates.io.

## Engine handoff

<!-- Link the Engine PR. Remove checklist items that do not apply to this release. -->

- [ ] For coordinated changes, replace the Git patch with the published crate version.
- [ ] For follow-up changes, confirm the Engine PR uses the published crate version.
- [ ] Verify Engine CI passes against the published crate version.
- [ ] Merge the Engine PR.
