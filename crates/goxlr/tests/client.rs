#![allow(clippy::unwrap_used)]

use std::net::TcpListener;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use openstentor_goxlr::command::all_examples;
use openstentor_goxlr::types::*;
use openstentor_goxlr::{Client, Command, Error, Event, FakeDaemon, Fixture, PatchOp, Status};

const FULL: &str = "S000000000001";
const MINI: &str = "S000000000002";
const WAIT: Duration = Duration::from_secs(5);

fn start(fixture: Fixture) -> (FakeDaemon, Client, Receiver<Event>) {
    let daemon = FakeDaemon::start(fixture).unwrap();
    let (client, events) = Client::connect(&daemon.address(), WAIT).unwrap();
    (daemon, client, events)
}

fn until(events: &Receiver<Event>, wanted: impl Fn(&Status) -> bool) {
    let deadline = Instant::now() + WAIT;
    while let Ok(event) = events.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        if let Event::Changed(status) = event
            && wanted(&status)
        {
            return;
        }
    }
    panic!("the change did not come");
}

fn volume(status: &Status, channel: ChannelName) -> u8 {
    status.mixer(FULL).map_or(0, |m| m.volume(channel))
}

#[test]
fn a_command_changes_the_status() {
    let (_daemon, client, events) = start(Fixture::Full);
    assert_eq!(volume(&client.status(), ChannelName::Music), 160);
    client.send(FULL, Command::SetVolume(ChannelName::Music, 12)).unwrap();
    until(&events, |s| volume(s, ChannelName::Music) == 12);
    assert_eq!(volume(&client.status(), ChannelName::Music), 12);
    assert_eq!(client.mic_level(FULL).unwrap(), -42.0);
}

#[test]
fn every_command_is_understood() {
    let (_daemon, client, _events) = start(Fixture::Both);
    for serial in [FULL, MINI] {
        for command in all_examples() {
            match client.send(serial, command.clone()) {
                Ok(()) => {}
                Err(Error::Rejected(why)) => {
                    let refused = match command {
                        // The cough button was just set to be held.
                        Command::SetCoughMuteState(_) => true,
                        // Profiles saved for the first mixer are there for the second.
                        Command::SaveProfileAs(_) | Command::SaveMicProfileAs(_) => serial == MINI,
                        // A Mini has no sampler.
                        Command::PlayNextSample(..) | Command::StopSamplePlayback(..) => serial == MINI,
                        _ => false,
                    };
                    assert!(refused, "{serial} {command:?}: {why}");
                }
                Err(other) => panic!("{command:?}: {other}"),
            }
        }
    }
}

#[test]
fn the_daemon_refuses_what_it_cannot_do() {
    let (daemon, client, _events) = start(Fixture::Full);
    let before = daemon.status();
    for command in [
        Command::SetMicrophoneGain(MicrophoneType::Jack, 73),
        Command::SetGateThreshold(-60),
        Command::SetEqGain(EqFrequencies::Equalizer31Hz, 10),
        Command::SetEqFreq(EqFrequencies::Equalizer31Hz, 100.0),
        Command::SetRouter(InputDevice::Chat, OutputDevice::ChatMic, true),
        Command::LoadProfile("Nothing".into(), true),
    ] {
        assert!(matches!(client.send(FULL, command.clone()), Err(Error::Rejected(_))), "{command:?}");
    }
    let unknown = client.send("S999999999999", Command::SetGateActive(true));
    assert!(matches!(unknown, Err(Error::Rejected(why)) if why.contains("not connected")));
    assert_eq!(daemon.status(), before);
}

#[test]
fn a_hand_on_the_mixer_is_seen() {
    let (daemon, _client, events) = start(Fixture::Full);
    daemon.move_fader(FULL, FaderName::B, 90).unwrap();
    until(&events, |s| volume(s, ChannelName::Music) == 90);
    daemon.press_mute(FULL, FaderName::B).unwrap();
    until(&events, |s| volume(s, ChannelName::Music) == 0);
    daemon.press_mute(FULL, FaderName::B).unwrap();
    until(&events, |s| volume(s, ChannelName::Music) == 90);
    daemon.press_sampler(FULL, SampleButtons::TopLeft).unwrap();
    until(&events, |s| {
        let sampler = s.mixer(FULL).and_then(|m| m.sampler.as_ref());
        sampler.is_some_and(|s| s.banks[&SampleBank::A][&SampleButtons::TopLeft].is_playing)
    });
}

#[test]
fn a_patch_that_does_not_fit_asks_for_the_status_again() {
    let (daemon, client, events) = start(Fixture::Full);
    daemon.push_raw(vec![PatchOp::Remove { path: "/nothing".into() }]);
    client.send(FULL, Command::SetVolume(ChannelName::Game, 7)).unwrap();
    daemon.move_fader(FULL, FaderName::B, 33).unwrap();
    until(&events, |s| volume(s, ChannelName::Music) == 33 && volume(s, ChannelName::Game) == 7);
}

#[test]
fn a_daemon_that_stops_is_reported() {
    let (daemon, client, events) = start(Fixture::Mini);
    daemon.disconnect();
    assert!(matches!(events.recv_timeout(WAIT), Ok(Event::Lost(_))));
    assert!(!client.is_connected());
    assert!(matches!(client.send(MINI, Command::SetGateActive(true)), Err(Error::Lost(_))));
}

#[test]
fn nothing_listening_is_said_at_once() {
    let address = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
    let started = Instant::now();
    assert!(matches!(Client::connect(&address, WAIT), Err(Error::NotRunning(_))));
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[test]
fn another_server_is_not_taken_for_the_daemon() {
    use std::io::{Read, Write};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 1024];
        let _ = stream.read(&mut request).unwrap();
        stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n").unwrap();
    });
    assert!(matches!(Client::connect(&address, WAIT), Err(Error::NotUtility(_))));
    server.join().unwrap();
}
