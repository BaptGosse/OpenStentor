//! Starts and stops everything that serves the automation interface, according to the
//! preferences.

use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::Arc;

use super::broadcast::Watch;
use super::dispatch::Api;
use super::midi::MidiService;
use super::obs_show::Show;
use super::osc::{OscConfig, OscServer};
use super::remote::{Pairing, RemoteServer};
use super::roster::Roster;
use super::socket::{Listener, SocketServer};
use super::token;
use super::ws::{Policy, WebSocketServer};
use crate::prefs::Preferences;

pub struct Service {
    api: Arc<Api>,
    socket: Option<SocketServer>,
    websocket: Option<WebSocketServer>,
    osc: Option<OscServer>,
    remote: Option<RemoteServer>,
    pairing: Arc<Pairing>,
    lan: crate::lan::Lan,
    midi: Option<MidiService>,
    show: Show,
    watch: Watch,
    applied: Bridges,
    /// Things that could not be started, in words for the user.
    pub warnings: Vec<String>,
}

/// The preferences that decide which bridges run; a change of any of them restarts that bridge.
#[derive(Clone, Debug, PartialEq)]
struct Bridges {
    listen: String,
    websocket: Option<(u16, Vec<String>)>,
    osc: Option<(u16, String)>,
    remote: Option<u16>,
    midi: Option<Vec<super::midi::Binding>>,
}

impl Bridges {
    fn of(prefs: &Preferences) -> Bridges {
        Bridges {
            listen: prefs.bridge_listen.trim().to_string(),
            websocket: prefs
                .websocket_enabled
                .then(|| (prefs.websocket_port, prefs.websocket_origins.clone())),
            osc: prefs.osc_enabled.then(|| (prefs.osc_port, prefs.osc_feedback.trim().to_string())),
            remote: prefs.remote_enabled.then_some(prefs.remote_port),
            midi: (prefs.midi_enabled && !prefs.midi_bindings.is_empty())
                .then(|| prefs.midi_bindings.clone()),
        }
    }
}

fn listen_address(listen: &str) -> Result<IpAddr, String> {
    listen.trim().parse().map_err(|_| {
        format!("\"{listen}\" is not an IP address; the network bridges stay off. Use 127.0.0.1 for this computer only")
    })
}

fn start_websocket(
    ip: IpAddr,
    port: u16,
    origins: &[String],
    api: &Arc<Api>,
    token_path: &std::path::Path,
) -> Result<WebSocketServer, String> {
    let secret =
        token::load_or_create(token_path).map_err(|e| format!("cannot prepare the WebSocket token: {e}"))?;
    let policy = Policy { token: secret, origins: origins.to_vec() };
    WebSocketServer::start(SocketAddr::new(ip, port), api.clone(), policy)
        .map_err(|e| format!("cannot open the WebSocket port {port}: {e}"))
}

/// The remote page listens on every address of this computer: the phone is another device.
fn start_remote(port: u16, api: &Arc<Api>, pairing: &Arc<Pairing>) -> Result<RemoteServer, String> {
    let addr = SocketAddr::new(IpAddr::from([0, 0, 0, 0]), port);
    RemoteServer::start(addr, api.clone(), pairing.clone())
        .map_err(|e| format!("cannot open the remote control port {port}: {e}"))
}

fn start_osc(
    ip: IpAddr,
    port: u16,
    feedback: &str,
    api: &Arc<Api>,
    warnings: &mut Vec<String>,
) -> Option<OscServer> {
    let feedback = match feedback.trim() {
        "" => None,
        target => match target.to_socket_addrs().ok().and_then(|mut a| a.next()) {
            Some(addr) => Some(addr),
            None => {
                warnings.push(format!("the OSC feedback address \"{target}\" is not valid"));
                None
            }
        },
    };
    let config = OscConfig { listen: SocketAddr::new(ip, port), feedback };
    match OscServer::start(config, api.clone()) {
        Ok(server) => Some(server),
        Err(e) => {
            warnings.push(format!("cannot open the OSC port {port}: {e}"));
            None
        }
    }
}

impl Service {
    /// Serves the interface on `socket` (when given) and on the bridges the preferences turn on.
    pub fn start(
        prefs: &Preferences,
        roster: Arc<Roster>,
        shows_dir: PathBuf,
        show_window: impl Fn() + Send + Sync + 'static,
        socket: Option<(Listener, PathBuf)>,
    ) -> Service {
        let api = Api::new(roster, shows_dir, show_window);
        let socket = socket.map(|(listener, path)| SocketServer::start(listener, path, api.clone()));
        let show = Show::new(api.clone());
        let watch = Watch::start(api.roster().feed().clone());
        crate::compositions::run::runner().bind(api.clone(), api.roster().feed().clone());
        let mut service = Service {
            api,
            socket,
            websocket: None,
            osc: None,
            remote: None,
            pairing: Arc::new(Pairing::load(super::remote::devices_path())),
            lan: crate::lan::Lan::new(crate::lan::access::secrets_path()),
            midi: None,
            show,
            watch,
            applied: Bridges::of(&Preferences {
                websocket_enabled: false,
                osc_enabled: false,
                remote_enabled: false,
                midi_enabled: false,
                ..prefs.clone()
            }),
            warnings: Vec::new(),
        };
        service.reconfigure(prefs);
        service
    }

