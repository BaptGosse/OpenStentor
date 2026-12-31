# Epic 22: Remote control from a phone

Issue #22, way 1: a page served by the application, for a phone or tablet on the same network. Code:
`app/src/api/remote.rs` (listener, pairing, scope), `app/src/api/remote_page.html` (the page),
`app/src/api/ws.rs` (frames shared with the WebSocket bridge), settings in
`crates/ui/ui/pages/settings/openstentor.slint` and `app/src/pages/app_settings.rs`. Reference: the section
"Remote from a phone" of `docs/automation.md`. Nothing below has been run yet: the application was written
without compiling it on the development computer.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E22-01 | static | `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` | no finding in `app/src/api/remote.rs`, `ws.rs`, `service.rs` | to run |
| E22-02 | unit | `cargo test -p openstentor api::remote::tests::sha256_matches_the_standard` | the hash of the tokens matches the standard vectors | to run |
| E22-03 | unit | `cargo test -p openstentor api::remote::tests::a_code_has_six_digits_and_works_once` | 6 digits, stable until used, works once | to run |
| E22-04 | unit | `cargo test -p openstentor api::remote::tests::a_code_expires_after_ten_minutes` | a code of 10 minutes is refused as expired | to run |
| E22-05 | unit | `cargo test -p openstentor api::remote::tests::five_wrong_codes_kill_the_code` | the fifth wrong try kills the code, the right one is then refused | to run |
| E22-06 | unit | `cargo test -p openstentor api::remote::tests::tokens_are_kept_as_hashes_and_survive_a_restart` | the file holds the hash and never the token; a reload still knows the token | to run |
| E22-07 | unit | `cargo test -p openstentor api::remote::tests::forgetting_the_devices_revokes_the_tokens` | the token stops working, the file is emptied, the open page is cut | to run |
| E22-08 | unit | `cargo test -p openstentor api::remote::tests::the_oldest_device_goes_when_there_are_too_many` | at most 16 devices | to run |
| E22-09 | unit | `cargo test -p openstentor api::remote::tests::a_method_outside_the_scope_is_refused` | `raw.*`, `param.*`, `show.save`, `pad.save`, `midi.note`, `sound.*`, `app.show`, `recorder.pause` are `not_allowed`; every method of the scope passes | to run |
| E22-10 | unit | `cargo test -p openstentor api::remote::tests::every_allowed_method_is_a_known_command` | no allowed method is misspelled | to run |
| E22-11 | unit | `cargo test -p openstentor api::remote::tests::the_routes` | the page, the redirect, the socket and the pairing are routed; other paths 404, wrong method 405, a foreign `Host` 403 | to run |
| E22-12 | unit | `cargo test -p openstentor api::remote::tests::hosts_and_origins` | only the page's own origin and local host names pass | to run |
| E22-13 | unit | `cargo test -p openstentor api::remote::tests::the_socket_needs_a_paired_token_and_its_own_origin` | no token, a wrong token, a foreign origin and a plain request are refused | to run |
| E22-14 | unit | `cargo test -p openstentor api::remote::tests::the_pairing_request` | JSON only, wrong code 403, right code 200 with a known token | to run |
| E22-15 | unit | `cargo test -p openstentor api::remote::tests::the_page_is_self_contained_and_carries_the_texts` | no external address, under 40 KB, texts injected safely, no unscoped method named | to run |
| E22-16 | unit | `cargo test -p openstentor api::remote::tests::the_strings_are_there` | every text of the page is filled, 12 pad colours | to run |
| E22-17 | unit | `cargo test -p openstentor api::service` | off by default, the WebSocket keeps `127.0.0.1` | to run |
| E22-18 | unit | `cargo test -p openstentor --test all api::the_remote_page_pairs_a_phone_and_keeps_it_to_its_scope` | on a demo console: page served, 404 elsewhere, rebinding refused, pairing works, `state.get` works, `raw.get`, `param.set`, `show.save`, `pad.save` and a physical level are refused, forgetting cuts the token | to run |
| E22-19 | unit | `cargo test -p openstentor api::exec::tests::a_hold_edge_needs_a_pad_that_exists` | `pad.hold` on an empty pad or a bad bank is refused | to run |
| E22-20 | unit | `cargo test -p openstentor prefs` | the remote is off by default; old files still load | to run |
| E22-21 | static | `just translations-check` | the new texts are translated in the eight languages | to run |
| E22-22 | unit | `cargo test -p openstentor api::remote::tests::a_notification_outside_the_scope_is_refused_too` | a request without `id` for `param.set` or `show.save` is refused, not run | to run |
| E22-23 | unit | `cargo test -p openstentor api::ws::tests::a_head_sent_a_byte_at_a_time_cannot_hold_the_connection` | a head sent one byte every 50 ms is dropped at its deadline, within 3 s, on the remote page and the WebSocket bridge alike | to run |
| E22-24 | unit | `cargo test -p openstentor api::remote::tests::a_page_that_opens_after_the_remote_is_turned_off_is_cut` | a page whose handshake ends after the switch is turned off is cut at once; turning it on again lets pages in | to run |
| E22-30 | e2e | start the application in demo mode, turn on Remote control in the Settings | the code and the address appear, with the warning that the network can reach the page | to run |
| E22-31 | e2e | open the address in a desktop browser narrowed to 360 px, then to a tablet width | the pairing form, then after the code the recorder, nine fader cards and the pads, with no horizontal scroll | to run |
| E22-32 | e2e | same, with the system in dark then light mode | colours follow the system, text stays readable | to run |
| E22-33 | e2e | type 5 wrong codes, then the right one | the page says the code is no longer valid; "New code" in the Settings gives another that works | to run |
| E22-34 | e2e | wait 10 minutes after showing a code, then use it | refused as no longer valid | to run |
| E22-35 | e2e | "Forget the paired devices" while the page is open | the page loses its connection and asks for a code again after a reload | to run |
| E22-36 | e2e | in the page, mute channel 2, press listen on a physical one, move a virtual slider | the demo window follows; a physical fader shows its level without a slider | to run |
| E22-37 | e2e | press a pad, then press and hold a hold pad | the pad plays; the hold pad plays while pressed and stops on release, also when the finger slides off or the tab is hidden | to run |
| E22-38 | e2e | change bank on the page and on the window | each follows the other | to run |
| E22-39 | e2e | start, add a marker, stop on the page | the time runs, the buttons follow the state | to run |
| E22-40 | e2e | `--language fr` (and the others) then reload the page | the page speaks the language of the application | to run |
| E22-41 | e2e | keyboard only on the page: Tab, Space, Enter; screen reader on the keys | every control is reachable, focus is visible, keys have names | to run |
| E22-42 | e2e | `curl -i http://<address>:9173/api-token`, with the switch off then on | connection refused when off, 404 when on | to run |
| E22-50 | hardware | **care** (audible, may cut sound): from a real phone on Wi-Fi, pair, mute and unmute a channel, press a pad, start and stop a recording | the console follows each action; check on Android and on iOS | to run |
| E22-25 | unit | `cargo test -p openstentor --lib api::ws::tests::a_pad_held_through_the_connection_is_remembered_until_released` | a pad held through `pad.hold` is remembered once, forgotten when released, and released by the application when the connection ends | to run |
| E22-51 | e2e | Phone paired, one radio destination set up in Broadcast, Radio: look at the page, press the "On air" key, press it again (**care**: goes on air to that server) | the "On air" card shows the state in words and the key says Start then Stop; the stream starts and stops; with no destination the card is not there | to run |
| E22-52 | unit | `cargo test -p openstentor api::remote` | `streaming.state`, `streaming.start` and `streaming.stop` are in the scope of a paired phone and in the page, `obs.scene`, `lan.output` and `mix.strip` are not | to run |
| E22-53 | unit | `cargo test -p openstentor api::remote` | a phone may subscribe to the console topics and `streaming`, not to `obs`, `lan` or `mixes`; the on-air key needs a second tap to start, none to stop; HTTP/1.0 is refused on the page but not on the stream | to run |
| E22-54 | e2e | Phone paired, one radio destination: tap 'On air' once, wait 5 s, tap again within 4 s (**care**: goes on air) | the first tap changes the key to 'Tap again to go on air' and nothing starts; after 4 s it goes back to Start; two taps within 4 s start the stream; one tap stops it | to run |
