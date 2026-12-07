# Releasing a Component

This guide is for repository maintainers with permission to run the release preparation workflow and merge release PRs.
Contributors do not need to perform these steps when submitting changes.

## Independent Crates

Components are independently versioned and published to crates.io. Each crate must declare an explicit
`[package].version` in its manifest rather than inheriting a workspace version. Each crate also declares its own
dependencies and dependency versions, including its Patina SDK dependency; do not use `[workspace.dependencies]`.
Crates must not depend on other workspace components. Crates with `publish = false`, including the placeholder,
cannot be released.

## Preparing and Publishing a Release

1. Run **Create Crate Version Update PR** from the Actions tab, selecting the default (`main`) branch.
2. Enter the Cargo **package name**, not its directory, and choose `patch`, `minor`, or `major`.
   `cargo-release` calculates the new version from that crate's current manifest version. This workflow supports
   stable versions only; it does not infer a bump from PR labels or create prereleases.
3. The workflow opens a PR initially changing only that crate's manifest (and the workspace lockfile, if tracked).
   Version updates use
   `cargo release version <bump> --package <crate> --execute --no-confirm` directly in the workflow.
   Only one release PR per crate may be open.
4. Edit the **Release Notes** section of the PR description, following [Release Notes](#release-notes).
   The **Crate Release Notes** workflow commits those notes to the crate's README on the same release branch.
5. Wait for the **Release Notes** check and normal CI checks on the latest commit, then review and approve the PR.
6. Merge the PR into `main`. The separate **Publish Component Release** workflow starts automatically, publishes
   that crate at the exact merged commit, and creates a `<crate-name>-v<version>` tag. Other crates are not published.
   No GitHub Release or release draft is created.

**Create Crate Version Update PR** is manual-only and never publishes. **Publish Component Release** runs only for PR
closure events targeting `main`; its publishing job requires a merged release PR created by the automation app.
Closing a PR without merging it does not publish anything.

For a crate's first publication, choose its initial manifest version so that the selected bump produces the desired
first published version. For example, `0.0.0` with `minor` produces `0.1.0`. In SemVer, a breaking change to a `0.x`
crate typically calls for a minor bump, while a breaking change to a stable `1.x` or later crate calls for a major bump.

Do not rename the generated release branch, edit its version, or add unrelated changes to a release PR. Close it and
run the workflow again if a different bump is needed. A manually authored version-bump PR does not trigger publication.
Publishing performs Cargo's package build verification; it does not bypass verification with `--no-verify`.

## Release Notes

Every published version must have release notes in the crate's own `README.md`, under a `## Changelog` section.
The crate must already have a `README.md`; the workflow fails rather than creating a missing README.
Use a `### <version>` heading matching the version in the crate's manifest, with the newest release first.
Keep entries for previous releases so users can find the crate's release history without GitHub Releases.

For example:

````markdown
## Changelog

### 1.3.0

- Added support for configuring the component's timeout.
- Fixed initialization when optional configuration is absent.

### 1.2.3

- Fixed an error when shutting down the component.
````

Summarize user-visible changes, including fixes and new functionality. Document breaking changes and migration steps
when applicable, and identify the initial release for a crate's first publication. Links to relevant PRs or issues
can provide additional context but do not replace the summary.

Write the release notes in the generated PR description, between the following markers. Replace the placeholder
comment with the actual notes, but keep both marker comments:

````markdown
## Release Notes

<!-- release-notes:start -->
- Added support for configuring the component's timeout.
- Fixed initialization when optional configuration is absent.
<!-- release-notes:end -->
````

Editing the PR description triggers **Crate Release Notes**, which adds or updates the matching version's entry in
the crate README and commits it to the same PR branch. Older release entries and unrelated README sections are
preserved. The workflow adds a `## Changelog` section if needed, but a missing README must be added manually.
Use bullets or headings at level four or below within the notes; the workflow supplies the version heading.

The PR description is the source of truth for this release's notes. To revise them, edit that section again rather
than editing the generated README entry directly. The workflow also runs when commits are pushed or the PR is
reopened, and does not create another commit when the entry already matches.

The **Release Notes** check fails until meaningful notes are supplied. It also fails for missing or malformed markers,
a missing README, a manifest version that does not match the release branch, or a failed synchronization. The initial
release PR is expected to fail this check while its notes are empty. Require this check in the `main` branch protection
rules to prevent merging without release notes; the workflow does not change repository rules automatically.

Review the resulting README diff and wait for checks on the latest automation commit before approving. Editing the
notes creates a new commit and may dismiss previous approvals, depending on branch protection settings.

## Retrying a Release

If publication or tagging fails, rerun the failed jobs on the original **Publish Component Release** run after correcting
credentials or registry access. The workflow checks crates.io to skip an already published version, and accepts an
existing tag only when it points to the same merged commit. Do not move release tags or bump the version just to retry
a failed tag push.
If source changes are necessary, prepare a new release PR.

## Release Automation Setup

The automation uses the same secrets as Patina:

* `PATINA_AUTOMATION_APPLICATION_ID` and `PATINA_AUTOMATION_APPLICATION_PRIVATE_KEY`: an installed GitHub App with
  contents and pull-request write access to this repository. Its token creates the release PR so normal PR checks run.
  The release-notes workflow uses a token scoped to contents write and pull-request read access to update the PR branch.
  These app-authored commits trigger normal CI and a new release-notes check. Only release PRs authored by this app can
  synchronize notes or publish.
  The existing application ID secret is passed through the action's `client-id` input. The pinned action handles
  `client-id` and the deprecated `app-id` input identically, so no secret rename or value change is required.
* `PATINA_CRATES_IO_TOKEN`: a crates.io token permitted to publish the selected crates. The token must have permission
  to create a crate for its first publication, or ownership/access to an existing crate.

The repository's Actions token needs contents write access to push release tags. Branch protections should require
normal CI and the **Release Notes** check before merging release PRs; the notes job is skipped for non-release PRs.
Allow the automation app to commit to release branches. Do not configure a ruleset that prevents the workflow from
creating per-crate tags.

The removed release-draft workflow and config are synchronized from `OpenDevicePartnership/patina-devops`.
Before enabling this flow, exclude this repository from the corresponding `update-release-draft.yml` and
`release-draft-config.yml` entries in that repository's `.sync/Files.yml`; otherwise file synchronization will restore
them. Keep the existing shared workspace-wide release workflows excluded as well.
