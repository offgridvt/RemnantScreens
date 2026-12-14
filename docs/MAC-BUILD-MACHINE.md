# The project's own Mac build machine

GitHub's shared Mac machines are sometimes too busy to take a job, and a Mac build then waits in the queue and is cancelled. So the CI and Release workflows build the Mac app on the project's own Mac: the maintainer's macOS virtual machine (UTM on an Apple-chip Mac), set up as a GitHub Actions *self-hosted runner*. It builds only while the virtual machine is running; when it is off, Mac jobs wait.

## Which builds use it

- A push to `main`, **Run workflow** on CI, and every Release build.
- A pull request from a branch of this repository.
- **Never** a pull request from a fork: the repository is public, and a fork's code would run on this machine. Those use a GitHub-hosted Mac.

When the virtual machine is off, choose **GitHub-hosted Mac** under *Which Mac builds the Mac app* in **Run workflow** (CI or Release).

## Getting a test build onto your own Mac

Each CI build made on the virtual machine also copies its `.dmg` into the `VM Share` folder in UTM's shared folder (`/Volumes/My Shared Files`, either spelling of the name), so you can open it on your own Mac without downloading it from GitHub. The copy's name ends with the branch and the commit, for example `RemnantScreens_0.5.0_universal_main_03ba91a.dmg`. When the shared folder isn't there, the step skips quietly. Release builds don't copy anything; they go to the draft release as before. Old copies stay until you delete them.

## Setting it up (once, in the virtual machine)

The virtual machine needs Apple's command line tools (`xcode-select --install`). Rust and Node.js are installed by the workflow itself.

1. On GitHub, open the repository's **Settings → Actions → Runners → New self-hosted runner**, and pick **macOS** and **ARM64**.
2. In Terminal in the virtual machine, run the commands that page shows under **Download** and **Configure**. Press Enter to accept the default name, group, labels and work folder. The labels `self-hosted`, `macOS` and `ARM64` are added by themselves, and they are what the workflows ask for. The page's token is used only here; never paste it anywhere else.
3. Make it start by itself whenever you sign in to the virtual machine:
   ```
   ./svc.sh install
   ./svc.sh start
   ```
4. In the virtual machine's **System Settings**, stop it from sleeping while it is on, so a build isn't cut off.
5. Back on the **Runners** page, the runner shows as **Idle**. Start a Mac build to try it: Actions → CI → **Run workflow** with *macOS*.

Recommended: in **Settings → Actions → General**, keep **Require approval for all external contributors** (or stricter) under fork pull request workflows.

To stop using it, remove the runner on the **Runners** page and run `./svc.sh uninstall` in the virtual machine; then set the Mac builds back to `macos-latest` in `.github/workflows/ci.yml` and `release.yml`.
