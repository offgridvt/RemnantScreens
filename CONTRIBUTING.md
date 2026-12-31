# Contributing to RemnantScreens

Thank you for helping. RemnantScreens is built in small, reviewed steps, mostly by AI coding agents working for the maintainer, so the process is written down to keep every change easy to follow.

## Reporting a problem or an idea

Open an issue on GitHub and pick **Report a problem** or **Suggest an idea**. Please don't paste song lyrics, announcements, names or other church content into issues.

For a question about using RemnantScreens, [ask in Discussions](https://github.com/offgridvt/RemnantScreens/discussions/categories/q-a) instead.

## Making a change

1. Read [AGENTS.md](AGENTS.md), especially the core rules, and [docs/STATUS.md](docs/STATUS.md).
2. Create a branch from `main`.
3. Make a small change with tests. Engine logic goes in `crates/remnant-core` with unit tests.
4. Run the checks:
   ```sh
   cargo fmt --all
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   npm run build
   ```
5. Update `CHANGELOG.md` (under Unreleased), `docs/STATUS.md`, and `docs/DECISIONS.md` or `docs/FILE-FORMATS.md` if a decision or a format changed.
6. Open a pull request and fill in the template. CI must pass. The maintainer reviews and merges.

Never push straight to `main` or rewrite its history.

## Version numbers

Versions are **major.minor.fix**, such as 0.1.0:

- **fix** (the last number) goes up for a release that only fixes bugs or glitches, makes the code faster or leaner, or makes a very small change (such as the User guides link in Settings in 0.4.1), such as 0.1.0 to 0.1.1.
- **minor** (the middle number) goes up for a release that adds or changes features (such as the Bible browser in 0.5.0), and the last number goes back to 0, such as 0.1.1 to 0.2.0.
- **major** (the first number) goes up for a major new version, or for leaving the beta (1.0.0), and the other two go back to 0.

No number rolls over at 9: 0.11.2 comes after 0.10.4. Versions starting with 0 are the beta. 1.0.0 is the first version out of beta, and 1.x.y versions build on version 1 until version 2 (2.0.0) is built.

**Test builds.** A build the maintainer will try before a release gets the next version with a pre-release ending: `-rc.1` for the first, then `-rc.2` and so on, such as 0.10.1-rc.1 before 0.10.1. Set it in the same files as a release's version (below), with `Cargo.lock` and `package-lock.json` following. The changelog's lines stay under **Unreleased**.

**Tags are never reused.** Once a version's tag is pushed, that version is never used again. If a tagged release fails or is pulled before it is published, skip to the next fix number (0.10.2 after a failed 0.10.1).

The maintainer decides when to release. The clean number (no `-rc`) is set only then. At a release, set the same version in `Cargo.toml` (`[workspace.package]`), `package.json` and `src-tauri/tauri.conf.json`, and move the changelog's **Unreleased** lines under a heading with the new version and the date. Once that is merged to `main`, run the **Release** workflow from the Actions page: it builds the three apps and makes a draft GitHub Release. Read it over and press **Publish release**; the app's update check offers a version only once it is published.

## Content rules

- No copyrighted hymn or song text, ever, including in tests. Use `samples/hymnal/` or made-up text.
- No church logos or church trademarks inside the app.
- Bible text other than the public-domain KJV needs a license that allows redistribution; ask first.

## Commit messages

A short summary line in the imperative ("Add hymnal import"), a blank line, then what and why. Reference issues as `#12`.
