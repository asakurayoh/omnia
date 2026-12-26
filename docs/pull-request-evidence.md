# Pull request evidence

Every pull request carries evidence that the change works, posted on the pull request so a reviewer can check it
without checking out the branch: a demo video for a UI change, the new test failing on `main` and passing on the branch
for a bug fix, the command output for a migration or a CLI change. [evidence-kit](https://github.com/redhaven-oss/evidence-kit)
records and posts it; its `prove-pr` skill tells a coding agent what to prove and how (the rule is in
[AGENTS.md](../AGENTS.md#pull-request-evidence)). This page covers what is specific to Omnia: DDEV, and signing in.

Unlike everything else, evidence-kit runs on the host, with Node.js: it drives a headless Chromium there, and runs the
tests through DDEV. It is set up for local use only: there is no CI gate and no benchmark.

## Set up a machine

1. Install the Claude Code plugin: Claude Code offers it when it opens the repository (`.claude/settings.json`), or run
   `/plugin marketplace add redhaven-oss/evidence-kit` then `/plugin install evidence-kit@evidence-kit`. Outside Claude
   Code, install the CLI with `npm install -g github:redhaven-oss/evidence-kit`.
2. Install what it needs on the host: Node.js 22 or later, the [GitHub CLI](https://cli.github.com) 2.99 or later, signed
   in with `gh auth login`, and ffmpeg.
3. Install Chromium for the project's Playwright, after `ddev start` has installed the npm packages:

   ```sh
   evidence-kit ui install
   ```

   Playwright no longer supports Ubuntu 20.04: there, prefix the command with
   `PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu22.04-x64`. The browser it installs runs fine.
4. Make Chromium trust DDEV's HTTPS certificates: `TRUST_STORES=nss mkcert -install`.
5. Check it all with `evidence-kit doctor`.

The examples write `evidence-kit`. Without the npm install, run `node <plugin>/bin/evidence.mjs` instead: the plugin
gives its full path at the start of each Claude Code session.

## Prove a bug fix

Write an integration test in `tests/` that reproduces the bug, commit it with the fix, then (several test files are
separated by commas):

```sh
evidence-kit regress --claim "An expired code no longer signs in" --tests tests/login_codes.rs --files src/actions/login_codes.rs
```

evidence-kit runs the test on the base commit, in a throwaway Git worktree under `.evidence/worktrees/`, then on the
branch. `.ddev/evidence-test.sh` runs both in the checkout's web container. The first run copies the checkout's build cache,
so only the app crate compiles again.

The claim is proven only if the test fails on the base commit and passes on the branch. Only test files under `tests/`
work: unit tests inside `src/` can't be copied onto the base commit on their own.

## Record a UI change

The app must run (`ddev start`) and be set up, through [first-run setup](setup.md) or the dev toolbar's
[Fill with demo data](dev-toolbar.md#demo-data). Then save a signed-in browser session in `.evidence/auth.json`, with
the shortcut behind the [dev toolbar](dev-toolbar.md)'s "Sign in as":

```sh
node .ddev/evidence-sign-in.mjs https://omnia.ddev.site     # user 1; add another user's id to pick them
```

Write the flow in `.evidence/flows/<name>.mjs` (see the `prove-pr` skill's `references/ui.md`) and record it with the
saved session:

```sh
evidence-kit ui record --flow .evidence/flows/item-types.mjs --url https://omnia.ddev.site/item-types \
  --storage-state .evidence/auth.json --claim "Creating an item type adds it to the list"
```

Pace the flow so a reviewer can read every caption and follow every step without pausing the video. The skill aims for
6 to 20 seconds; Omnia's flows run 20 to 40 seconds, so that each step stays on screen long enough:

- After each `h.caption(…)`, hold at least 2.5 seconds (`await h.hold(2500)`).
- Between two actions under the same caption, such as adding two properties, hold about a second.
- On the result the claim is about, hold 3 to 4 seconds.

The [dev toolbar](dev-toolbar.md)'s button doesn't show in recordings and shots, signed in or not: a browser driven by
Playwright hides it. When the change is about the toolbar, start at `?dev_toolbar=show`, like
`--url https://omnia.ddev.site/?dev_toolbar=show`. That choice stays in the session saved in `.evidence/auth.json`, so
every later recording with that file would show the button too: end such a flow at `?dev_toolbar=hide`, or run
`.ddev/evidence-sign-in.mjs` again.

These examples, and the `app` address in `.evidence.json`, are the main checkout's. A checkout in another folder, or a
prepared worktree, has its own: take it from `ddev describe` and always pass it with `--url`.

Record fake data only. [Fill with demo data](dev-toolbar.md#demo-data) replaces the database with fake accounts and
items; otherwise, hide real names and email addresses with `h.redact()` in the flow.

## Open the pull request

Record the evidence first: in this repository, a hook of the plugin refuses `gh pr create` until the branch has
evidence for its last commit. Then push, open the pull request, and post the evidence:

```sh
evidence-kit post
```

It goes in a pull request artifact named "Evidence", or in one `## Evidence` comment when GitHub refuses the artifact.
After each new push, record the evidence the new commits affect again and run `evidence-kit post`: it replaces the
previous evidence. A change that needs no evidence (documentation only) records why with
`evidence-kit none --reason "Documentation only"`.

After [merging `main`](installation.md#merge-main-into-a-stacked-branch) into the branch of an open pull request, record
again only the evidence that covers a file you edited to resolve the merge, or that shows something the merge changed.
Keep the rest and run `evidence-kit post`: it marks an older entry when a file that it covers changed since, and every
older entry that names no files. Before the pull request is opened, record every marked entry again: the hook refuses
them.

Recordings stay in `.evidence/`, which Git ignores; `evidence-kit clean` deletes this branch's evidence and worktrees.
