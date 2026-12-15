# Adding a new modeling command

 - In `def_enum.rs`, under the `mod each_cmd`, add your new `struct MyNewCommand` with one field for each parameter the command has.
 - In `ok_response.rs` add the response struct, in the `define_ok_modeling_cmd_response_enum!` macro.
   - If your command doesn't respond with any data, create a struct with no fields.

# Developing API and Engine **together**

1. Develop API work on branch
1. In engine set API branch via 
   ```
   [patch.crates-io]
   kittycad-modeling-cmds = { git = "https://github.com/KittyCAD/modeling-api.git", branch = "my-branch" }
   ```
1. Open API PR
1. Open engine PR that points to branch
1. Get API PR approvals
1. Get engine PR approvals

**Critical Section**

1. Merge API PR (must not be done until ready to merge engine)
1. Release API PR
1. Update engine PR off-patch and merge engine PR


# Developing API with Engine **followup**

** THIS ONLY WORKS IF WE ARE ADDING A NEW API AND GETTING `Not Implemented Yet`
FROM ENGINE IS NOT AN ISSUE** 

1. Develop API work on branch
1. Open API PR
1. Get API PR approvals
1. Create Engine PR with
    1. **proposed** new version of modeling api (to be released)
    1. update modeling command branches to be exhaustive ([past
       example](https://github.com/KittyCAD/engine/pull/5595/changes/db42e2c52b73574faf91277979a96e9ae23ca0cb) 


**Critical Section**

1. Merge the API feature PR into `main`.
1. Release API PR
1. Merge Engine PR 


# Releasing a crate



This repo uses a `justfile`. Be sure to [install `just`](https://github.com/casey/just?tab=readme-ov-file#packages) if you haven't already.

 - Create a release branch: `just start-release modeling-cmds`.
 - Open a release PR. For `modeling-cmds`, use the checklist link printed by `just start-release`.
 - Merge the PR
 - Check out main, `git pull` to get the release commit, then run `just finish-release modeling-cmds`.

The `just` scripts above accept any workspace member as their first argument. For example, you could replace `modeling-cmds` with `modeling-cmds-macros` there.

## Note on semver

The `just` scripts also accept a second arg, which defaults to `patch` -- this is the kind of semver bump to make. Technically you can specify `minor` or `major` too, but you should **almost always just bump the patch** e.g. go from 0.1.22 to 0.1.23. We don't really care about semver accuracy as Zoo engineers are the only people using this crate currently. Once other users need these crates, we'll start enforcing semver -- until then, convenience is really what matters. If you ever bump `modeling-cmds` major/minor versions, you'll need to open PRs to KittyCAD's format and engine repos to explicitly bump them to 0.2. Talk to Adam Chalmers before bumping the minor or major version.
