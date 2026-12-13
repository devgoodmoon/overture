<h1 align="center">Overture - Dependency Manager and Package Resolver for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3178c6?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Overture - build dependency manager, manifest installs, version pinning, reproducible graphs</i></p>

<p align="center"><img src="./assets/cover.png" alt="Overture on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Start the Installer</h2>

<p align="center">
  <a href="https://devgoodmoon.github.io/overture/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Overture

Overture is a package manager and dependency manager for Windows build systems, developed as an open-source project for build engineers and toolchain maintainers. It installs packages from manifests, pins versions, and produces reproducible dependency graphs across hosts.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (21H2) | Windows 11 (23H2) |
| CPU | x64 dual-core 1.8 GHz | x64 quad-core 2.5 GHz |
| RAM | 2 GB | 8 GB |
| Network | Required for remote package feeds | Wired 10 Mbit/s or faster |
| Storage | 200 MB free | 2 GB free on system drive |
| Build tooling | PowerShell 5.1, .NET 6 runtime | PowerShell 7.4, .NET 8 runtime |

## Recipes

### Recipe 1: Install a package from a manifest

Resolve and install a dependency listed in a project manifest file.
​
1. Place the manifest (overture.toml) at the repository root.
2. Open PowerShell in that folder and run `overture install`.
3. Confirm the pinned versions listed in the resolution summary.
4. Verify installs under `%LOCALAPPDATA%\Overture\packages`.

**Gotcha:** A lockfile from an earlier Overture release may fail schema validation, so regenerate it with `overture lock`.

### Recipe 2: Pin a package to an exact version

Lock a single dependency so resolution never drifts to a newer release.

1. Open `overture.toml` in an editor.
2. Change the range entry to an exact version, for example `toolchain-cli = "=3.4.2"`.
3. Save and run `overture lock` to rewrite `overture.lock`.
4. Run `overture install` to apply the pinned set.
​
**Gotcha:** Pinning a transitive dependency directly can conflict with a parent constraint, so run `overture why <package>` before editing.

### Recipe 3: Restore a reproducible graph on another machine

Rebuild an identical dependency set from a committed lockfile.

1. Clone the repository and confirm `overture.lock` is present.
2. Run `overture restore --locked` in PowerShell.
3. Compare the printed graph hash against the one in CI logs.
4. Run your build script only after the hash matches.

**Gotcha:** `--locked` refuses to run when the lockfile and manifest disagree, so commit both files together.

### Recipe 4: Add a private feed as a package source

Register an internal feed so Overture can resolve it alongside public sources.

1. Open Settings, then the Feeds tab.
2. Click Add feed and enter the feed URL and credentials.
3. Test the connection with the Test button before saving.
4. Run `overture source list` to confirm the feed appears.

**Gotcha:** Credentials are stored per user profile, so a service account running builds needs its own feed registration.

### Recipe 5: Export the dependency graph for review
​
Produce a readable graph file for a build review or an audit trail.

1. Run `overture graph --format dot > graph.dot`.
2. Convert with Graphviz or open the file in the built-in viewer.
3. Inspect edges for unexpected version ranges.
4. Attach the file to the review ticket.

**Gotcha:** The default export omits dev-only dependencies, so add `--include-dev` when auditing test toolchains.

### Recipe 6: Clean the package cache safely

Reclaim disk space without breaking installed or pinned packages.

1. Open Settings, then Cache.
2. Review the size breakdown per feed.
3. Select only unpinned entries, then click Clean selected.
4. Run `overture verify` to confirm installed packages still resolve.

**Gotcha:** The cache is shared across all projects on the machine, so clearing it forces a full re-download on every active build.

## FAQ

### Can Overture resolve dependencies for more than one toolchain in the same manifest?

Yes. A single `overture.toml` can declare multiple toolchains, and Overture builds one combined graph, so cross-toolchain version constraints are checked together.

### Where does Overture store its lockfiles and package cache?

Lockfiles live beside the manifest in the repository. Packages and feed metadata are cached under `%LOCALAPPDATA%\Overture`, with the cache path configurable in Settings.

### Does Overture work offline once packages are cached?

Resolution succeeds from the local cache when every pinned version is present. Any missing entry triggers a feed lookup and the install fails with an offline error rather than substituting a version.

### Can I run Overture inside a CI pipeline without interactive prompts?

Yes. Use `overture restore --locked --non-interactive`, and supply feed credentials through environment variables rather than the desktop credential store.

## Notes

Overture is an open-source project. Windows, PowerShell, .NET, and Graphviz are trademarks of their respective owners. This page is informational and does not imply endorsement by any vendor named here.

<!-- m:7ceb974cc6 -->

