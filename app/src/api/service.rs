//! Starts and stops everything that serves the automation interface, according to the
//! preferences.

use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use super::dispatch::Api;
use super::hub::Hub;
use super::midi::MidiService;
use super::osc::{OscConfig, OscServer};
use super::socket::SocketServer;
use super::token;
use super::ws::{Policy, WebSocketServer};
use crate::prefs::Preferences;
use crate::worker::Command as WorkerCommand;

pub struct Service {
    api: Arc<Api>,
    socket: Option<SocketServer>,
    websocket: Option<WebSocketServer>,
    osc: Option<OscServer>,
    midi: Option<MidiService>,
    /// Things that could not be started, in words for the user.
    pub warnings: Vec<String>,
}

fn listen_address(prefs: &Preferences) -> Result<IpAddr, String> {
    prefs.bridge_listen.trim().parse().map_err(|_| {
        format!(
            "\"{}\" is not an IP address; the network bridges stay off. Use 127.0.0.1 for this computer only",
            prefs.bridge_listen
        )
    })
}

impl Service {
    /// Serves the interface on `socket` (when given) and on the bridges the preferences turn on.
    pub fn start(
        prefs: &Preferences,
        hub: Arc<Hub>,
        worker: Sender<WorkerCommand>,
        shows_dir: PathBuf,
        show_window: impl Fn() + Send + Sync + 'static,
        socket: Option<(UnixListener, PathBuf)>,
    ) -> Service {
        let api = Api::new(hub, worker, shows_dir, show_window);
        let mut warnings = Vec::new();
        let socket = socket.map(|(listener, path)| SocketServer::start(listener, path, api.clone()));

        let mut websocket = None;
        let mut osc = None;
        if prefs.websocket_enabled || prefs.osc_enabled {
            match listen_address(prefs) {
                Err(why) => warnings.push(why),
                Ok(ip) => {
                    if prefs.websocket_enabled {
                        match token::load_or_create(&token::path()) {
                            Err(e) => warnings.push(format!("cannot prepare the WebSocket token: {e}")),
                            Ok(secret) => {
                                let policy =
                                    Policy { token: secret, origins: prefs.websocket_origins.clone() };
                                match WebSocketServer::start(
                                    SocketAddr::new(ip, prefs.websocket_port),
                                    api.clone(),
                                    policy,
                                ) {
                                    Ok(server) => websocket = Some(server),
                                    Err(e) => warnings.push(format!(
                                        "cannot open the WebSocket port {}: {e}",
                                        prefs.websocket_port
                                    )),
                                }
                            }
                        }
                    }
                    if prefs.osc_enabled {
                        let feedback = match prefs.osc_feedback.trim() {
                            "" => None,
                            target => match target.to_socket_addrs().ok().and_then(|mut a| a.next()) {
                                Some(addr) => Some(addr),
                                None => {
                                    warnings
                                        .push(format!("the OSC feedback address \"{target}\" is not valid"));
                                    None
                                }
                            },
                        };
                        let config = OscConfig { listen: SocketAddr::new(ip, prefs.osc_port), feedback };
                        match OscServer::start(config, api.clone()) {
                            Ok(server) => osc = Some(server),
                            Err(e) => {
                                warnings.push(format!("cannot open the OSC port {}: {e}", prefs.osc_port))
                            }
                        }
                    }
                }
            }
        }
        let midi = (prefs.midi_enabled && !prefs.midi_bindings.is_empty())
            .then(|| MidiService::start(prefs.midi_bindings.clone(), api.clone()));
        Service { api, socket, websocket, osc, midi, warnings }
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
        if let Some(s) = self.midi {
            s.stop();
        }
    }
}
