# Making a release

To release, change the version, merge into `main`, and wait. The CI builds, proves, publishes and updates the site by itself.
If a check fails, nothing is published. The package repositories are explained in [repositories.md](repositories.md).

```
merge into main (Cargo.toml has a version without a release)
  -> Release / decide      is there a tag or a release for this version? are the files that carry it up to date?
  -> Builds                every system, the Windows proof on, then the DRAFT release v<version>
  -> Release / gate        essential files present, Windows proof passed
  -> Release / trial       Debian 13, Ubuntu 24.04 and 22.04, Fedora 44, Arch: install the previous release, upgrade, remove
  -> Release / publish     the draft becomes the latest release; Pages starts
  -> Release / site        waits for the deployment, then reads https://openstentor.baptgosse.eu/version.json
  -> linux-packages (by its schedule, within the hour)
```

## What you do

1. Write the new version everywhere it lives (below), with the changelog dated and `packaging/release-notes.md`
   updated for the new version (its file names carry the version).
2. Rehearse the packages (below) and wait for `Tests` to pass on the same content.
3. Open a pull request and merge it into `main`. Nothing else.
4. Watch Actions, workflow `Release`. Its summary names what was left out, if anything.

The run starts only when a push to `main` touches `Cargo.toml` and the version has **no tag `v<version>` and no published
release**. Merging anything else, or merging again after the release, does nothing: the first job says "nothing to release".
A draft left by an earlier failed run is replaced. To run it by hand: Actions, Release, Run workflow (on `main`).

### Rehearse before the merge

`Tests` proves the application, not the packages. The same builds as the release, with the Windows proof and without a draft:

```
gh workflow run builds.yml --ref <branch> -f systems="linux windows macos others" -f draft=false -f proof=true
```

It takes about two hours and publishes nothing. Before 0.7.0 it found three packages that no longer built: Fedora and Windows
ARM64 (out of memory) and Nix (a variable named `out`). It ends like a release, with the same files: the five upgrade trials
(`upgrade-trials.yml`) and the last control (`.github/scripts/release-files.sh`), whose summary names what would be left out.

- **Every build must end well under its time limit.** The application grows: the ARM64 build for Alpine went from 64 to more than
  90 minutes between 0.5.0 and 0.7.0. Compare the durations with those of the previous release.
- **"The hosted runner lost communication with the server"** has two causes, and the log of the job is lost with the machine.
  Either it had no memory left: the Linux test build was measured at 24 GB on a machine of 16, and needed swap and fewer jobs. Or
  the machine was lost for another reason: the Flatpak build of 0.8.0 was, with a peak measured afterwards at 18 GB for 35 available,
  and passed the next time. Measure before changing anything: run the job in a throwaway workflow that writes `free -m` every ten
  seconds, then read the peak (the lines `ROOM` of the Nix, Flatpak and Linux test jobs).

Do not change `main` while a release runs: its tag is put on the commit that started it.

### Where the version is written

The job `decide` stops the run, before any build, when one of the files from `Cargo.lock` to `release-notes.md` is not at the new version.

| File | What changes |
|------|--------------|
| `Cargo.toml` | `[workspace.package] version` (the source of the version for every package and for the site) |
| `Cargo.lock` | the version of the workspace crates (`cargo update --workspace` or any `cargo check`) |
| `CHANGELOG.md` | a section `## [<version>] - <date>` |
| `packaging/linux/io.github.baptgosse.OpenStentor.metainfo.xml` | a `<release version="<version>" date="...">` entry |
| `packaging/linux/rpm/openstentor.spec` | `Version:` and a `%changelog` entry |
| `packaging/release-notes.md` | the text of the release: file names, status, what is new, in English and French |
| `packaging/linux/void/srcpkgs/openstentor/template` | `version=` |
| `packaging/freebsd/port/Makefile` | `DISTVERSION=` (and `Makefile.crates` when the dependencies changed) |
| `README.md`, `ROADMAP.md`, `docs/install.md` and `site/src/lib/lang/*/docs/install.md` | the sentence "this is a beta (<version>)" |

