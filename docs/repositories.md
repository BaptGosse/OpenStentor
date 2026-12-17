# Package repositories: how they work and what the maintainer does

Users add one repository and update OpenStentor with their system, see [install.md](install.md#repositories).
This page is for the person who publishes.

## How it works

```
Builds (tag v*)  ->  draft release  ->  you publish it  ->  Repositories workflow  ->  release asset  ->  Pages
```

1. A version tag starts `builds.yml`, which prepares a draft release with the rpm, deb, AppImage, tar.gz, msi files and
   the Arch packages `openstentor-<version>-1-x86_64.pkg.tar.zst` and `-aarch64`. The job `Arch packages` makes them
   from the Linux archives with `packaging/repository/build.sh package` (no compilation, no signature: they carry the
   checksum and the provenance attestation of the release like every other file).
2. You review and publish the release. That starts `.github/workflows/repositories.yml`.
3. It downloads the release files, checks `SHA256SUMS` and the build provenance, then runs
   `packaging/repository/build.sh` in a Fedora, a Debian and an Arch container (the tools differ):
   - `rpm/<processor>/` with `createrepo_c`, every rpm signed and `repomd.xml.asc`;
   - `deb/` with `apt-ftparchive`, `InRelease` and `Release.gpg`;
   - `arch/<processor>/` with `makepkg` (from the Linux archives, no compilation) and `repo-add`, every
     package and the database signed;
4. It keeps the two last versions of each package (the previous tree is read from the release asset),
   refuses an unsigned package, a missing processor, or a tree over 900 MB, and checks every signature
   with the published key.
5. The tree is stored in the release `repository-tree`, asset `repositories.tar`, and `pages.yml` is started.
6. `pages.yml` builds the site, unpacks `repositories.tar` into it and deploys, only when the variable
   `PUBLISH_SITE` is `true`.
7. At the same time `aur.yml` is called, which prepares and pushes the two AUR packages (section 5 below). It
   fails alone when the AUR refuses the push; the repositories and the site do not wait for it.

**Why a release asset.** A Pages deployment replaces the whole site. If the repositories were only
in the deployment that made them, the next deployment of the site alone (a new page, a new screenshot)
would delete them, and every `dnf update` would fail. Every deployment of `pages.yml` reads the same
asset, so the repositories always go along. The asset is replaced, not versioned, so it does not
grow the Git history. If the asset exists but cannot be read, the deployment stops instead of publishing a site without repositories.

**One address.** The address is `REPOSITORY_BASE_URL` in `packaging/repository/settings.env`, and only
there. `set-setting.sh` rewrites it in the documents and the website data; `check-settings.sh` fails when a
file shows another one (the workflow runs it first).

**Moving users when the address or the key changes.** Each system has a small package, `openstentor-release`,
that carries the repository configuration. The application recommends it, so it comes with the first
install, and a normal update then applies every later change:

| System | What the package owns | What is done at an update |
|--------|----------------------|---------------------------|
| rpm | `/etc/yum.repos.d/openstentor.repo` (`%config`: the old file is kept as `.rpmorig` or `.rpmsave`), `/etc/pki/rpm-gpg/RPM-GPG-KEY-openstentor` | `dnf upgrade` writes the new address; a new key is shown with its fingerprint before it is imported |
| deb | `/etc/apt/sources.list.d/openstentor.sources` (conffile, identical to the one the user downloaded, so no question), `/etc/apt/keyrings/openstentor.gpg` | `apt upgrade` writes the new address and the new keyring |
| Arch | `/etc/pacman.d/openstentor-mirrorlist` (in `backup=`, so a local edit becomes `.pacnew`), the keyring in `/usr/share/pacman/keyrings` | `pacman -Syu` writes the new address and trusts the new key |

pacman.conf cannot be changed by a package. It only contains `[openstentor]` and
`Include = /etc/pacman.d/openstentor-mirrorlist`, and the package owns that included file: the address
lives in it, never in pacman.conf.

**To change the address** (the old address must keep serving the new tree for a few weeks, so that
everyone's update can reach it):

```
packaging/repository/set-setting.sh REPOSITORY_BASE_URL https://new.example.org
git commit -am "Move the repositories to a new address"
```

Then run the Repositories workflow again on the last release (Actions, Repositories, Run workflow, tag of
the last release). The new `openstentor-release` (revision +1) is in the tree. Serve it from both addresses
until the users have updated (a CNAME or a redirect from the old site), then retire the old one.

## The files of the other systems

Builds also makes the files below. No repository serves them yet: they are release files, and the repository
workflow above takes the rpm of Fedora only (`*.fc*.rpm`), so that an openSUSE or a RHEL rpm never lands in the Fedora
repository. A repository for them belongs to the shared package repository, which needs:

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

## What you do once

### 1. The signing key

A key of the project, never your own. The primary key stays offline and only certifies. A signing subkey,
the only secret GitHub gets, signs the repositories. RSA is used because the oldest rpm and apt versions
cannot check newer algorithms.

```
umask 077
export GNUPGHOME="<private folder>/gnupg"
mkdir -p "$GNUPGHOME"
gpg --quick-generate-key "OpenStentor repositories" rsa4096 cert 5y
FPR=$(gpg --list-keys --with-colons | awk -F: '$1=="fpr"{print $10; exit}')
gpg --quick-add-key "$FPR" rsa4096 sign 2y
gpg --list-keys --fingerprint "$FPR"
```

`<private folder>` is a folder of your choice that only you can read, and that no repository holds. `gpg` asks for a
passphrase twice: use a long random one.

Put the fingerprint in the project and commit (until then, `settings.env`, the installation guide and the website data read `81F9713FF802032E525D7450016A27829811841F`,
and the workflow refuses to run):

```
packaging/repository/set-setting.sh REPOSITORY_KEY_FINGERPRINT "$FPR"
git add -A packaging docs site && git commit -m "Set the fingerprint of the repository key"
```

### 2. The GitHub secrets

```
gpg --armor --export-secret-subkeys "$FPR" | gh secret set REPOSITORY_SIGNING_KEY -R BaptGosse/OpenStentor
gh secret set REPOSITORY_SIGNING_PASSPHRASE -R BaptGosse/OpenStentor
```

The second command asks for the passphrase. `--export-secret-subkeys` leaves out the primary key: GitHub
never holds it. To see it for yourself, import the export in an empty keyring (`gpg --homedir "$(mktemp -d)"
--import file`): the primary key is listed as `sec#`, the `#` meaning that its secret part is absent.

### 3. The backup of the key

Without the primary key you cannot renew or revoke anything, and every user would have to be told by hand.

```
gpg --armor --export-secret-keys "$FPR" > "<private folder>/primary-secret.asc"
gpg --gen-revoke "$FPR" > "<private folder>/revocation.asc"
gpg --armor --export "$FPR" > "<private folder>/public.asc"
```

Keep `primary-secret.asc`, `revocation.asc` and the passphrase offline, in two separate places.

### 4. The domain

The site is served at `https://openstentor.baptgosse.eu`, the root of the domain, so the repositories
are at `/rpm`, `/deb` and `/arch`. Order matters, to prevent a takeover of the subdomain:

1. In the repository, Settings, Pages, set the custom domain `openstentor.baptgosse.eu`.
2. In your GitHub account (or organisation), Settings, Pages, add and verify the domain
   `baptgosse.eu` (a TXT record that GitHub gives you). A verified domain cannot be claimed by someone else.
3. Only then create the DNS record, one record for this project and never a wildcard: `openstentor` CNAME `baptgosse.github.io`.
   A wildcard would hand any unclaimed name to whoever claims it on GitHub.
4. Wait for the certificate, then tick "Enforce HTTPS".

A CNAME that points to GitHub Pages without a verified domain can be claimed by anyone who sets it as the custom
domain of their own repository, and they would then serve packages to your users. Never create the record
before step 1 and 2, and delete it when the project is retired.

### 5. The AUR account (optional)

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

To start the AUR job alone for a published release, by hand: Actions, AUR, Run workflow, tag `v0.1.0`. Or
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

### 6. Switch on

```
gh variable set PUBLISH_SITE --body true -R BaptGosse/OpenStentor
```

Nothing is public before that: `pages.yml` builds the site and the repositories but deploys only when this
variable is `true`.

## Each release

Tag, wait for Builds, review the draft, publish it. Repositories then runs by itself. To redo it for an
existing release: Actions, Repositories, Run workflow, give the tag.

## Expiry and renewal

- The signing subkey expires after 2 years, the primary key after 5. apt refuses a repository whose
  key has expired, so renew **three months before**: put the date in your calendar when you create the key.
  The build prints a warning when a key of the tree expires within 90 days.
- Renew the subkey (the primary stays offline, with `GNUPGHOME` as above):

```
SUB=$(gpg --list-keys --with-colons "$FPR" | awk -F: '$1=="sub"{getline; print $10; exit}')
gpg --quick-set-expire "$FPR" 2y "$SUB"
gpg --armor --export-secret-subkeys "$FPR" | gh secret set REPOSITORY_SIGNING_KEY -R BaptGosse/OpenStentor
packaging/repository/set-setting.sh REPOSITORY_CONFIG_REVISION next
git commit -am "Renew the signing key" && git push
```

  then run the Repositories workflow on the last release. The new `openstentor-release` carries the renewed public
  key: users get it with their next update, before the old date, without doing anything.
- Renew the primary key the same way (`gpg --quick-set-expire "$FPR" 5y`) before its date.

## When the key must change

- **A planned change of subkey** (a new algorithm): `gpg --quick-add-key "$FPR" rsa4096 sign 2y`, export the
  secret subkeys to the secret as above, `set-setting.sh REPOSITORY_CONFIG_REVISION next`, run the workflow. The public key
  now holds both subkeys; the fingerprint, which is the primary one, does not change.
- **The secret leaked** (GitHub account compromised, secret shown in a log): revoke the subkey with the primary
  key (`gpg --edit-key "$FPR"`, `key 2`, `revkey`), export the public key, add a new subkey, replace the
  secret, `set-setting.sh REPOSITORY_CONFIG_REVISION next`, set the repository variable `RESIGN_OLD` to `yes` (`gh variable set RESIGN_OLD --body yes`) and run the workflow:
  the packages of the previous tree are signed again with the new key. Delete the variable afterwards. Tell the users on the site.
- **The primary key is lost or leaked**: create a new project key from scratch, `set-setting.sh
  REPOSITORY_KEY_FINGERPRINT <new>`, and publish the revocation certificate of the old one. Since the old key
  signs the update that carries the new one, do it while the old key still works if you can; otherwise the
  users repeat the two commands of the installation (they are idempotent).

## Size

The repositories keep two versions of each package for each processor: about 70 MB per release for the two
64-bit processors. The build fails above 900 MB (`MAX_REPOSITORY_MB`); `pages.yml` stops above 1 GB for the
whole site. To make room, lower `KEEP_VERSIONS` or leave out `armhf`, `riscv64` and `i386`.
