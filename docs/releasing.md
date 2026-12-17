# Making a release

For the person who pushes the tag. The repositories, their key and their one-time setup are in
[repositories.md](repositories.md).

```
tag v<version>  ->  Builds  ->  draft release  ->  you publish it  ->  Repositories  ->  Pages
```

## Before

1. `Cargo.toml` and `CHANGELOG.md` show the version, and the changelog date is written.
2. `packaging/release-notes.md` is the text of the release: check the file names it shows, they carry the version.
3. Everything is merged into `main`: `repositories.yml` and `pages.yml` read the scripts, the settings and the
   site of the default branch, not those of the tag.
4. `packaging/repository/check-settings.sh --for-release` ends with "every file shows".
5. The secrets `REPOSITORY_SIGNING_KEY` and `REPOSITORY_SIGNING_PASSPHRASE` exist, and the variable `PUBLISH_SITE`
   is `true` (`gh secret list`, `gh variable list`).

## Steps

1. `git tag v0.3.0 && git push origin v0.3.0`. Without a tag: Actions, Builds, Run workflow, version `0.3.0`,
   systems `linux windows macos others`, draft ticked.
2. Builds compiles every system (about 20 to 30 minutes, the longest is the 32-bit and cross builds), makes the Arch
   packages from the Linux archives, then the job
   `Checksums, provenance, draft release` adds `SHA256SUMS`, the provenance attestations and creates the
   **draft** `v0.3.0`, titled "OpenStentor 0.3.0 (beta)", with `packaging/release-notes.md` as its text. The
   compile-only jobs (BSD, POWER, IBM Z) do not block it.
3. If one system failed, the draft is not created: Actions, the run, "Re-run failed jobs". The draft appears when
   every packaged system has passed.
4. Open the draft, read the notes and the list of files. Leave "Set as a pre-release" **unticked**: the site and
   the "latest" link only see a release that is not a pre-release. Publish.
5. Publishing starts two workflows. `Pages` rebuilds the site, which now finds the release and offers its files.
   `Repositories` downloads the packages, checks `SHA256SUMS` and the attestations, builds and signs the rpm, deb
   and Arch trees, stores them in the release `repository-tree`, then starts `Pages` again, which carries them. It also
   calls `AUR`, which pushes `openstentor` and `openstentor-bin` to the AUR: it fails alone, and stays red until the
   AUR account and its key exist (see [repositories.md](repositories.md#5-the-aur-account-optional)).
6. Check: the release page, `https://openstentor.baptgosse.eu/downloads/`, then
   `curl -fsSI https://openstentor.baptgosse.eu/rpm/openstentor.repo` and `.../deb/openstentor.sources`.

## Looking at the site before a release exists

`OPENSTENTOR_PRETEND_RELEASE=<file>` makes the build of the site read a release from a JSON file in the shape of the
GitHub API, with the real file names of the packaging (`site/tests/fixtures/release-0.1.0.json`), for example
`OPENSTENTOR_PRETEND_RELEASE=$PWD/tests/fixtures/release-0.1.0.json bun run build` in `site/`. The build refuses to
start on GitHub's machines with this variable set: such a site must never be published.

## When something fails

- **Repositories failed**: read its summary, fix, then Actions, Repositories, Run workflow with the tag. The
  release itself is not touched.
- **The site did not change**: Actions, Pages, Run workflow.
- **A package is wrong**: delete the release (keep the tag until you have a fixed build), fix, build again.
  Never replace a file of a published release: the checksums and the attestations would no longer match.

## What only a real run proves

The signing of the three repositories with the real key, the size of the tree against the limits of Pages (1 GB per
site, 900 MB for the tree), the first deployment that unpacks the tree, the installation from each repository on a
clean system, the Windows and macOS packages with a console (they are only opened on test machines), and the provenance of a release
published from a draft that the workflow created.

## Windows: signing and the Microsoft Store

Every Windows file is unsigned until a certificate exists. The job `Windows installer and MSIX bundle` makes the
`-windows-setup.exe` and the MSIX bundle after the three `Windows` jobs.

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
| 2. Write the manifests | you or the proof | `python3 packaging/windows/winget/make.py --version 0.3.0 --files /tmp/msi --download --out /tmp/winget` writes `/tmp/winget/manifests/b/BaptGosse/OpenStentor/0.3.0/` (11 files) |
| 3. Check them | you, optional | `python3 packaging/windows/winget/validate.py /tmp/winget/manifests/b/BaptGosse/OpenStentor/0.3.0` |
| 4. Prove them on Windows | the workflow, started by you | Actions, Builds, Run workflow: version `0.3.0`, systems `none`, winget `after` |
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
4. `git checkout -b BaptGosse.OpenStentor-0.3.0`, copy the folder `manifests/b/BaptGosse/OpenStentor/0.3.0` made by
   step 2 (from the `after` proof) into the same place, commit, push the branch.
5. Open the pull request towards `microsoft/winget-pkgs`, title `New package: BaptGosse.OpenStentor version 0.3.0`,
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
  `wingetcreate update BaptGosse.OpenStentor --version 0.3.0 --submit --urls <the three MSI addresses, each followed by |x64, |arm64 or |x86>`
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