`app/src/update.rs` mentions versions in its tests only, as sample data: it does not need to change. The other packages
(deb, Arch, Flatpak, Snap, Nix, Windows, macOS, AppImage) take the version from `Cargo.toml` at build time.

## What decides

**Essential**: without one of these the release stays a draft and the run is red. Files of the draft: the deb for amd64 and
arm64, the Fedora rpm for x86-64 and aarch64, the Arch packages for both, the Linux archives and AppImages for both,
the Windows installer and the x86-64 MSI, the macOS disk image, the Flatpak for both, `SHA256SUMS`. Jobs: the Windows
proof (`Install, open, upgrade, remove`), and the five upgrade trials. The Builds job itself only drafts the release when
the source archive, the Linux, Windows and macOS builds, the Arch and Fedora packages and the test of every page have passed.

**Secondary**: openSUSE, RHEL 10 and its family, Alpine, Void, Slackware, Snap, the 32-bit, ARMv7 and RISC-V
Linux files, the musl archives, the Windows ARM64, 32-bit and portable files, the BSDs. Each has its own trial in `Builds`,
and Builds leaves out the file whose trial failed. If any is missing from the draft, the run goes on and the notes get
one more line, **Not in this release: ...**; they come with the next release. Compile-only jobs (BSD, POWER, IBM Z)
never block.

**The upgrade trial** (`packaging/linux/trial/upgrade.sh`, in a container of the system): installs the package of the
previous published release, runs `openstentor --version` and `openstentor --demo channels`, installs the new package from
the artifacts of the run, runs both again (the version must be the new one), removes the package and checks that the
command is gone. With no previous release, only the install and the removal are tried. To try it by hand:
`docker run --rm -v "$PWD:/work:ro" -w /work debian:13 sh packaging/linux/trial/upgrade.sh deb <version> <old> <new>`,
with the packages in `<old>` and `<new>` (family `deb`, `rpm` or `arch`).

## After the publication

- **Site.** A release published with the token of a workflow does not start `Pages` by itself, so the job `publish`
  starts it (`gh workflow run pages.yml`). The site reads the latest published release when it is built, and
  `version.json` takes its version from there. The job `site` waits for the deployment, then asks the real address for
  `version.json` for ten minutes, because of the cache; it fails loudly if the version never shows. It also fails at once
  when the repository variable `PUBLISH_SITE` is not `true`, since the site would be built and never deployed.
- **Linux repository** (BaptGosse/linux-packages): it looks at the releases on its own schedule, so the packages are served
  within the hour. If the secret `PACKAGES_DISPATCH_TOKEN` exists (a token that may start workflows in that repository), the
  job `publish` also runs `gh workflow run publish.yml -R BaptGosse/linux-packages` to make it look at once. Without the
  secret, it says nothing and does nothing. No secret is required to release.
- **AUR**: started by `publish` when the secret `AUR_SSH_PRIVATE_KEY` exists.
- **Former address** (`Repositories`): it refuses to run until linux-packages serves the release. After the hour, run
  `gh workflow run repositories.yml -f tag=v<version>`; it then starts `Pages` again.
- **winget and Chocolatey**: sent by hand to Microsoft and Chocolatey, as before. The proofs (`winget` and `chocolatey`
  inputs of `Builds`) can be started by hand against the published release.
- Check: the release page, `https://openstentor.baptgosse.eu/downloads/`, then, after an hour,
  `curl -fsS https://packages.baptgosse.eu/programs.tsv | grep openstentor` shows the new version for every system.

## Releasing by hand (when the automatic way is not wanted)

Pushing a tag `v<version>`, or Actions, Builds, Run workflow with the systems `linux windows macos others` and "draft" ticked,
still prepares the draft release without the gate, the trials or the publication. Read the notes and the files,
try the packages, publish the draft yourself (leave "Set as a pre-release" **unticked**), then start `Pages`,
`Repositories` and `AUR` by hand: a publication by hand starts them by itself.

## Looking at the site before a release exists

