# Making a release

For the person who pushes the tag. The package repositories are explained in [repositories.md](repositories.md).

```
tag v<version>  ->  Builds  ->  draft release  ->  you publish it  ->  linux-packages (within the hour), Pages, AUR
                                                                   ->  Repositories (the former address)  ->  Pages
```

## Before

1. `Cargo.toml` and `CHANGELOG.md` show the version, and the changelog date is written.
2. `packaging/release-notes.md` is the text of the release: check the file names it shows, they carry the version.
3. Everything is merged into `main`: `repositories.yml` and `pages.yml` read the scripts, the settings and the
   site of the default branch, not those of the tag.
4. `packaging/repository/check-settings.sh` ends with "every file shows".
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
5. Publishing starts four workflows:
   - `Pages` rebuilds the site, which now finds the release and offers its files.
   - `Shared repository` tells BaptGosse/linux-packages, the repository that users add, to look at once. Without its
     optional token it does nothing, and linux-packages sees the release within the hour. It checks `SHA256SUMS` and the
     attestations, signs the packages and serves them.
   - `Repositories` does the same for the former address, which still serves those who added it for the 0.2.0, stores the tree
     in the release `repository-tree`, then starts `Pages` again, which carries it.
   - `AUR` pushes `openstentor` and `openstentor-bin` to the AUR: it fails alone, and stays red until the
     AUR account and its key exist (see [repositories.md](repositories.md#the-aur-account-optional)).
6. Check: the release page, `https://openstentor.baptgosse.eu/downloads/`, then, after an hour,
   `curl -fsS https://packages.baptgosse.eu/programs.tsv | grep openstentor` shows the new version for every system.

## Looking at the site before a release exists

`OPENSTENTOR_PRETEND_RELEASE=<file>` makes the build of the site read a release from a JSON file in the shape of the
GitHub API, with the real file names of the packaging (`site/tests/fixtures/release-0.1.0.json`), for example
`OPENSTENTOR_PRETEND_RELEASE=$PWD/tests/fixtures/release-0.1.0.json bun run build` in `site/`. The build refuses to
start on GitHub's machines with this variable set: such a site must never be published.

## When something fails

- **linux-packages refused the release**: its run is red and says why
  (`gh run list -R BaptGosse/linux-packages`). It goes on serving the previous version.
- **Repositories failed**: read its summary, fix, then Actions, Repositories, Run workflow with the tag. The
  release itself is not touched, and the former address goes on serving the previous tree.
- **The site did not change**: Actions, Pages, Run workflow.
- **A package is wrong**: delete the release (keep the tag until you have a fixed build), fix, build again.
  Never replace a file of a published release: the checksums and the attestations would no longer match.

## What only a real run proves

The size of the former tree against the limits of Pages (1 GB per site, 900 MB for the tree), the installation from the
shared repository on a clean system, the Windows and macOS packages with a console (they are only opened on test machines), and the provenance of a release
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
