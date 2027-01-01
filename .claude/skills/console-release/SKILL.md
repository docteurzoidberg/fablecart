---
name: console-release
description: Prepare, try, publish and check a version of the Fablecart fantasy console — what the number promises, reading the plans, sheets, guide and README again before publishing, dry run of the GitHub action, tag, check of what was published, repository of the players and what depends on the console. Load it as soon as the user speaks of a version, a release, a tag, publishing the archives or fablecart-studio, and when changing .github/workflows/release.yml, tools/trial.py, tools/build_archive.py or tools/build_studio.py, because this skill describes them.
---

# Publish a version of the console

GitHub compiles, tries and publishes: `.github/workflows/release.yml`. A tag `vN` publishes, the same action started by hand only tries. **When this workflow or
one of its scripts changes, correct this skill in the same commit.**

Publishing is seen by everyone and cannot be taken back: an archive may already be installed. The user agrees to each version, and to its number. An agreement
for one version is not one for the next.

## 1. Choose the number

| The version | Number |
|---|---|
| corrects what no game can see, or adds commands, pages, installation, a key of `cart.txt` that older consoles ignore | 0.x.y: the last number |
| adds a function to `console_v0`, or anything else that a game can use and that an older console cannot play; corrects something that a game can see (`docs/spec/contract.md`) | 0.x.0: the middle number |
| closes a hole that threatens the computer of a player | the last number, for every game, and the release notes say it |

The reason is in the decisions of `plans/PLAN.md`: a site or an older console knows from the number alone whether a game may work.

## 2. Read again

Scripts compare the sheets with the code; nobody but you compares the texts with the truth. Asked by the user on 2026-12-31, after a reading that found every plan out of date
and five costs marked as not applied. List what changed since the last version with `git log vLAST..` and `git diff --stat vLAST..`, then read whole, not only the changed lines:

- **Plans**: `PLAN.md`, then each `plan-*.md`. Look for a "Reprise" that is late, a step done but not marked, a decision replaced by a later one, "to be tried" that was tried, an order
  that has changed. A finished plan can be archived, with the agreement of the user. Then `plans.py check` (skill `etude-plan`).
- **Sheets**, `docs/spec/`: each `◐` and `○`: is it built now? Each `✓`: is it still true? What was decided since is there, as `◐`. Numbers against the code. Both languages. Then the other way round: list what the console does (`fablecart --help`,
  the folders of `software/`) and look for its sheet. The window had none for two versions, and no reading of the sheets could see it.