`OPENSTENTOR_PRETEND_RELEASE=<file>` makes the build of the site read a release from a JSON file in the shape of the
GitHub API, with the real file names of the packaging (`site/tests/fixtures/release-0.1.0.json`), for example
`OPENSTENTOR_PRETEND_RELEASE=$PWD/tests/fixtures/release-0.1.0.json bun run build` in `site/`. The build refuses to
start on GitHub's machines with this variable set: such a site must never be published.

## When something fails

- **`decide` says a file is not at the new version**: fix it and merge again; nothing was built.
- **The run is red before `publish`**: nothing is published, the draft stays. Read the summary of `gate` (missing files, the
  proof) or the log of the failed trial, fix on `main` with a new commit that touches `Cargo.toml` (or run `Release` by hand):
  the draft is replaced. Or Actions, the run, "Re-run failed jobs" for a flaky job.
- **The release is published but `site` is red**: run Pages by hand (Actions, Pages, Run workflow).
- **linux-packages refused the release**: its run is red and says why (`gh run list -R BaptGosse/linux-packages`). It goes
  on serving the previous version.
- **Repositories failed**: read its summary, fix, then Actions, Repositories, Run workflow with the tag. The release itself
  is not touched, and the former address goes on serving the previous tree.
- **A package is wrong**: delete the release (keep the tag until you have a fixed build), fix, and release the next version.
  Never replace a file of a published release: the checksums and the attestations would no longer match.

## What only a real run proves

The whole `Release` workflow ran for the first time for 0.7.0, on 20 December 2026: 2 hours 29 minutes from its start to the
publication, OpenBSD being the last build. `gate`, the five upgrade trials and the publication passed. Pages failed once, because it
took its pictures from a run that had none: it now takes the newest run that has some. Still to be seen:

The size of the former tree against the limits of Pages (1 GB per site, 900 MB for the tree), the installation from the
shared repository on a clean system, the Windows and macOS packages with a console (they are only opened on test machines), and the provenance of a release
published from a draft that the workflow created.

## Windows: signing and the Microsoft Store

Every Windows file is unsigned until a certificate exists. The job `Windows installer and MSIX bundle` makes the
`-windows-setup.exe` and the MSIX bundle after the three `Windows` jobs. Each `Windows` job also makes the `.zip` and
`-windows-<arch>-portable.exe`, a copy of `OpenStentor.exe` whose name makes it keep its files in `OpenStentor-data`; they
reach `SHA256SUMS` and the attestations with the other files of `dist`.

- **Unsigned bundle.** With no certificate, `openstentor-<version>-windows.msixbundle` goes to the artifact
  `store-windows`, never to the release, because Windows cannot install it. It is the file to upload to the Store.
- **Store identity.** Reserve the name in Partner Center, then copy three values from "Product identity" into the
  repository variables `MSIX_IDENTITY_NAME`, `MSIX_PUBLISHER` (the `CN=...` line) and `MSIX_PUBLISHER_DISPLAY_NAME`.
  The Store signs the package itself. The capability `runFullTrust` needs the Store's approval at submission; it is the
  only one the package declares.
- **Signed bundle.** With the secrets `MSIX_CERTIFICATE` (a `.pfx`, base64) and `MSIX_CERTIFICATE_PASSWORD`, and the
  two variables above matching the subject of the certificate, the bundle is signed, joins the release and comes with
  `openstentor-<version>-windows.appinstaller`, to publish at `https://openstentor.baptgosse.eu/windows/openstentor.appinstaller`.
  The same certificate can sign the MSI and the setup program with `signtool`.
- **The site.** Set `STORE_URL` in `site/src/lib/config.ts` once the listing exists; the button shows in nine languages.
  Nothing of the MSIX shows on the site before.
- **Opened before it is published.** On a tag, the Windows files are installed and opened on a Windows machine, and the
  macOS disk image on a Mac, for Apple and Intel processors. Every page is opened without a graphics card on Linux
  (`tools/software-pages.sh PROGRAM` does it here), and the draft is not made when one of them fails. Look at the pictures of the artifacts `windows-proof` and
  `macos-proof` before publishing the draft.
- **Proof.** Actions, Builds, Run workflow, system `windows`, "proof" ticked: installs every format on a Windows machine,
  with and without interface, and keeps the pictures in the artifact `windows-proof`. `programs_run` packages again the
  programs of an earlier run without compiling.

