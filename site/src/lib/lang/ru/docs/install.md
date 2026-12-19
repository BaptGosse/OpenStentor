# Установка OpenStentor

**Это бета-версия (0.5.0).** Пакеты вышли, но на настоящей консоли подтверждено немногое, а файлы для Windows, macOS и BSD открывались только на тестовых машинах, без консоли. Не пользуйтесь ею впервые во время прямого эфира и сначала сохраните свои настройки. Проще всего подключить репозиторий rpm, deb или Arch, описанный ниже: тогда OpenStentor обновляется вместе с системой. Все файлы есть и на [странице выпусков](https://github.com/BaptGosse/OpenStentor/releases).

[Windows](#windows), [macOS](#macos), [FreeBSD](#freebsd), [OpenBSD, NetBSD и DragonFly](#openbsd-netbsd-and-dragonfly) или Linux, см. ниже. Что работает в каждой системе, описано в
[platforms.md](platforms.md).

## Имена файлов

Для каждой системы и каждого процессора в релизе есть свой файл. Форма имён не меняется, поэтому кнопку
загрузки можно подобрать по системе и процессору:

| Система | Процессор | Основной файл | Другие файлы |
|---------|-----------|---------------|--------------|
| Windows 10, 11 | x86-64 | `openstentor-<version>-windows-x86_64.msi` | `openstentor-<version>-windows-setup.exe`, любой процессор; `openstentor-<version>-windows-x86_64-portable.exe` и `openstentor-<version>-windows-x86_64.zip`, устанавливать не нужно |
| Windows 11 | ARM64 | `openstentor-<version>-windows-aarch64.msi` | тот же `-windows-setup.exe`; `-windows-aarch64-portable.exe` и `-windows-aarch64.zip` |
| Windows 10 | 32-разрядный x86 | `openstentor-<version>-windows-i686.msi` | тот же `-windows-setup.exe`; `-windows-i686-portable.exe` и `-windows-i686.zip` |
| Windows 10, 11 | все три | `openstentor-<version>-windows.msixbundle`, только после подписи | `openstentor-<version>-windows.appinstaller` рядом |
| macOS 12 и новее | Apple silicon и Intel | `openstentor-<version>-macos-universal.dmg` | |
| Linux, glibc 2.35 и новее | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`, `openstentor-<version>-1.fc44.x86_64.rpm`, `openstentor-<version>-1.el10.x86_64.rpm`, `openstentor-<version>-1.suse.x86_64.rpm`, `openstentor-<version>-linux-x86_64.tar.gz`, `openstentor-<version>-1-x86_64.pkg.tar.zst`, `OpenStentor-<version>-x86_64.flatpak`, `openstentor_<version>_amd64.snap`, `openstentor-<version>_1.x86_64.xbps`, `openstentor-<version>_1.x86_64-musl.xbps`, `openstentor-<version>-x86_64-1_bg.txz` |
| Linux, glibc 2.35 и новее | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`, `openstentor-<version>-1.fc44.aarch64.rpm`, `openstentor-<version>-1.el10.aarch64.rpm`, `openstentor-<version>-1.suse.aarch64.rpm`, `openstentor-<version>-linux-aarch64.tar.gz`, `openstentor-<version>-1-aarch64.pkg.tar.zst`, `OpenStentor-<version>-aarch64.flatpak`, `openstentor_<version>_arm64.snap`, `openstentor-<version>_1.aarch64.xbps`, `openstentor-<version>_1.aarch64-musl.xbps` |
| Linux, glibc 2.35 и новее | ARMv7 с аппаратной плавающей запятой | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux, glibc 2.35 и новее | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux, glibc 2.35 и новее | 32-разрядный x86 | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux, musl (Alpine 3.24 и новее) | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | `openstentor-<version>-r0.x86_64.apk`, `openstentor-openrc-<version>-r0.x86_64.apk` |
| Linux, musl (Alpine 3.24 и новее) | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | `openstentor-<version>-r0.aarch64.apk`, `openstentor-openrc-<version>-r0.aarch64.apk` |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | `-netbsd-` и `-dragonfly-` вместо `-openbsd-` |

В `<version>` нет начальной буквы `v`. В архивах для Linux лежит папка `usr`, которую нужно распаковать в корень:
`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`.

## Windows

OpenStentor собирается только для Windows 10 и 11: Rust требует Windows 10 начиная с версии 1.78, а программу никогда не пробовали
на более старых системах.

Есть три способа установки, с одинаковым видом и одинаковым результатом:

- **`.msi`** (рекомендуется): откройте его и следуйте указаниям мастера. Он спросит папку, нужно ли добавить ярлык в меню «Пуск» и
  на рабочий стол и команду `openstentor` в новые терминалы, а в конце предложит открыть OpenStentor. Он говорит на языке Windows:
  английский, французский, немецкий, испанский, итальянский, нидерландский, русский, китайский (упрощённый) и датский.
  Более старая версия, включая 0.1.0, заменяется, и в «Установленных приложениях» остаётся одна запись.
- **`-windows-setup.exe`**: один файл для трёх процессоров. Он выбирает нужный MSI, показывает те же страницы на тех же языках
  и устанавливает его. Удаляется он в «Установленных приложениях», как и MSI, который остаётся там единственной записью.
  Он примерно втрое больше, потому что содержит все три.

Ещё два файла не требуют установки, для флешки или компьютера, где нельзя устанавливать программы:

- **Переносная программа**, `openstentor-<version>-windows-<processor>-portable.exe`: один файл, если вам больше ничего не нужно. Откройте её там, где она лежит. Настройки, шоу, записи и кэш она хранит в папке `OpenStentor-data` рядом с собой и ничего не пишет в `%APPDATA%`, `%LOCALAPPDATA%` и в реестр. Удалённое попадает в папку `Trash` внутри неё, которую вы очищаете сами. Если писать туда нельзя (диск только для чтения, Program Files), она скажет об этом и будет использовать обычные папки. Если уже запущена другая копия OpenStentor, отвечает она, и переносная программа об этом говорит: сначала завершите другую. Вместе с Windows она запускаться не может, её уведомления приходят от имени Windows PowerShell, а Windows блокирует её, как и остальные файлы, потому что она не подписана (см. ниже).
- **`.zip`**: распакуйте его куда угодно и откройте `OpenStentor.exe`; в нём есть и программа для командной строки, `bin\openstentor.exe`. Он использует `%APPDATA%\openstentor`, как и MSI, если только рядом с `OpenStentor.exe` нет папки `OpenStentor-data`: создайте её, чтобы и он стал переносным, и программа для командной строки пойдёт за ней.

Тихая установка, для скриптов и для парка компьютеров:

```
msiexec /i openstentor-<version>-windows-x86_64.msi /qn
msiexec /i openstentor-<version>-windows-x86_64.msi /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER="D:\OpenStentor"
openstentor-<version>-windows-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktop,startmenu,path" /DIR="D:\OpenStentor"
msiexec /x openstentor-<version>-windows-x86_64.msi /qn
```

Удаление OpenStentor никогда не стирает ваши шоу, звуки и настройки: они остаются в `%APPDATA%\openstentor`,
и мастер говорит об этом, прежде чем что-либо удалить.

Файлы пока не подписаны: Windows покажет «Windows защитила ваш компьютер». Нажмите «Подробнее», затем
«Выполнить в любом случае».

**MSIX.** Формат `.msixbundle` нужен Microsoft Store и кнопке «Установить» в Windows 11. Его никому не
предлагают, пока он не подписан, потому что Windows отвергает пакет без подписи или с подписью неизвестного лица.
Когда появится сертификат (секреты `MSIX_CERTIFICATE` и `MSIX_CERTIFICATE_PASSWORD`, переменные `MSIX_IDENTITY_NAME`
и `MSIX_PUBLISHER`), пакет будет подписан и получит `.appinstaller`, который отдаёт сайт; двойной щелчок по нему
устанавливает пакет и поддерживает его в актуальном состоянии. В Store его подписывает Microsoft. Что меняется по сравнению с MSI:

| | MSI, setup, zip | MSIX |
|-|-----------------|------|
| Где живёт программа | `C:\Program Files\OpenStentor` | `C:\Program Files\WindowsApps`, только для чтения |
| Шоу, звуки, библиотека | `%APPDATA%\openstentor` | `Documents\openstentor`, чтобы удаление пакета их сохранило |
| Настройки и кэши | `%APPDATA%`, `%LOCALAPPDATA%` | те же папки, но личные для пакета и удаляются вместе с ним |
| Запуск при входе | ключ `Run` реестра | задача автозапуска пакета (Параметры, Приложения, Автозагрузка) |
| Команда `openstentor` | `PATH` | псевдоним выполнения, без изменения `PATH` |

При первом запуске MSIX копирует шоу и библиотеку из `%APPDATA%\openstentor` в `Documents\openstentor`
и оставляет оригиналы на месте. Оба формата можно установить рядом; оставьте один.

Для преобразования звуков нужен ffmpeg: `winget install Gyan.FFmpeg`.

## macOS

Откройте файл `.dmg` и перетащите OpenStentor в «Программы». Приложение пока не нотаризовано: в первый раз macOS
откажется его открыть. Зайдите в «Системные настройки», затем в «Конфиденциальность и безопасность» и выберите «Всё равно открыть».

Индикаторы уровня слушают звук USB консоли, поэтому macOS спросит доступ к микрофону. Ничего не записывается и не
отправляется. Если отказать, всё работает, кроме индикаторов. Для преобразования звуков нужен ffmpeg: `brew install ffmpeg`.

## FreeBSD

Возьмите `.pkg` своей версии, 14 или 15: пакет устанавливается только в ту версию, для которой он собран.

```
sudo pkg add ./openstentor-<version>-freebsd14-amd64.pkg
sudo pkg install libxkbcommon dejavu ffmpeg pipewire
```

Он создаёт группу `openstentor`. Чтобы подключиться к консоли, загрузите драйвер, войдите в группу и позвольте правилу отдать ей консоль. Подключённая консоль получает группу сама; скрипт нужен для консолей, которые были на месте при запуске машины:

```
sudo kldload hidraw
sudo sysrc -f /boot/loader.conf hidraw_load=YES
sudo pw groupmod openstentor -m "$USER"
sudo sysrc openstentor_hidraw_enable=YES
sudo service devd restart
sudo service openstentor_hidraw start
```

Войдите в систему заново, чтобы группа начала действовать. Если OpenStentor сообщает, что ему не разрешено открывать консоль, те же шаги описаны на его странице. Окну нужны шрифт, сеанс X11 или Wayland и `libxkbcommon`; для преобразования звуков нужен ffmpeg, для предпрослушивания нужен `pw-play`. Хранилище пэдов используется, когда вы его смонтируете, например командой `sudo mount -t msdosfs /dev/da0s1 /mnt`, или когда это делает ваш рабочий стол; OpenStentor никогда не монтирует и не форматирует диски. Проверено в виртуальной машине, без консоли: [platforms.md](platforms.md#freebsd).

## OpenBSD, NetBSD и DragonFly

Распакуйте архив в корень, и файлы окажутся в `/usr/local`: `sudo tar -xzf openstentor-<version>-openbsd-x86_64.tar.gz -C /`. Окну нужны шрифт, libxkbcommon и сеанс X11. Эти системы открывают интерфейс только с имитацией консоли (`openstentor --demo`): доступа к консоли у них нет, а причину объясняет [platforms.md](platforms.md#openbsd-netbsd-and-dragonfly). Проверено в виртуальной машине, без консоли.

## Linux

Цель: от загрузки до подключённой консоли за две минуты. Два шага:

1. установите пакет (короткий путь ниже);
2. подключите консоль и запустите OpenStentor.

Для AppImage и Flatpak нужен ещё и третий шаг, см. [Защита от зависаний](#freeze-protection).

Пакеты лежат на [странице релизов](https://github.com/BaptGosse/OpenStentor/releases). Для Fedora, Debian, Ubuntu и Arch
есть также [репозиторий](#repositories): добавьте его один раз, и система будет обновлять OpenStentor вместе со всем остальным.
Каждый файл указан в `SHA256SUMS` и снабжён аттестацией происхождения сборки:

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenStentor
```

## Репозитории

Для каждой системы нужны две команды, а потом `dnf upgrade`, `apt upgrade` или `pacman -Syu` поддерживают OpenStentor в
актуальном состоянии. Репозитории подписаны. Отпечаток ключа проекта указан ниже: сверьте его, прежде чем доверять ключу:

```
81F9713FF802032E525D7450016A27829811841F
```

Репозиторий общий для программ BaptGosse: [BaptGosse/linux-packages](https://github.com/BaptGosse/linux-packages). Пакет этой программы
называется `openstentor`. Файлы репозитория невелики: адрес и ключ лежат в пакете `baptgosse-release`, который
команды ниже устанавливают вместе с приложением, поэтому смена адреса или ключа дойдёт до вас с обычным
обновлением. Как всё это собирается и публикуется, описано в [repositories.md](repositories.md).

**Если вы добавили репозиторий OpenStentor для версии 0.2.0**, делать ничего не нужно: следующее обычное обновление переведёт
компьютер на этот. `dnf` ещё раз попросит принять ключ, тот же самый, потому что помнит ответ отдельно для каждого адреса.
В Debian и Arch пакет с адресом сохраняет своё имя, `openstentor-release`, как и раздел
`[openstentor]` в `pacman.conf`.

### Fedora, Nobara, Bazzite и другие системы на rpm (x86-64, ARM64)

```
sudo dnf config-manager addrepo --from-repofile=https://packages.baptgosse.eu/rpm/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

`dnf` при первом запуске покажет ключ и его отпечаток и предложит импортировать ключ: сверьте отпечаток с указанным выше.
В dnf 4 (Fedora 40 и старше) первая команда выглядит так:
`sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm/baptgosse.repo`.
В Silverblue, Kinoite и Bazzite:
`sudo curl -fsSLo /etc/yum.repos.d/baptgosse.repo https://packages.baptgosse.eu/rpm/baptgosse.repo && rpm-ostree install baptgosse-release openstentor`,
затем перезагрузитесь.

Проверить ключ, ничего не устанавливая:
`curl -fsSL https://packages.baptgosse.eu/rpm/baptgosse.asc | gpg --show-keys --fingerprint`.

Удаление: `sudo dnf remove openstentor baptgosse-release`. Ключ остаётся в базе rpm. Чтобы удалить и его, найдите его
командой `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` и передайте имя команде `sudo rpm -e`.

### Debian, Ubuntu, Mint, Pop!_OS (amd64, arm64, armhf, riscv64, i386)

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/baptgosse.gpg https://packages.baptgosse.eu/deb/baptgosse.gpg -o /etc/apt/sources.list.d/baptgosse.sources https://packages.baptgosse.eu/deb/baptgosse.sources
sudo apt update && sudo apt install baptgosse-release openstentor
```

Ключ используется только для этого репозитория (`Signed-By` в файле `.sources`), никогда через `apt-key`. Если `curl`
не установлен, поставьте его: `sudo apt install curl`. Проверка ключа: `gpg --show-keys --fingerprint /etc/apt/keyrings/baptgosse.gpg`.

Удаление: `sudo apt purge openstentor baptgosse-release`. Если `baptgosse-release` никогда не был установлен, выполните ещё
`sudo rm /etc/apt/sources.list.d/baptgosse.sources /etc/apt/keyrings/baptgosse.gpg`.

### Arch, Manjaro, EndeavourOS (x86-64, ARM64)

```
curl -fsSL https://packages.baptgosse.eu/arch/baptgosse.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://packages.baptgosse.eu/arch/baptgosse-release.pkg.tar.zst
printf '\n[baptgosse]\nInclude = /etc/pacman.d/baptgosse-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

Первая команда доверяет только ключу с указанным вами отпечатком: если скачанный ключ другой, она завершится ошибкой.
Пакет не может изменить `pacman.conf`, поэтому там лишь ссылка на `/etc/pacman.d/baptgosse-mirrorlist`, файл,
которым владеет и который обновляет `baptgosse-release`.

Удаление: `sudo pacman -Rns openstentor baptgosse-release`, затем удалите две строки `[baptgosse]` в
`/etc/pacman.conf` и выполните `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`.

### openSUSE Leap 16.0, Tumbleweed (x86-64, ARM64)

```
sudo zypper addrepo https://packages.baptgosse.eu/rpm-suse/baptgosse.repo
sudo zypper install baptgosse-release openstentor
```

В первый раз `zypper` показывает ключ с отпечатком и спрашивает, доверять ли ему: сравните отпечаток с указанным выше.
Проверить ключ, ничего не устанавливая: `curl -fsSL https://packages.baptgosse.eu/rpm-suse/baptgosse.asc | gpg --show-keys --fingerprint`.

Удалить: `sudo zypper remove openstentor baptgosse-release`.

### AlmaLinux, Rocky Linux, CentOS Stream, RHEL 10 (x86-64, ARM64)

```
sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm-el10/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

Если `dnf` не знает команды `config-manager`, сначала выполните `sudo dnf install dnf-plugins-core`. Затем `dnf` предложит импортировать
ключ: сравните его отпечаток с указанным выше. ffmpeg, который преобразует звуки, берётся из EPEL: `sudo dnf install epel-release`
перед второй командой. Проверить ключ, ничего не устанавливая: `curl -fsSL https://packages.baptgosse.eu/rpm-el10/baptgosse.asc | gpg --show-keys --fingerprint`.

Удалить: `sudo dnf remove openstentor baptgosse-release`.

### Другие дистрибутивы

AppImage, архивы, Nix и Flatpak: см. следующие разделы.

## Ваш дистрибутив

Один пакет обслуживает целое семейство: Ubuntu, Zorin OS и Pop!_OS берут один и тот же deb, AlmaLinux и Rocky Linux один и тот же rpm. [Страница загрузок](https://openstentor.baptgosse.eu/downloads/) находит ваш дистрибутив по названию и даёт файл и команду его семейства; эта таблица содержит тот же список. «Основан на» это самая старая база, на которую ставится файл: deb требует glibc 2.35 (Debian 12, Ubuntu 22.04), rpm для Fedora собран на Fedora 44, для RHEL на RHEL 10, для openSUSE на Leap 16.0. Более старая база не может установить файл, а AppImage требует ту же glibc: возьмите Flatpak, с его ограничениями, или соберите из исходников.

<!-- distributions -->
| Дистрибутив | Пакет | Установить файл | Основан на |
|--------------|---------|------------------|----------|
| Debian | Debian | `sudo apt install ./<file>` | Debian 12+ |
| Ubuntu | Debian | `sudo apt install ./<file>` | Ubuntu 22.04+ |
| Linux Mint | Debian | `sudo apt install ./<file>` | Linux Mint 21+ |
| Zorin OS | Debian | `sudo apt install ./<file>` | Zorin OS 17+ |
| Pop!_OS | Debian | `sudo apt install ./<file>` | Ubuntu 22.04+ |
| elementary OS | Debian | `sudo apt install ./<file>` | elementary OS 7+ |
| KDE neon | Debian | `sudo apt install ./<file>` |  |
| MX Linux | Debian | `sudo apt install ./<file>` | MX Linux 23+ |
| Kali Linux | Debian | `sudo apt install ./<file>` |  |
| Raspberry Pi OS | Debian | `sudo apt install ./<file>` | Raspberry Pi OS 12 (Bookworm)+ |
| Deepin | Debian | `sudo apt install ./<file>` | Deepin 23+ |
| Fedora | Fedora | `sudo dnf install ./<file>` | Fedora 44+ |
| Nobara | Fedora | `sudo dnf install ./<file>` | Fedora 44+ |
| Ultramarine | Fedora | `sudo dnf install ./<file>` | Fedora 44+ |
| Bazzite | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Fedora Silverblue | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Fedora Kinoite | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Bluefin | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Aurora | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| AlmaLinux | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| Rocky Linux | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| RHEL | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| CentOS Stream | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| openSUSE Tumbleweed | openSUSE | `sudo zypper install --allow-unsigned-rpm ./<file>` |  |
| openSUSE Leap | openSUSE | `sudo zypper install --allow-unsigned-rpm ./<file>` | openSUSE Leap 16.0+ |
| openSUSE MicroOS | openSUSE | `sudo transactional-update pkg install --allow-unsigned-rpm ./<file>` |  |
| Arch Linux | Arch | `sudo pacman -U ./<file>` |  |
| Manjaro | Arch | `sudo pacman -U ./<file>` |  |
| EndeavourOS | Arch | `sudo pacman -U ./<file>` |  |
| CachyOS | Arch | `sudo pacman -U ./<file>` |  |
| Garuda Linux | Arch | `sudo pacman -U ./<file>` |  |
| SteamOS | AppImage | `chmod +x ./<file>.AppImage && ./<file>.AppImage` |  |
| Alpine Linux | Alpine | `sudo apk add --allow-untrusted ./<file>` | Alpine 3.24+ |
| postmarketOS | Alpine | `sudo apk add --allow-untrusted ./<file>` | Alpine 3.24+ |
| NixOS | Nix | `nix run github:BaptGosse/OpenStentor` |  |
| Void Linux | Void | `xbps-rindex -a ./<file>.xbps && sudo xbps-install --repository=. openstentor` |  |
| Gentoo | AppImage, overlay | `chmod +x ./<file>.AppImage && ./<file>.AppImage` |  |
| Slackware | Slackware | `sudo upgradepkg --install-new ./<file>` | Slackware -current+ |
<!-- /distributions -->

В Bazzite, Silverblue, Kinoite, Bluefin и Aurora команда накладывает пакет через `rpm-ostree`: чтобы им пользоваться, перезагрузитесь. В openSUSE MicroOS, Aeon и Kalpa файл попадает в следующий снимок, и систему нужно перезагрузить. В SteamOS системные папки доступны только для чтения, а обновление SteamOS стирает всё, что туда положили: используйте AppImage из домашней папки. Правило udev и защита от зависания требуют системы, и там их не пробовали.

Проверено в контейнере, без пульта: openSUSE Leap и Tumbleweed (zypper), AlmaLinux, Rocky Linux и CentOS Stream (dnf), Alpine (apk), NixOS (виртуальная машина) и Flatpak (его собственная песочница). Каждая проверка устанавливает файл, запускает `openstentor --version`, открывает каждую страницу с имитацией пульта без видеокарты, обновляет с предыдущей версии, если у неё такой же файл, и удаляет его. Не проверено: сам RHEL, postmarketOS, openSUSE MicroOS, SteamOS и системы, которые берут пакет другой.

### openSUSE (Tumbleweed, Leap, MicroOS)

rpm `openstentor-<version>-1.suse.<processor>.rpm` собран на Leap 16.0 и ставится и на Tumbleweed. `sudo zypper install --allow-unsigned-rpm ./<file>` устанавливает его вместе с нужным: `pipewire-tools`, `udisks2`, `xdg-utils`, диалог выбора файлов (`zenity` или `kdialog`) и `ffmpeg` (`ffmpeg-7` из репозиториев системы или из Packman). Параметр нужен, потому что пакет пока не подписан. Чтобы обновиться, установите следующий файл так же: сторож не перезапускается. Удаление: `sudo zypper remove openstentor`. В MicroOS: `sudo transactional-update pkg install --allow-unsigned-rpm ./<file>`, затем перезагрузка (не проверено).

### RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream

rpm `openstentor-<version>-1.el10.<processor>.rpm` собран на AlmaLinux 10 с библиотеками RHEL 10. В RHEL нет ffmpeg, который преобразует звуки: он берётся из EPEL (`sudo dnf install epel-release`, затем `sudo dnf install ffmpeg-free`) или из RPM Fusion, поэтому пакет его только рекомендует, и без него работает всё, кроме преобразования звуков и записей. Установка: `sudo dnf install ./<file>`; удаление: `sudo dnf remove openstentor`. RHEL 9 и старше (glibc 2.34) не могут запустить файл: возьмите Flatpak или соберите из исходников. Сам RHEL не проверялся: он требует подписки, а файл собран из тех же исходников и с теми же библиотеками, что и файл для AlmaLinux.

### Alpine и postmarketOS

Два пакета apk на процессор, сделанные из архива musl без повторной компиляции: `openstentor` и `openstentor-openrc`, служба защиты от зависания, которая ставится вместе с OpenRC. Пока нет подписанного репозитория: `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk`. Они приносят `ffmpeg`, `pipewire-tools`, `udisks2`, `xdg-utils` и `zenity`. Запустите сторожа командой `sudo rc-update add openstentor-guard default && sudo rc-service openstentor-guard start`: для каждого подключённого пульта работает свой сторож, а остановка службы оставляет их работать, пока пульт не отключат. Правило udev даёт пользователю за экраном доступ к пульту с udev (eudev) и elogind; с одним mdev открыть его может только root. Удаление: `sudo apk del openstentor-openrc openstentor`. postmarketOS берёт те же пакеты; не проверялось, проверка идёт в Alpine.

### Void, Gentoo, Slackware, Snap

**Void Linux.** `openstentor-<version>_1.<processor>.xbps` (`x86_64` или `aarch64`, и `-musl` для варианта с musl), сделан из архива с той же libc: `xbps-rindex -a ./openstentor-<version>_1.x86_64.xbps && sudo xbps-install --repository=. openstentor`. Он приносит `ffmpeg`, `pipewire`, `udisks2`, `xdg-utils` и `zenity`, а также службу runit для сторожа: `sudo ln -s /etc/sv/openstentor-guard /var/service/`. `packaging/linux/void/srcpkgs/openstentor/template` это шаблон для void-packages, пока не собранный. Пакеты xbps проверены в контейнере, без пульта.

**Gentoo.** Оверлей это папка `packaging/gentoo`: `media-sound/openstentor` собирается из исходников с готовыми крейтами (Rust 1.92), `media-sound/openstentor-bin` берёт архив версии. Положите папку туда, где Portage читает оверлеи, сделайте `Manifest` командой `pkgdev manifest` после публикации версии, затем `sudo emerge media-sound/openstentor-bin`. С OpenRC запустите сторожа командой `rc-update add openstentor-guard default`. Не проверено: нужно дерево Portage.

**Slackware.** `openstentor-<version>-x86_64-1_bg.txz`, сделан скриптом `packaging/slackware/openstentor.SlackBuild` из архива glibc. Он для Slackware -current: программе нужна glibc 2.35, а в Slackware 15.0 версия 2.33. `sudo upgradepkg --install-new ./<file>`, затем запустите `/etc/rc.d/rc.openstentor-guard` из `rc.local`. Проверены только установка, обновление и удаление, в базовом образе без рабочего стола, и программу там не запускали.

**Snap.** `snap/snapcraft.yaml` собирает `openstentor_<version>_<arch>.snap`: `sudo snap install --dangerous ./<file>`, затем вручную подключите `sudo snap connect openstentor:raw-usb`, иначе пульт останется недоступным. Сторож и хранилище пульта в snap не работают. Для публикации в Snap Store нужна учётная запись, это остаётся за сопровождающим.

**GNU Guix и Solus** без пакета: оба собирают из исходников в своём репозитории, со своим Rust, а AppImage, Flatpak и архив там уже работают.

## Короткий путь для каждого дистрибутива

Таблица относится к одному скачанному вами файлу: он сам не обновляется. Если для вашей системы есть репозиторий, лучше воспользуйтесь им, см. выше.

| Дистрибутив | Команда |
|-------------|---------|
| Fedora, Nobara, Bazzite (RPM) | `sudo dnf install ./openstentor-<version>-1.fc44.x86_64.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./openstentor-<version>-1.fc44.x86_64.rpm`, затем перезагрузка |
| openSUSE Tumbleweed, Leap | `sudo zypper install --allow-unsigned-rpm ./openstentor-<version>-1.suse.x86_64.rpm` |
| AlmaLinux, Rocky Linux, RHEL, CentOS Stream 10 | `sudo dnf install ./openstentor-<version>-1.el10.x86_64.rpm` |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb` (`arm64` на ARM) |
| Arch, Manjaro, EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst` (`aarch64` на ARM) |
| NixOS | см. [Nix](#nix) |
| Любой другой дистрибутив | AppImage: `chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine, postmarketOS | `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk` |
| Неизменяемые системы или только песочница | Flatpak, с ограничениями: см. [Flatpak](#flatpak) |

RPM и deb сами подтягивают нужные для работы программы. Для AppImage, Flatpak и Nix
(вне NixOS) перечисленные ниже программы должны быть установлены в основной системе.

Приложение говорит на девяти языках. Для китайского в системе нужен шрифт с китайскими иероглифами: в большинстве систем он уже есть, а пакеты только предлагают его. Без такого шрифта китайские знаки могут выглядеть пустыми квадратами: установите его, например Noto Sans CJK.

## Переход с версии под прежним названием

До первой публичной версии приложение называлось OpenCaster. <!-- FORMER name -->

1. Установите OpenStentor. Его пакеты rpm, deb и Arch сами удаляют пакет с прежним названием; в Windows новый `.msi`
   заменяет старый. В macOS старое приложение перетащите в корзину.
2. Если старая версия была установлена вручную, один раз выполните `packaging/linux/remove-former.sh` из дерева исходного кода:
   сначала с `sudo` для общесистемных файлов, затем без него для файлов в вашей домашней папке. Скрипт покажет
   список и спросит подтверждение. Обе версии можно держать установленными одновременно: два сторожа, читающие одну консоль, не мешают друг другу.
3. Отключите консоль и подключите её снова, если она вам сейчас не нужна: на этом старый сторож завершится. Не останавливайте
   его, пока консоль подключена.

При первом запуске OpenStentor копирует шоу, настройки и состояние старой версии, а оригиналы оставляет на месте.
Он открывает шоу, панели и голосовые пресеты, сохранённые старой версией. Параметр ядра, заданный прежним помощником,
продолжает работать: `openstentor-protect` его узнаёт. Два пункта не переносятся: «Запускать при входе», его нужно снова включить в
настройках, и источники микрофона, созданные на странице «Компьютер»: они продолжают работать, но больше не показываются в списке
(файлы `60-*.conf` в `~/.config/pipewire/pipewire.conf.d`, их нужно удалить вручную).

## Программы, нужные для работы

OpenStentor вызывает эти программы; нативные пакеты от них зависят.

| Программа | Пакет (Fedora / Debian / Arch) | Для чего |
|-----------|--------------------------------|----------|
| `ffmpeg` | ffmpeg-free или ffmpeg / ffmpeg / ffmpeg | преобразование записей и звуков для пэдов |
| `pw-dump`, `pw-record`, `pw-play` | pipewire-utils / pipewire-bin / pipewire | звуковые устройства консоли и индикаторы уровня |
| `udisksctl` | udisks2 / udisks2 / udisks2 | подключение хранилища консоли |
| `zenity` или `kdialog` | zenity или kdialog | диалоги выбора файлов |
| `xdg-open` | xdg-utils | открытие ссылок и папок |

## Доступ к консоли (udev)

Пакеты устанавливают `70-openstentor.rules`: это правило помечает узел `hidraw` консоли как `uaccess`, и вошедший в систему
пользователь может открыть его без прав root. Пакет применяет правило сразу, в том числе для уже подключённой
консоли. Для AppImage и Flatpak установите его один раз вручную:

```
sudo install -Dm644 70-openstentor.rules /etc/udev/rules.d/70-openstentor.rules
sudo udevadm control --reload-rules
```

(файл лежит в `packaging/linux/` исходного кода, а во Flatpak в `share/openstentor/udev/`).

## Защита от зависаний

Когда программа однажды поговорила с консолью, консоль сообщает компьютеру о каждом изменении и ждёт,
пока сообщение будет прочитано. Если её интерфейс управления больше никто не читает, она ждёт бесконечно: фейдеры и
кнопки перестают отвечать, пока консоль не перезапустят. Кто-то должен всё время читать.

### Сторож

Пакеты устанавливают его сами, ничего настраивать не нужно: ни команд, ни перезагрузки, ни параметров загрузки.

1. `openstentor-guard` — маленькая программа, которая делает одно: читает интерфейс управления одной
   консоли и выбрасывает всё прочитанное. Она никогда ничего туда не пишет.
2. Правило udev запускает её как службу, как только подключена консоль RØDE, какой бы ни была её модель и режим USB:
   `openstentor-guard@hidraw12.service`, по одной на каждую консоль.
3. Linux даёт каждой программе собственную копию того, что отправляет консоль, поэтому сторож ничего не отбирает
   у OpenStentor. Между двумя сообщениями он спит и обходится без таймера.
4. Он работает без каких-либо прав root: без сети, с одним устройством, только для чтения.
5. Прежде чем открыть консоль, OpenStentor проверяет, что именно эту консоль слушает сторож или что её слушает
   ядро (см. ниже). Если нет, он её не открывает и говорит, что делать.
6. Сторож завершается, когда консоль отключают, и не раньше: обновление его не перезапускает, а удаление пакета не
   останавливает.

На чём это держится, шаг за шагом: [docs/architecture/freeze-guard.md](architecture/freeze-guard.md).

Проверка:

```
openstentor info                                  # Protection:  active (the guard is listening to the console)
systemctl list-units 'openstentor-guard@*'        # по строке на каждую консоль, active (running)
```

Чтобы удалить сторожа, удалите пакет, затем один раз отключите консоль. Чтобы оставить пакет без сторожа, выполните
`sudo systemctl mask openstentor-guard@.service`, затем отключите консоль и подключите её снова. Не останавливайте
службу, пока консоль подключена: если с консолью уже говорила какая-то программа, она зависнет при
следующем изменении.

| Откуда установлено | Сторож |
|--------------------|--------|
| rpm, deb, Arch | да, в том числе для уже подключённой консоли |
| модуль NixOS | да (`freezeProtection`) |
| архив `openstentor-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf openstentor-*-linux-*.tar.gz -C /`, затем `sudo /usr/libexec/openstentor/openstentor-guard-reload` |
| исходный код | `just install`, а для удаления `just uninstall` |
| apk (Alpine, postmarketOS) | с OpenRC: `rc-update add openstentor-guard default` (см. выше) |
| AppImage, Flatpak | нет: они не могут установить службу. Установите рядом архив, указанный выше, или задайте параметр ядра |

### Без systemd

udev не умеет запускать долгоживущую программу, поэтому сторожа должен запускать ваш менеджер служб. Проще всего
воспользоваться параметром ядра, описанным ниже. Или возьмите сторожа из архива и запустите этот скрипт как службу,
которая стартует заново после завершения, например как `/etc/sv/openstentor-guard/run` в runit или с
`supervisor=supervise-daemon` и `respawn_delay=2` в OpenRC:

```sh
#!/bin/sh
# Следит за первой найденной консолью RØDE.
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/openstentor/openstentor-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenStentor узнаёт такого сторожа так же, как и первого. В этих системах пока никто не проверял.

### Параметр ядра

Ядро может читать консоль само. Для этого нужны параметр загрузки и перезагрузка. Для Pro II:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

для Duo:

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

а для обеих консолей на одном компьютере, которые делят между собой места, по два режима USB на каждую:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400
```

Параметр заменяет прежний целиком: никогда не используйте строку одной модели на компьютере, где есть обе. Сторож
покрывает все режимы всех консолей.

Ядро принимает **всего четыре записи**, на все устройства вместе. Остальные оно игнорирует, а там, где `usbhid` — это
модуль (Debian, Ubuntu), более длинный список мешает загрузке драйвера: клавиатуры и мыши USB перестают
работать, со сторожем или без него. В более ранних версиях этой страницы было от семи до четырнадцати записей: если вы
их копировали, запустите помощника ниже до перезагрузки. OpenStentor предупреждает о таком списке. Второй `usbhid.quirks` затирает первый: оставьте один.

Четыре идентификатора относятся к обычным режимам USB этой модели. Второй порт USB, который не принимает команд, и
режим обновления прошивки в список не входят.

**Ни один пакет не меняет параметры загрузки.** Это делаете вы, при подключённой консоли и с помощником, который сначала
показывает свой план:

```
sudo /usr/libexec/openstentor/openstentor-protect            # показать план, ничего не менять
sudo /usr/libexec/openstentor/openstentor-protect apply      # показать план, спросить, применить
sudo /usr/libexec/openstentor/openstentor-protect undo       # убрать только наши записи
```

Он сохраняет записи ваших других устройств и отдаёт консоли оставшиеся места, а её текущий идентификатор USB ставит
первым. Pro II и Duo делят эти места, даже когда одна из консолей отключена. Если уже есть четыре записи других устройств, для консоли места нет, и помощник об этом скажет: пользуйтесь сторожем.

Он распознаёт rpm-ostree, grubby, GRUB (`/etc/default/grub`) и systemd-boot (`/etc/kernel/cmdline`),
ничего не делает, если параметр уже применён, никогда не удаляет файлы (у изменённых файлов остаётся копия `.openstentor.bak`)
и спрашивает перед действием (`--yes` отключает вопрос, `--method` задаёт способ вместо автоопределения, `--console
pro-ii` или `--console duo`, когда консоль не подключена). После этого перезагрузитесь: ядро читает
параметр только при запуске, и раньше он не применится. `openstentor info` сообщает, действует ли
защита, и предупреждает, если после следующей перезагрузки она пропадёт. Скрипт есть и в дереве исходного кода
(`packaging/linux/openstentor-protect`), для AppImage, Flatpak и установки вручную.

Параметр и сторож можно использовать вместе. Если у вас есть сторож, параметр можно убрать командой
`undo`.

## Nix

```
nix run github:BaptGosse/OpenStentor          # попробовать
nix develop github:BaptGosse/OpenStentor      # среда разработки
```

В NixOS добавьте flake как входной параметр и включите модуль. Он устанавливает пакет, правила udev и
сторожа от зависаний (отключается через `freezeProtection = false`). `kernelParameter = true` добавляет параметр
ядра: для Pro II, для Duo с `console = "duo"` или для обеих с `console = "both"`; записи других устройств тогда указываются в
`otherQuirks`, а не во втором `usbhid.quirks`:

```nix
{
  imports = [ openstentor.nixosModules.default ];
  programs.openstentor.enable = true;
}
```

Flake зафиксирован: `flake.lock` задаёт версию nixpkgs. Workflow Builds собирает его на x86-64 и ARM64, запускает, открывает каждую страницу, ставит и удаляет через профиль и запускает виртуальную машину NixOS с включённым модулем, где ищет программу, правило udev и юнит сторожа.

## Flatpak

Пакет `OpenStentor-<version>-<processor>.flatpak` есть в каждой версии: `flatpak install --user ./OpenStentor-<version>-x86_64.flatpak` (среда выполнения берётся из Flathub). Он собирается без сети из `Cargo.lock` по манифесту `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`. Отправка в Flathub остаётся за сопровождающим: `packaging/linux/flatpak/flathub-manifest.sh` делает манифест с архивом исходников версии и список крейтов, который нужно передать.

Что получает песочница, и ничего больше: `--device=all` (единственный путь к `/dev/hidraw*`, он открывает все устройства), окно (Wayland или X11 и видеокарта), сокет PipeWire, представления только для чтения `/run/openstentor-guard` и `/sys/module/usbhid`, а также службы уведомлений и области уведомлений. У неё нет доступа к вашим файлам, к USB-дискам и к системной шине: `flatpak override --user --filesystem=<folder>` даёт ей папку.

Что внутри не работает: песочница не может установить ни правило udev, ни защиту от зависания (сделайте оба на хосте, см. выше, затем перезапустите Flatpak), а в среде выполнения нет `pw-dump`, `pw-record`, `pw-play`, `udisksctl`, `ffmpeg`, `zenity` и `kdialog`. Аудиоустройства пульта, запись и воспроизведение, передача с SD-карты и из памяти падов, преобразование звуков и диалоги выбора файлов недоступны. По возможности выбирайте родной пакет или AppImage. Пакет проверен в песочнице Flatpak, без пульта.

## Сборка из исходного кода

Rust 1.92 или новее, а также файлы разработки fontconfig и xkbcommon:

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # необязательно, раскладывает файлы
```

Профиль release использует fat LTO, один codegen unit и вырезает символы: компоновка
занимает от нескольких минут до получаса и требует около 7 ГБ свободной памяти. Для быстрых локальных сборок используйте
`cargo build -p openstentor`.

## Обновление

Пакет из одного из наших репозиториев обновляется вместе с системой. С Nix обновите flake (`nix flake update`) и пересоберите систему. Файл, установленный вручную (rpm, deb, Flatpak, AppImage, архив, установщик для Windows или macOS), так не обновляется: поставьте следующую версию поверх старой. Ваши шоу и настройки сохранятся.

OpenStentor может сообщить, что вышла новая версия. В разделе «Настройки», «О программе» кнопка **Проверить наличие новой версии** спрашивает один раз и отвечает одной фразой: у вас последняя версия, вышла новая версия или почему проверить не удалось. Переключатель **Проверять раз в сутки** выключен, пока вы его не включите. Проверка состоит из одного обычного запроса к `openstentor.baptgosse.eu` за файлом в несколько байт, где названа последняя версия (`https://openstentor.baptgosse.eu/version.json`). В запросе есть только имя `OpenStentor` и больше ничего: ни версии, ни системы, ни идентификатора. Ничего не скачивается и не устанавливается.

Когда переключатель включён, приложение проверяет не чаще раза в сутки, через минуту или позже после запуска, никогда во время записи, и говорит что-то только тогда, когда есть новая версия: одна ненавязчивая строка, один раз для каждой версии, которую скрывает «Не сейчас». Если OpenStentor установлен из одного из наших репозиториев (dnf, zypper, apt или pacman), в строке сказано, что новую версию доставит менеджер пакетов; иначе, в том числе с Nix, она открывает страницу загрузки. Без окна `openstentor check-update` (или `openstentor --check-update`) выводит результат и завершается кодом 0, есть новая версия или нет, и ошибкой только тогда, когда проверить не удалось. У Flatpak нет доступа к сети, поэтому проверить он не может: последняя версия указана на странице загрузки.

## Удаление

Воспользуйтесь менеджером пакетов (`dnf remove openstentor`, `apt remove openstentor`, `pacman -R openstentor`, `zypper remove openstentor`, `apk del openstentor-openrc openstentor`, `pkg delete openstentor` во FreeBSD). У архивов остальных BSD нет программы удаления: удалите файлы, которые перечисляет `tar -tzf`.
Сторож подключённой консоли работает, пока вы не отключите консоль, чтобы она
не зависла. Если вы задавали параметр ядра, выполните `openstentor-protect undo` до удаления пакета или
после него из дерева исходного кода. Настройки и шоу остаются в `~/.config/openstentor` и
`~/.local/share/openstentor`; при желании удалите их вручную.
