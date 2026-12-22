# aricma-todo todos

## open, in the order to do them

- [ ] (B) add a achore/grant pipeline so that we do not use anything that our license does not allow for, we want to stay open source and do not violate any other closed licesnes
- [ ] (B) add tui+cli to <clitui.com>
- [ ] (B) add [package.metadata.binstall] to cargo toml
      so user can to cargo bininstll the tui and cli
- [ ] (B) submit tui + cli for <contact@awesome-rust.com>
- [ ] (B) submit tui at <https://githu.com/rothgar/awesome-tuis/pulls>
- [ ] (C) add a gitleaks pipeline that uses a git leaks template that we can run one the last commit or oif no commit is given runs on the entire history and flags all secrets we might expose, we run the step for the current commit in ci and we prepare the pipeline as a manual trigger that can be run manually if needed
- [ ] (C) add release docs
- [ ] (C) publish `tui` on crates.io: the binaries half is done (see `Done ✅`)
      this is the part that is blocked. `cargo publish` fails before any pipeline can help — `lazytodo`
      because `aricma-todo-lib` is a path dependency with no `version`, and `aricma-todo-lib`
      because `ops-lib` is a git dependency with no `version`. Needs a decision on whether
      `ops-lib` is a public crate at all, then `ops-lib` on crates.io, a `version` beside both
      dependencies, publishing in the order `ops-lib` → `lib` → `tui`, and a credential: either a
      `CARGO_REGISTRY_TOKEN` secret or crates.io trusted publishing through OIDC, which needs no
      secret. A `cargo publish --dry-run` step belongs back in the release pipeline once it can
      pass, so the dry run is what proves the order before anything is published #feat #release
- [ ] (C) add a config file for the CLI rules and options #config #feat
- [ ] (C) verify the `todo-files` skill installs the published `aricma-todo-cli` binary with the aricma.app install script once the v0.1.0 release archive exists #skill #release #feat
      the `aricma-todo-cli-v0.1.0` release and archives exist, but `https://aricma.app/registry.json` still lists only `lazytodo`, so `--bin aricma-todo-cli` is not found yet. Add the CLI to the registry, then verify the skill's install command end to end.
- [ ] add a PR comment for every PR we check if changelog needs to be written during CI

## Done ✅

- [x] (B) release pipeline interface checked in CI — `tools/release` validates the selected tools, tags, manifests, binaries, changelogs and plan files, and `release_quality` in `ci.yaml` runs the changelog and release suites on every PR; `release.yaml` still runs the same planner when a release is dispatched.
- [x] (B) refine the README — the root README leads with the two clients in order (`lazytodo`, then `aricma-todo-cli`), each with install and use, followed by a Docs section and a Develop section pointing at `maskfile.md` and the todo files; the tree inventory table is gone.
- [x] (B) the pipeline releases `tui` and `cli` independently, with per-tool quality
      runs, releases, archives, checksums and the shared `release` approval environment; `tools/release` validates
      the selection, tag, manifest and changelog, and each tool is tagged per package
- [x] (A) need to fix the CI
- [x] (B) add a release pipeline
- [x] (B) install.sh: written, tested against a real release, and moved to the `_aricma`
      repository with its registry, which is where aricma.app will serve it from
- [x] (B) need to add windows to the CI envs
- [x] (B) release `tui` for the first time: binaries on GitHub, **not** on cargo — the
      number was 0.1.1 and not 0.1.0, because 0.1.0 was released and pulled back, and the
      program is the same either way. What shipped is the `release` workflow: one version per
      run, `lazytodo-v<version>` as the tag, six targets (x86_64 and aarch64 for
      Linux on musl, macOS and Windows), one archive each with the binary, a sha256 file per release,
      and the changelog's first `##` section as the notes — written only after the `release`
      environment is approved, with `dryrun` writing nothing. `lazytodo-v0.1.0` and
      `lazytodo-v0.1.1` both exist, and 0.1.1 is installed from them.
      **Not done, and it was the other half of this item:** nothing is on crates.io. `cargo
      publish` is blocked before any pipeline can help — `lazytodo` because `aricma-todo-lib` is
      a path dependency with no `version`, and `aricma-todo-lib` because `ops-lib` is a git
      dependency with no `version`. A `cargo publish --dry-run` step was tried in the release
      pipeline and removed again, because it fails at the same place CI and a laptop both do.
      That work is its own item now.
- [x] (C) the `v0.1.0` tag predates per-package tags; it is the only tag that does
      not name a package, so it cannot be released by the pipeline as it stands — gone,
      the remote carries no tags at all now