## Windows Package Manager (winget)

`winget install OpenStentor` works once Microsoft has merged the manifests into
[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs). Nothing is submitted yet and nothing announces
winget: `docs/install.md`, the README, the release notes and the site stay silent until the first pull request is
merged. The package is `BaptGosse.OpenStentor` (moniker `openstentor`), made of the three MSI of the release.

What is in the repository, all in `packaging/windows/winget/`:

- `make.py`: writes the manifests of one version (manifest schema 1.28.0: version, installer, default locale
  `en-US` and eight more locales) from the three MSI of a release. It reads the product code, the upgrade code and the
  version from each MSI itself, because the product code changes with every build, and checks the SHA-256 against
  `SHA256SUMS`. The descriptions come from `packaging/windows/loc/*.wxl` and from the site: nothing is translated in
  the script. Python 3 and nothing else.
- `validate.py`: checks the result against the JSON schemas of winget-cli (`pip install jsonschema pyyaml`), for a
  Linux machine without `winget validate`.
- `proof.ps1`, called by the job `Winget proof` of `builds.yml`: see below.

### Each version

| Step | Who | How |
|------|-----|-----|
| 1. Publish the GitHub release | you | the steps above; winget reads the files at their public address |
| 2. Write the manifests | you or the proof | `python3 packaging/windows/winget/make.py --version 0.5.0 --files /tmp/msi --download --out /tmp/winget` writes `/tmp/winget/manifests/b/BaptGosse/OpenStentor/0.5.0/` (11 files) |
| 3. Check them | you, optional | `python3 packaging/windows/winget/validate.py /tmp/winget/manifests/b/BaptGosse/OpenStentor/0.5.0` |
| 4. Prove them on Windows | the workflow, started by you | Actions, Builds, Run workflow: version `0.5.0`, systems `none`, winget `after` |
| 5. Submit them | you (the first time), then the owner of the token | see "First submission" |
| 6. Wait for Microsoft | Microsoft's pipeline and a moderator | labels on the pull request; answer within 5 days when `Needs-Author-Feedback` shows |

**The proof (`Winget proof`).** Started by hand only: no tag and no schedule starts it. It runs on `windows-2025`,
installs winget with the documented bootstrap (`Install-Module Microsoft.WinGet.Client`,
`Repair-WinGetPackageManager -AllUsers`) when the machine has none, turns on `LocalManifestFiles`, then:

1. writes the manifests and runs `winget validate --manifest`;
2. installs the last published version from its own manifest (real address on GitHub);
3. upgrades to the new version (`winget upgrade --manifest`, and `winget install --manifest` over it if the first
   refuses, with a warning in the log);
4. checks Installed apps (one entry, the right version, product code and publisher), the two programs,
   `openstentor --version` and the `PATH` of the machine;
5. uninstalls (`winget uninstall --manifest`, then `--product-code`) and lists what is left: no entry, no program,
   no shortcut, no registry key, no `PATH` entry. The shows and settings in `%APPDATA%\openstentor` stay on purpose.

The release files must exist at their address for winget to download them, so there are two stages:

- **`before`, while the release does not exist** (the draft, or a build you want to look at): choose systems
  `windows` (or give `proof_run`, the id of an earlier run), winget `before`. The three MSI of the run are served on
  `http://127.0.0.1:8080` by `python -m http.server` on the runner, and the manifests are written for that address.
  winget accepts plain HTTP and checks the hash all the same. These manifests are for the proof only: never submit
  them (the artifact `winget-proof-before` says so by its addresses).
- **`after`, once the release is public**: systems `none`, winget `after`. `make.py --download` fetches the real
  files and checks them against `SHA256SUMS`; the manifests carry the real addresses and winget downloads from
  GitHub. The artifact `winget-proof-after` holds `manifests/`, which is what you submit, and the logs.

Do `before` on the first build and `after` right after publishing, before the pull request. Not done yet: the job
has never run on a real machine; the first run may need a fix (the bootstrap of winget on a server image is the
most likely place).

