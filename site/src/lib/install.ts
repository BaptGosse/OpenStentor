import type { Release } from './server/releases.ts';

export interface InstallOption {
	system: string;
	/** Set when the commands build the source because there is no package yet. */
	fromSource: boolean;
	commands: string;
}

const BUILD = `git clone REPOSITORY.git
cd OpenCaster
cargo build --release --locked -p opencaster
sudo install -m 755 target/release/opencaster /usr/local/bin/
sudo install -m 644 packaging/linux/70-opencaster.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger`;

const SYSTEMS = [
	{ system: 'Fedora', tools: 'sudo dnf install git cargo rust fontconfig-devel libxkbcommon-devel', asset: /x86_64\.rpm$/, install: (url: string) => `sudo dnf install ${url}` },
	{
		system: 'Debian and Ubuntu',
		tools: 'sudo apt install git cargo libfontconfig1-dev libxkbcommon-dev',
		asset: /amd64\.deb$/,
		install: (url: string, name: string) => `curl -LO ${url}\nsudo apt install ./${name}`
	},
	{ system: 'Arch', tools: 'sudo pacman -S --needed git rust fontconfig libxkbcommon', asset: null, install: null },
	{
		system: 'Other distributions',
		tools: '# Install Rust 1.92 or later and the fontconfig and xkbcommon development files first',
		asset: /x86_64\.AppImage$/,
		install: (url: string, name: string) => `curl -LO ${url}\nchmod +x ${name}\n./${name}`
	}
];

/** A package when the latest release has one for the system, the source otherwise. */
export function installOptions(release: Release | null, repositoryUrl: string): InstallOption[] {
	return SYSTEMS.map(({ system, tools, asset, install }) => {
		const found = asset && release?.assets.find((a) => asset.test(a.name));
		if (found && install) return { system, fromSource: false, commands: install(found.url, found.name) };
		return { system, fromSource: true, commands: `${tools}\n${BUILD.replace('REPOSITORY', repositoryUrl)}` };
	});
}

const LIBRARIES: Record<string, string> = {
	Fedora: 'sudo dnf install cargo fontconfig-devel libxkbcommon-devel',
	'Debian and Ubuntu': 'sudo apt install cargo libfontconfig1-dev libxkbcommon-dev',
	Arch: 'sudo pacman -S --needed rust fontconfig libxkbcommon'
};

/** The shortest way to run the application, for the home page. */
export function quickInstall(release: Release | null, repositoryUrl: string): InstallOption[] {
	return installOptions(release, repositoryUrl)
		.filter((option) => !option.fromSource || LIBRARIES[option.system])
		.map((option) =>
			option.fromSource
				? { ...option, commands: `${LIBRARIES[option.system]}\ncargo install --locked --git ${repositoryUrl} opencaster` }
				: option
		);
}