    /// Starts, stops or restarts the WebSocket, OSC and MIDI bridges so that they match `prefs`;
    /// the ones whose settings did not change keep running. Refills [`Service::warnings`].
    pub fn reconfigure(&mut self, prefs: &Preferences) {
        self.reconfigure_with(prefs, &token::path());
    }

    pub fn reconfigure_with(&mut self, prefs: &Preferences, token_path: &std::path::Path) {
        super::obs::global().configure(&prefs.obs_address);
        self.show.apply(prefs);
        let wanted = Bridges::of(prefs);
        let mut warnings = Vec::new();
        let listen_changed = wanted.listen != self.applied.listen;
        let ip = if wanted.websocket.is_some() || wanted.osc.is_some() {
            match listen_address(&prefs.bridge_listen) {
                Ok(ip) => Some(ip),
                Err(why) => {
                    warnings.push(why);
                    None
                }
            }
        } else {
            None
        };

        if wanted.websocket != self.applied.websocket
            || (listen_changed && wanted.websocket.is_some())
            || ip.is_none()
        {
            if let Some(s) = self.websocket.take() {
                s.stop();
            }
            if let (Some(ip), Some((port, origins))) = (ip, &wanted.websocket) {
                match start_websocket(ip, *port, origins, &self.api, token_path) {
                    Ok(server) => self.websocket = Some(server),
                    Err(why) => warnings.push(why),
                }
            }
        }
        if wanted.osc != self.applied.osc || (listen_changed && wanted.osc.is_some()) || ip.is_none() {
            if let Some(s) = self.osc.take() {
                s.stop();
            }
            if let (Some(ip), Some((port, feedback))) = (ip, &wanted.osc) {
                self.osc = start_osc(ip, *port, feedback, &self.api, &mut warnings);
            }
        }
        if wanted.remote != self.applied.remote {
            if let Some(s) = self.remote.take() {
                s.stop();
            }
            self.pairing.clear_code();
            if let Some(port) = wanted.remote {
                match start_remote(port, &self.api, &self.pairing) {
                    Ok(server) => self.remote = Some(server),
                    Err(why) => warnings.push(why),
                }
            }
        }
        if wanted.midi != self.applied.midi {
            let before = self.midi.take();
            match &wanted.midi {
                Some(bindings) => {
                    let (bindings, api) = (bindings.clone(), self.api.clone());
                    self.midi = Some(MidiService::start_after(before, bindings, api));
                }
                None => {
                    if let Some(s) = before {
                        std::thread::spawn(move || s.stop());
                    }
                }
            }
        }
        self.lan.apply(&prefs.lan);
        self.applied = Bridges {
            websocket: wanted.websocket.filter(|_| self.websocket.is_some()),
            osc: wanted.osc.filter(|_| self.osc.is_some()),
            remote: wanted.remote.filter(|_| self.remote.is_some()),
            ..wanted
        };
        self.warnings = warnings;
    }

    /// Starts the WebSocket again, for instance after its token changed.
    pub fn restart_websocket(&mut self, prefs: &Preferences) {
        if let Some(s) = self.websocket.take() {
            s.stop();
        }
        self.applied.websocket = None;
        self.reconfigure(prefs);
    }

    /// The pairing of the remote page, for the settings that show its code.
    pub fn pairing(&self) -> &Arc<Pairing> {
        &self.pairing
    }

    /// The sharing of the sound on the local network.
    pub fn lan(&self) -> &crate::lan::Lan {
        &self.lan
    }

    /// Whether the remote page is served.
    pub fn remote_running(&self) -> bool {
        self.remote.is_some()
    }

    /// Whether the WebSocket and OSC bridges are listening.
    pub fn running(&self) -> (bool, bool) {
        (self.websocket.is_some(), self.osc.is_some())
    }

    /// Releases the console's MIDI port, for the time the editor listens to it.
    pub fn pause_midi(&mut self) {
        if let Some(s) = self.midi.take() {
            s.stop();
        }
        self.applied.midi = None;
    }

    pub fn api(&self) -> &Arc<Api> {
        &self.api
    }

    pub fn stop(self) {
        if let Some(s) = self.socket {
            s.stop();
        }
        if let Some(s) = self.websocket {
            s.stop();
        }
        if let Some(s) = self.osc {
            s.stop();
        }
        if let Some(s) = self.remote {
            s.stop();
        }
        if let Some(s) = self.midi {
            s.stop();
        }
        self.show.stop();
        self.watch.stop();
        crate::compositions::run::runner().unbind();
        super::sounds::board().stop_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_remote_page_is_off_unless_asked_for() {
        assert_eq!(Bridges::of(&Preferences::default()).remote, None);
        let on = Preferences { remote_enabled: true, remote_port: 9300, ..Preferences::default() };
        assert_eq!(Bridges::of(&on).remote, Some(9300));
    }

    #[test]
    fn the_remote_page_does_not_change_where_the_websocket_listens() {
        let on = Preferences { remote_enabled: true, ..Preferences::default() };
        assert_eq!(Bridges::of(&on).listen, "127.0.0.1");
        assert_eq!(Bridges::of(&on).websocket, None);
    }
}