### First submission (you, by hand)

Only you can do these: they need your GitHub account and your agreement.

1. Sign Microsoft's Contributor License Agreement as yourself, at <https://cla.opensource.microsoft.com>. The bot of
   the pull request asks for it; a pull request that passes validation is still blocked without it.
2. Fork `microsoft/winget-pkgs` under your account.
3. Clone it sparsely (the repository is huge):
   `git clone --filter=blob:none --no-checkout https://github.com/<you>/winget-pkgs && cd winget-pkgs && git sparse-checkout set manifests/b/BaptGosse && git checkout`.
4. `git checkout -b BaptGosse.OpenStentor-0.5.0`, copy the folder `manifests/b/BaptGosse/OpenStentor/0.5.0` made by
   step 2 (from the `after` proof) into the same place, commit, push the branch.
5. Open the pull request towards `microsoft/winget-pkgs`, title `New package: BaptGosse.OpenStentor version 0.5.0`,
   and tick the checklist of the template (CLA, one manifest only, validated and tested locally, schema 1.28).
   One package version per pull request, manifest files only, no second pull request for the same version.
6. Follow the labels (`Azure-Pipeline-Passed`, `Validation-Completed`, or an error label: the guide is
   <https://github.com/microsoft/winget-pkgs/blob/master/doc/ValidationFailureGuide.md>). Once merged, the package
   shows up in `winget search openstentor` within about an hour.

What Microsoft may question, so that you can answer on the pull request:

- **Unsigned installers.** Neither the policy nor the validation guide requires a signature for an MSI, and the
  validation only runs antivirus scans, a Defender scan after installation and a SmartScreen check of the URLs. An
  unsigned MSI is fine; a detection by an antivirus is not, and then the file goes to Microsoft's false-positive form.
- **The publisher.** `Publisher` is `OpenStentor contributors`, the manufacturer written in the MSI, because the
  policy asks it to match the entry of Installed apps. The identifier starts with `BaptGosse`, the GitHub account that publishes
  the files; the publisher name differs from it, which Microsoft may ask about. `PackageUrl` is the site, which links to the release,
  so that the installer address can be found from it (the domain check looks for that).
- **The RØDE name.** Policy 2.2 (names and logos of others) is checked by a scan of the name, publisher, description
  and tags, and a hit only sends the pull request to manual review (`Policy-Test-2.2`). The texts say that the project is
  independent and not made by RØDE, and name the console only to say what the software works with, as the site does.
  The tag `rodecaster` is the one most likely to be questioned: remove it from `TAGS` in `make.py` if it is.
- **Elevation.** The MSI installs per machine and asks for administrator rights itself. The validation installs as a
  standard user; `ElevationRequirement` is left out, as in other per-machine MSI packages. If the pipeline answers
  `Validation-Unattended-Failed`, add `ElevationRequirement: elevationRequired` in `make.py`.

### Later versions on their own

Two tools can send the pull request after each release. Both need a **classic** personal access token with the
`public_repo` scope (fine-grained tokens are not supported by either), a fork of `winget-pkgs`, and the package
already merged once.

- **`wingetcreate` (Microsoft).** In a Windows job after the release:
  `wingetcreate update BaptGosse.OpenStentor --version 0.5.0 --submit --urls <the three MSI addresses, each followed by |x64, |arm64 or |x86>`
  with the token in the environment variable `WINGET_CREATE_GITHUB_TOKEN` (never in the command line, where it may be
  logged). It creates the fork and the pull request itself. Documentation: `doc/update.md` and `doc/token.md` of
  `microsoft/winget-create`.
- **`vedantmgoyal9/winget-releaser`** (a third-party action built on Komac), triggered by `release: released`, with
  `identifier: BaptGosse.OpenStentor`, `installers-regex: 'windows-.*\.msi$'` (the default would also pick the setup
  program and the MSIX bundle) and `token: ${{ secrets.WINGET_TOKEN }}`. Add the `workflow` scope to the token, or the
  synchronisation of the fork fails now and then.

Both copy the texts of the previous version and update the addresses, hashes and product codes. Look at the first
automatic pull request closely: the nine locales, the three architectures and the `AppsAndFeaturesEntries` (which hold
the upgrade code) must all survive, and `make.py` is the reference for how they look. When in doubt, keep sending the
pull request by hand from `make.py`'s output.

**The risk of the token.** A classic `public_repo` token can write to every public repository of its account,
including this one: whoever steals it can push to `OpenStentor`. Keep it out of the repository's general secrets:
create a GitHub environment `winget` with the secret in it and yourself as required reviewer, pin the action to a
commit (the repository pins all of its actions), and trigger it on the published release only. Better still, put the
fork and the token on a separate account that has no access to this repository, and set `fork-user` to it. Delete the
token when the automation is dropped.

## Chocolatey

`choco install openstentor` works once the moderators of the community repository have approved the package. Nothing
is pushed yet and nothing announces Chocolatey: `docs/install.md`, the README, the release notes and the site stay
silent until the first version is approved. The package is `openstentor` (title `OpenStentor`) and, like the winget
one, downloads the MSI of the release: it embeds no program, so no right of distribution has to be proved.

What is in the repository, all in `packaging/windows/chocolatey/`:

- `make.py`: writes the package of one version (`openstentor.nuspec` and `tools/chocolateyInstall.ps1`) from the MSI
  of a release. It reuses `winget/make.py` for the texts (English only here), the checks of each MSI (platform,
  version, product name, SHA-256 against `SHA256SUMS`) and the download, so the two packages cannot disagree. The
  script picks the x86, x64 or ARM64 MSI, with `/qn /norestart` and the SHA-256 of each file. Chocolatey knows only two
  addresses, so the ARM64 one is chosen by the script, from the architecture of the machine in the registry (an
  emulated x64 Chocolatey would otherwise see AMD64); `--forcex86` selects the 32-bit MSI, which is how the verifier
  of Chocolatey starts. There is no uninstall script: Chocolatey's automatic uninstaller removes an MSI by itself.
- `validate.py`: the rules of the package validator that can run offline (requirements CPMR0001 to CPMR0032 and
  CPMR0071 to CPMR0076 that apply, and the guidelines), on a folder or a `.nupkg`. The validator of
  community.chocolatey.org stays the reference.
- `proof.ps1`, called by the job `Chocolatey proof` of `builds.yml`: see below.
- `../proof-common.ps1`, shared with the winget proof.

### Each version

| Step | Who | How |
|------|-----|-----|
| 1. Publish the GitHub release | you | the steps above; the package downloads the files at their public address |
| 2. Write the package | you or the proof | `python3 packaging/windows/chocolatey/make.py --version 0.5.0 --files /tmp/msi --download --out /tmp/choco` writes `/tmp/choco/openstentor/` |
| 3. Check it | you, optional | `python3 packaging/windows/chocolatey/validate.py /tmp/choco/openstentor` |
| 4. Prove it on Windows | the workflow, started by you | Actions, Builds, Run workflow: version `0.5.0`, systems `none`, chocolatey `after` |
| 5. Push it | you (the first time), then the owner of the key | `choco pack` in the folder, then `choco push openstentor.0.5.0.nupkg --source https://push.chocolatey.org/` |
| 6. Wait for the moderators | Chocolatey | automated validator, verifier and scanner, then a human; answer on the package page |

**The proof (`Chocolatey proof`).** Started by hand only: no tag and no schedule starts it. It runs on `windows-2025`,
which has Chocolatey. The local folder is the only source, so nothing leaves the machine:

1. writes the package, runs `validate.py`, `choco pack`, and checks that the `.nupkg` is small (no program inside);
2. installs the last published version from its own package, then `choco upgrade` to the new one;
3. checks Installed apps (one entry, the right version and publisher), the two programs, `openstentor --version`,
   `choco list` and the `PATH` of the machine;
4. `choco uninstall`, then lists what is left: no entry, no program, no shortcut, no registry key, no `PATH` entry, no
   folder in `lib`;
5. installs again with `--forcex86`, checks the 32-bit program and removes it.

The two stages are the ones of winget: **`before`** (systems `windows`, or `proof_run`) serves the three MSI of the run
on `http://127.0.0.1:8080`; **`after`** (systems `none`, once the release is public) downloads the real files. Only the
package of the `after` run (artifact `chocolatey-proof-after`, folder `new/openstentor` and the `.nupkg` in `feed`) is
the one to push. Not done yet: the job has never run on a real machine.

### First push (you, by hand)

1. Create an account at <https://community.chocolatey.org/account/Register>, confirm the e-mail, and keep the
   notifications of the site on: the moderators write there.
2. Copy the API key of the account page (`Your API Key`) into a password manager, and nowhere else.
3. `choco apikey --api-key <key> --source https://push.chocolatey.org/` on your computer, or add `--key` to the push.
4. Push the `.nupkg` of the `after` proof (step 5 above). The first version of a new package always goes to a human.
5. Watch the package page (status Pending, Ready, Waiting, Responded). Answer there, or fix and push the same version
   again while it is not approved. A package left in Waiting for 20 days gets a reminder and is rejected 15 days
   later (it can be reopened within a year).

What the moderators may refuse or question:

- **The icon.** `iconUrl` is `https://openstentor.baptgosse.eu/icon.svg`: an address the project controls, not a raw
  GitHub address (CPMR0076, refused). It is an SVG, which the rules allow; PNG is "strongly preferred" and at least
  128 px. If asked, publish a PNG on the site and change `make.py`.
- **The publisher.** `authors` is `OpenStentor contributors`, as in the MSI; the rule that author and maintainer should
  match is only a note (CPMR0068).
- **The RØDE name.** The title, summary and description say that the project is independent and not affiliated with RØDE,
  and name the console only to say what the software works with. The tag `rodecaster` is the one most likely to be
  questioned: remove it from `TAGS` in `winget/make.py` (shared) if it is.
- **Unsigned MSI.** Neither the requirements nor the guidelines ask for a signature. A detection by the scanner is
  another matter: answer on the page with the VirusTotal results and the source.
- **Download and checksum.** Files come from the project's official address, the version in the address is the version of
  the package, and every file has a SHA-256 (CPMR0027, CPMR0073). Silent by default.
- **Uninstall without a script.** The verifier installs (32-bit, then 64-bit), upgrades and uninstalls; the automatic
  uninstaller needs no script for an MSI. If a moderator insists on a `chocolateyUninstall.ps1`, write one with
  `Uninstall-ChocolateyPackage` and the product code read from the registry.
- **Reboot codes.** `3010` and `1641` are accepted as success.
- **Naming.** `openstentor` is lowercase, 11 characters, without a dot or the word chocolatey, as the rules ask.

Sources: <https://docs.chocolatey.org/en-us/create/create-packages/>,
<https://docs.chocolatey.org/en-us/community-repository/moderation/>,
<https://docs.chocolatey.org/en-us/community-repository/moderation/package-validator/rules/>,
<https://docs.chocolatey.org/en-us/community-repository/moderation/package-verifier>,
<https://docs.chocolatey.org/en-us/create/commands/push/>.

### Later versions on their own

After the first approval, a job can push each release: in a Windows job after the release, run `make.py --download`,
`choco pack`, then `choco push <file> --source https://push.chocolatey.org/ --api-key "$env:CHOCOLATEY_API_KEY"`
with the key in a secret of a GitHub environment `chocolatey` (never in the command line of a log, and never in the
general secrets). Each new version still goes through the automated checks and, until the package is a
[trusted package](https://docs.chocolatey.org/en-us/faqs#what-is-a-trusted-package), through a human, so it can wait
for days: keep watching the e-mails. Chocolatey does not publish before approval, so a failed push or a refused version
never reaches users.

**The risk of the key.** The API key of an account can push any version of any package of that account, with scripts
that run as administrator on every computer that installs it. Whoever steals it can publish a program under the name
of OpenStentor. Put it in an environment with yourself as required reviewer, trigger the job on the published release
only, pin every action to a commit (the repository does), keep the account for this one package, and regenerate the
key (account page, `Regenerate API Key`) if in doubt or when the automation is dropped.
