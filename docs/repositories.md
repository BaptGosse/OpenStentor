# Package repositories: how they work and what the maintainer does

Users add one repository and update OpenStentor with their system, see [install.md](install.md#repositories).
This page is for the person who publishes.

## The shared repository

Newcomers add `https://packages.baptgosse.eu`, the repository that the programs of BaptGosse share. It lives in its own
project, [BaptGosse/linux-packages](https://github.com/BaptGosse/linux-packages), with its key, its secrets, its domain and its
own guide. Nothing here builds it and nothing here holds a right on it:

```
Builds (tag v*)  ->  draft release  ->  you publish it  ->  linux-packages takes it within the hour
```

1. A version tag starts `builds.yml`, which prepares a draft release with the rpm, deb, AppImage, tar.gz, msi files and
   the Arch packages `openstentor-<version>-1-x86_64.pkg.tar.zst` and `-aarch64`. The job `Arch packages` makes them
   from the Linux archives with `packaging/repository/build.sh package` (no compilation, no signature: they carry the
   checksum and the provenance attestation of the release like every other file).
2. You review and publish the release.
3. Within the hour, linux-packages sees it, checks `SHA256SUMS` and the provenance, signs the packages and serves them. If a
   check fails, it refuses the release, goes on serving the previous version, and its run ends red.

To have it look at once, give this repository the secret `LINUX_PACKAGES_TOKEN`, a fine-grained token limited to
`BaptGosse/linux-packages` with "Contents: read and write": `shared-repository.yml` then tells it at each release. Without the
secret that workflow does nothing. Or by hand: `gh workflow run publish.yml -R BaptGosse/linux-packages`.

What linux-packages needs from a release: the three kinds of packages for the processors of its `programs.conf`,
`SHA256SUMS`, and an attestation for each file. Its address and the fingerprint are written in
`packaging/repository/settings.env` for the documents and the site: `set-setting.sh` changes them everywhere, `check-settings.sh`
fails when a file shows another one.

The signing key is the same for the two repositories: fingerprint `81F9713FF802032E525D7450016A27829811841F`. Its creation, its backup, its renewal and
what to do when it leaks are in the [maintenance guide](https://github.com/BaptGosse/linux-packages/blob/main/docs/maintenance.md) of
linux-packages. When the secret changes there, change it here too, as long as the former repository is built here.

## The former repository

For the 0.2.0, the repository was at `https://openstentor.baptgosse.eu`, under `/rpm`, `/deb` and `/arch`, named `openstentor`. Those who added it
keep it until their next update, so this address goes on serving, and moves them.

**How they are moved.** `repositories.yml` runs at each release, or by hand with a tag. It puts beside the packages of the release
the release package of the shared repository, which `shared-release.sh` takes from the new address after checking its signature:

| System | What the former repository gives | What a normal update does |
|--------|---------------------------------|---------------------------|
| rpm | `baptgosse-release`, which obsoletes `openstentor-release` | removes `openstentor.repo`, installs `baptgosse.repo`. At the following command `dnf` asks to accept the key for the new address: it keeps one answer per address. Without an answer it leaves this repository out and goes on with the others |
| deb | `openstentor-release` 2, with the files of `baptgosse-release` | installs `baptgosse.sources`, sets `openstentor.sources` aside as `openstentor.sources.save`. `apt-get upgrade` is enough: no new package is needed |
| Arch | `openstentor-release` 2 | changes the address in `openstentor-mirrorlist`. The section `[openstentor]` stays in `pacman.conf`, and linux-packages serves its database under that name too |

A computer that never had `openstentor-release` (an installation without the recommended packages) stays with the former
address, which goes on working; it moves when one of these packages gets installed. Someone who follows the old commands today
ends in the same place as the others.

On Arch, whoever reinstalls the same 0.2.0 after the move is told once that the file in the cache is corrupted: the former repository
made its package again from the archive, the shared one serves the file of the release. Answer yes, and repeat the command.
An update is not concerned.

The file `Release` of the former deb repository keeps `Origin: OpenStentor`: `apt-get update` fails when that word changes.

**The order matters.** A computer must never be sent to an address that does not serve yet:

1. linux-packages serves OpenStentor at `https://packages.baptgosse.eu`, its final address, over https.
2. The branch with these scripts is merged: the documents and the site then give the new address.
3. `gh workflow run repositories.yml -R BaptGosse/OpenStentor -f tag=<last release>`: the former address now moves people.

`shared-release.sh` refuses step 3 while step 1 is not done: it asks the new address for OpenStentor on every required processor.

**The end.** After some months, `gh workflow disable repositories.yml -R BaptGosse/OpenStentor`. The last tree stays in the
release `repository-tree`, asset `repositories.tar`, and `pages.yml` goes on putting it in the site: the address still
answers, and still moves the computers that come back after a long time. Never remove that asset: the update of the whole
system fails on a computer whose repository answers "not found". Run the workflow once more when the key is renewed,
because `apt` refuses a signature made with an expired key.

**Its limits.** Two versions of each package are kept, the build fails on an unsigned package, a missing processor or a tree over
900 MB (`MAX_REPOSITORY_MB`), and `pages.yml` stops above 1 GB for the whole site.

### Its secrets

`REPOSITORY_SIGNING_KEY` and `REPOSITORY_SIGNING_PASSPHRASE`, the same as in linux-packages. To be removed once the workflow is
disabled for good.

### The domain of the site

The site is served at `https://openstentor.baptgosse.eu`. A CNAME that points to GitHub Pages without a verified domain can be claimed
by anyone who sets it as the custom domain of their own repository, and they would then serve packages to the users of
the former repository. The domain `baptgosse.eu` stays verified in the GitHub account, the record is for this name only and never a
wildcard, and it is deleted when the project is retired.

## The files of the other systems

Builds also makes the files below. No repository serves them yet: they are release files. The workflow of the former
repository takes the rpm of Fedora only (`*.fc*.rpm`), so that an openSUSE or a RHEL rpm never lands in the Fedora
repository. A repository for them belongs to the shared one, and would need:

| System | Release files | What a repository needs |
|--------|---------------|--------------------------|
| openSUSE (Leap 16.0 and Tumbleweed) | `openstentor-<version>-1.suse.<arch>.rpm`, x86_64 and aarch64 | `opensuse/<arch>/` made by `createrepo_c`, with signed `repomd.xml` (`repomd.xml.asc` and the key), every rpm signed (`rpmsign`); a `.repo` file for `zypper addrepo`; `zypper addrepo --gpgcheck-strict` and `zypper refresh` import the key |
| RHEL 10, AlmaLinux, Rocky, CentOS Stream | `openstentor-<version>-1.el10.<arch>.rpm` | `el10/<arch>/` the same way, a `.repo` with `$basearch`; the package only recommends ffmpeg, which comes from EPEL |
| Alpine, postmarketOS | `openstentor-<version>-r0.<arch>.apk` and `openstentor-openrc-<version>-r0.<arch>.apk`, one folder per processor | `alpine/v3.24/main/<arch>/` holding the packages named `openstentor-<version>-r0.apk` (take `.<arch>` off the release name), `APKINDEX.tar.gz` made by `apk index` and signed with `abuild-sign`; the public key `<name>.rsa.pub` in `/etc/apk/keys` (served beside the repository) and a line in `/etc/apk/repositories` |
| Void Linux | `openstentor-<version>_1.<arch>.xbps`, `<arch>` being `x86_64`, `aarch64`, `x86_64-musl`, `aarch64-musl` | one folder per libc (`void/`, `void/musl/`) with the packages and the `<arch>-repodata` made by `xbps-rindex -a`, then signed by `xbps-rindex --privkey <key.pem> --signedby <name> -s <folder>` and `-S <packages>`; the user imports the key the first time with `xbps-install -S -R <url>` |

The apk files of a release are signed with an RSA key when the secret `APK_SIGNING_KEY` (the private key in PEM) and
the variable `APK_KEY_NAME` (the name of the public key file, without `.rsa.pub`) exist; without them Builds signs with a
key made for the run, which only the trial of that run trusts, and `--allow-untrusted` is needed to install them.
Make the key with `openssl genrsa -out key.rsa 4096`, give the public part to the repository, and keep the private
part in the secret.

## The AUR account (optional)

Two packages go to the AUR, each in its own repository `ssh://aur@aur.archlinux.org/<name>.git`:

- `openstentor`: built from the source archive and the vendored-crates archive of the release (fixed assets, the
  checksums are in the `PKGBUILD`), offline, `makedepends=(cargo python)`. The build needs about 7 GB of memory: the
  workflow `Arch source build` proves it on a GitHub machine (Actions, Arch source build, Run workflow).
- `openstentor-bin`: the Linux archive of the release, for x86_64 and aarch64, `provides=(openstentor=<version>)` and
  `conflicts=(openstentor)`.

`openstentor-git` (`packaging/linux/arch/git/PKGBUILD`) is kept for later and is not published.
Both published packages carry the licence file `LICENSE` (0BSD, the text Arch asks for) and `REUSE.toml`, copied
from `packaging/linux/arch/aur/`; the maintainer line holds the noreply address only.

1. Create an account on aur.archlinux.org (its registration is sometimes closed: nothing here depends on it).
2. `ssh-keygen -t ed25519 -f "<private folder>/aur_ed25519" -C openstentor-aur -N ''`
3. Add the `.pub` file in the account, My Account, SSH Public Key.
4. `gh secret set AUR_SSH_PRIVATE_KEY -R BaptGosse/OpenStentor < "<private folder>/aur_ed25519"`
5. The host key in `settings.env` (`AUR_HOST_KEY_SHA256`) is the one that `ssh-keyscan -t ed25519 aur.archlinux.org`
   and the home page https://aur.archlinux.org show (the wiki page no longer lists it). The workflow refuses to push
   if it differs.

`aur.yml` runs at each published release. To start it by hand: Actions, AUR, Run workflow, tag `v0.1.0`. Or
`gh workflow run aur.yml -R BaptGosse/OpenStentor -f tag=v0.1.0`. It downloads the files of the release, checks them
against `SHA256SUMS` and the attestations, makes the packages (artifact `output-aur`, to read before the first push) and
pushes them. Each package is tried even if the other fails; the job ends red with the reason of each failure, for
example "the AUR refused the key" while the account or its key is missing. Nothing else fails with it.

**Sentence for install.md, to add only once the packages are on the AUR.** It goes at the end of the paragraph that
follows the Arch commands, after the sentence about `openstentor-mirrorlist` (the old sentence about the AUR is gone on
purpose). One per language, in `docs/install.md` and `site/src/lib/lang/<code>/docs/install.md`:

- English (`en`): The AUR also has `openstentor` (built from the source archive of the release) and `openstentor-bin` (the program of the release, not compiled): install them with your AUR helper.
- French (`fr`): L’AUR propose aussi `openstentor` (construit depuis l’archive des sources de la version) et `openstentor-bin` (le programme de la version, sans compilation) : installez-les avec votre assistant AUR.
- German (`de`): Das AUR hat auch `openstentor` (aus dem Quellarchiv des Releases gebaut) und `openstentor-bin` (das Programm des Releases, ohne Kompilieren): mit dem AUR-Helfer installieren.
- Dutch (`nl`): De AUR heeft ook `openstentor` (gebouwd uit het bronarchief van de release) en `openstentor-bin` (het programma van de release, zonder compileren): installeer ze met je AUR-helper.
- Italian (`it`): L’AUR offre anche `openstentor` (compilato dall’archivio dei sorgenti della versione) e `openstentor-bin` (il programma della versione, senza compilazione): installali con il tuo helper AUR.
- Spanish (`es`): El AUR también tiene `openstentor` (compilado desde el archivo de código fuente de la versión) y `openstentor-bin` (el programa de la versión, sin compilar): instálalos con tu asistente del AUR.
- Chinese (`zh`): AUR 里还有 `openstentor`（由发布的源码包构建）和 `openstentor-bin`（直接使用发布的程序，不需要编译）：用你的 AUR 助手安装。
- Russian (`ru`): В AUR есть также `openstentor` (собирается из архива исходников релиза) и `openstentor-bin` (программа из релиза, без компиляции): установите их помощником AUR.
- Danish (`da`): AUR har også `openstentor` (bygget ud fra kildearkivet i udgivelsen) og `openstentor-bin` (udgivelsens program, uden kompilering): installer dem med din AUR-hjælper.

## Switch on

```
gh variable set PUBLISH_SITE --body true -R BaptGosse/OpenStentor
```

Nothing is public before that: `pages.yml` builds the site and the former repository but deploys only when this
variable is `true`.
