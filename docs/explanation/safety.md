# What BranchSight changes, and how it stays safe

BranchSight is a viewer first. Reading never changes a repository; the actions below do, and only when you ask:

| Action | Changes | Can you undo it? |
|---|---|---|
| fetch | remote-tracking branches; `--prune` removes those deleted on the remote | yes, fetch again |
| checkout | your working copy and HEAD; git refuses if uncommitted work would be lost | yes, check out the previous branch |
| reset to the remote branch | your local branch drops its own commits; uncommitted changes are kept, or git refuses | yes, through `git reflog` |
| pull | your local branch, from the remote branch as last fetched | yes: `git reset --hard ORIG_HEAD` right after, or **Abort** while stopped on a conflict |
| merge | your current branch and working copy; git refuses if uncommitted work would be overwritten | yes: **Abort** while it is in progress, `git reset --hard ORIG_HEAD` right after it is committed |
| cherry pick, revert | adds a commit to your branch, or stages it with **Don't commit** | yes: `git reset --hard HEAD~1`, or **Abort** while it is stopped on a conflict |
| drop, rebase | rewrites the commits of your branch; uncommitted work is set aside and put back; asks for confirmation first | yes, through `git reflog`; a pushed branch then needs a force push |
| reset | moves your branch; **Hard** also discards uncommitted work, after a second confirmation | the commits, through `git reflog`; discarded uncommitted work, no |
| push | the branch on the remote; normal by default, force with lease or force only when you pick it | a normal push only adds commits; force with lease refuses if someone pushed since your last fetch; force asks once more, since what it overwrites is lost |
| continue, abort | the operation in progress: **Continue** stages the files without conflict markers and finishes it, **Abort** returns to where it started | an abort, no; a continue, as the operation itself |
| delete remote branch | the branch on the remote, for everyone | not from BranchSight; asks for confirmation first |
| (nothing else) | BranchSight never runs any of these on its own: not on a poll, not on a fetch | |

## Inputs are checked before git sees them

A branch, tag or commit name from the page reaches git only after BranchSight has verified that it exists as that
kind of ref, remote or commit present in the repository, and every name is passed after `--end-of-options`, so git
never reads one as an option. git runs without a terminal, with its password prompts disabled and ssh in batch mode
(unless you set your own ssh command), so a request does not wait on a password; your credential helper, if it has
a window of its own, is the one exception. The end-to-end tests send option-like names such as `--orphan=x`, `--output=…` and
`--receive-pack=x` and check that they are refused.

## Time limits and prompts

These apply to every git command BranchSight runs.

- git never prompts on a terminal or through an askpass program, and ssh runs in batch mode with a 15 s connect
  timeout unless you configured your own ssh command.
- A credential helper with its own window, such as Git Credential Manager, can still open it when you fetch, push
  or delete by hand; the automatic fetch never asks.
- A fetch slower than 1 KB/s for a minute is dropped.
- Reads stop after 2 minutes; every action after 15.
- git never opens an editor: messages are git's defaults, and a stopped rebase is continued from your terminal.
- On Linux and macOS a stopped git first gets three seconds to remove its lock files. On Windows it is stopped at
  once: if a later command reports `index.lock: File exists`, delete that file once no git is running.

## No network port, no other caller

The desktop app opens no network port. The page reaches the Rust core only through Tauri's IPC channel, so no other
program and no web page can make git run or read your repositories. The page also ships a Content Security Policy
that allows only its own scripts.

Besides the fetches and pushes you ask git for, the page makes one request of its own: at most once a day it reads
the latest release's version from `api.github.com`, sending nothing about your repositories. Turn it off with
☰ › Help › **Check GitHub for new versions**.

## Your credentials stay yours

Fetching and deleting a remote branch use git's own credential handling: your SSH agent, your credential manager.
BranchSight does not store, read or transmit credentials.