- **Guide**, `docs/guide/`: only what exists in this version (skill `console-docs`).
- **README** and its twin: roadmap, systems, commands, examples of reports.
- **What the players receive**: `studio/`, the `AGENTS.md` of `software/command/templates/`, `tools/release-notes.md`.
- **Skills** and `CLAUDE.md`: read them, then look for paths that no longer exist. Those of the files of a game are normal in the answer:

  ```bash
  for f in $(grep -rohE '`[A-Za-z0-9_./-]+/[A-Za-z0-9_./-]*`' .claude/skills CLAUDE.md | tr -d '`' | sort -u); do [ -e "$f" ] || echo "$f"; done
  ```


Say to the user what was wrong, not only that it was read. Ask before choosing for them.

## 3. Prepare

1. Work on a branch: `main` is what everyone reads, and its documents must not describe a version that cannot be downloaded yet.
2. Set the number in `software/command/Cargo.toml`, the only place that decides; `cargo` corrects `Cargo.lock`. `git grep` the old number for the texts.
3. `tools/check.sh`. After a change of a file that a page of the guide follows, read this page again, then `python3 tools/check_guide.py --reviewed PAGE`: otherwise everything fails half an hour later at GitHub.
4. `python3 tools/build_archive.py`, then `tools/trial.py` on this computer. For a change of the installation, on a real Windows and on the small ARM computer too: `CLAUDE.local.md` says how, and what to ask first.
5. Read the staged changes: no personal path, name, address or key.

## 4. Try at GitHub

```bash
gh workflow run release.yml --ref BRANCH
```

Almost two hours (1 h 51 for 0.3.0): the window of the Mac, compiled on a Mac because SDL needs the files of Apple, all the checks, six archives, then six computers (Linux, Windows and Mac, two processors each) that install the console and write a game, and two that compile it.
The Macs are the last to finish. One correction means one more passage: look at every failed job before correcting, and start only one passage at a time.

**The dry run is optional** (decision of the user, 2027-01-01): a tag runs the same checks and trials, and publishes only when all of them succeed, so a dry run before it doubles the wait. Do one when `release.yml` or its
scripts changed, or when a failure is likely. Otherwise finish the trials of this computer, of the small one and of Windows, then publish.

## 5. Publish

Only when the trials succeeded, and with the agreement of the user. The tag goes first, from the branch:

```bash
git tag -a vN -m "Fablecart N" && git push origin vN
```

Then `main`, once the release is there, so that its documents never describe a version that cannot be downloaded:

```bash
git switch main && git merge --ff-only BRANCH && git push origin main
```

The action compiles and tries everything, because it signs what it has compiled itself. If a job fails, nothing is published: delete the tag, correct, and take the same number again. **A published version is never
replaced**: a mistake is corrected by the next number.

## 6. Check what was published

As a stranger would, in an empty folder and an empty home folder, never in the console of the user:

1. The release has six archives and `SHA256SUMS`, and is the latest one.
2. Download an archive, compare its fingerprint, and check the proof: `gh attestation verify FILE --repo docteurzoidberg/fablecart` writes nothing outside of a terminal; the code 0 means yes.
3. Install it, `fablecart --version`, write a game, `run`, `build`. Then `update` from the version before.

## 7. After

1. **`fablecart-studio`** (public since 2027-01-01): clone it in a temporary folder, `python3 tools/build_studio.py CLONE`, read `git status`, then one commit `Fablecart N` and
   a push. Then follow its guide once, as a player. Its files are never corrected there.
2. **What depends on the console**: `CLAUDE.local.md` names who to tell, and what they wait for.
3. **Our games on the site**, when the version changes what they show, and only once the site has this version. In a copy of the game, never here: `renew`, then `publish </dev/null`. A game that
   is already there is updated at once. For a new one, this only gives the address: show it to the user, then `publish --agreed ADDRESS` after their agreement, for it never changes. The answer must name the
   account `fablecart`. A game in Rust needs the `sdk/` of `dist/studio/examples/` first. `CLAUDE.local.md` says where the account is; its key is never read nor asked for.
   Then keep what was published: one game at least of each new series joins `software/tests/published/` (skill `console-check`), so that the next consoles must play it the same.
4. Plans: step marked, line in "Suivi", journal, "Reprise". Then commit and push.
5. Clean up what this version left: its worktree and its branch once merged, here and at GitHub (with the agreement of the user), the archives and folders of the trials,
   then `software/target/` if it has grown (`du -sh`; 29 GB in five days for 0.2.0). Not before the version is published: a correction would need them.
6. Add below the traps met this time.

## Traps

- **Windows, temporary folder on another disk than the console** (GitHub has this, the user does not): the program that removes itself must be moved out of the whole folder of the console.
- **Mac**: its own `sha256sum` has other options than the one of Linux. Compute the fingerprint, and compare it ourselves.
- **Mac**: without `MACOSX_DEPLOYMENT_TARGET`, the programs ask for the latest system.
- **The Intel Mac of GitHub is slow, and not always as slow**: version 0.1.1 was stopped once by a limit of time. Compare the first steps with the passage before; if the whole computer is
  slower, `gh run rerun ID --failed` tries this one again with the same archives, then publishes. If the same step stops twice, it is a mistake to look for.
- **SDL leaves out what it does not find, without failing**: `build_archive.py` looks for the names of the libraries in the window of Linux, and refuses an archive without gamepads or sound. The headers come from Ubuntu 22.04
  (`tools/linux_headers.py`), so that the window starts on older systems too.
- **The window is two programs**, `fablecart-window` and `fablecart-game`: an archive with one of them does not play. `tools/trial.py` plays a game with both, without a screen.
- **Python on Windows does not read UTF-8 by itself**: `read_text` and `write_text` of `tools/trial.py` name it. A "◐" that arrived in the guide of the agents stopped the trial on 2027-01-01, seen on a real Windows before GitHub.
- **Windows on ARM has its own archive.** Windows translates a program made for a PC, but what translates reads the registry, which the process of a game cannot: it stopped before its first line. The command says which
  archive to take. `build_archive.py --walls` makes the windows that try to escape, one for each processor; GitHub plays them on both.
- Only GitHub tries a Mac or Windows on ARM: nobody has seen its window or heard its sound.
- **A download may stop in the middle without an error** (2027-01-01, `curl` still waiting after 400 seconds): give `curl` a `--speed-limit`, a `--speed-time` and `--retry`. The console itself gives up after 20 seconds of silence.
- **The site takes a version after us**: until it has the new one, it refuses the games made with it. Publish no game with a new middle number before its session says that the real site is ready.
- **The job `build` comes near its limit of time**: 95 minutes of 120 for 0.3.0, and nothing is published when it is reached. Look at its time before adding a long check.
- **`fablecart-studio` is made from the tag**, in a temporary worktree (`git worktree add --detach FOLDER vN`): the branch may already hold texts that the archive does not have.
- The clock of a busy computer makes the tests of the speed and of the sound fail: run them again when it is quiet, before looking for a mistake.
