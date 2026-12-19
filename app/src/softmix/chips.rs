//! Which outputs send which mix: the chips above the desk and the line of what is on air.

use openstentor_i18n::tr;

use crate::lan::LanPrefs;
use crate::lan::bus::mix_id;

/// One output and the mix it sends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputUse {
    /// "Icecast: My radio", "NDI", "HTTP stream".
    pub label: String,
    /// The software mix, 0 for the main mix of the console or another list of channels.
    pub mix: u16,
    /// Running now.
    pub on: bool,
}

/// The software mix a list of channels stands for, 0 when it is not one.
pub fn mix_of_set(slug: &str) -> u16 {
    let set = crate::lan::bus::ChannelSet::from_slug(slug);
    match set.0.as_slice() {
        [one] => mix_id(*one).unwrap_or(0),
        _ => 0,
    }
}

/// The outputs of the local network, as set in the preferences. `running` says whether an output
/// (by its identity: `http`, `rtp`, `rtsp`, `ndi`, `vban-send`) runs.
pub fn lan_uses(p: &LanPrefs, running: &dyn Fn(&str) -> bool) -> Vec<OutputUse> {
    let one = |id: &str, label: String, on: bool, set: &str| {
        on.then(|| OutputUse { label, mix: mix_of_set(set), on: running(id) })
    };
    [
        one("http", tr!("HTTP stream"), p.http_on, &p.http_set),
        one("rtp", tr!("RTP"), p.rtp_on, &p.rtp_set),
        one("rtsp", tr!("RTSP"), p.rtsp_on, &p.rtsp_set),
        one("ndi", tr!("NDI"), p.ndi_on, &p.ndi_set),
        one("vban-send", tr!("Intercom"), p.vban_send_on, &p.vban_set),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The text of the chips of the outputs that use `mix`; an output that is not running says so.
pub fn chips(uses: &[OutputUse], mix: u16) -> Vec<String> {
    uses.iter()
        .filter(|u| u.mix == mix && mix != 0)
        .map(|u| if u.on { u.label.clone() } else { tr!("{output} (off)", output = u.label) })
        .collect()
}

/// "On air: Icecast (Radio mix), NDI (Stage mix)", or a line saying that nothing is.
pub fn on_air_line(uses: &[OutputUse], name_of: &dyn Fn(u16) -> String) -> String {
    let list: Vec<String> = uses
        .iter()
        .filter(|u| u.on)
        .map(|u| {
            let mix = if u.mix == 0 { tr!("Main mix") } else { name_of(u.mix) };
            tr!("{output} ({mix})", output = u.label, mix = mix)
        })
        .collect();
    if list.is_empty() { tr!("Nothing is on air") } else { tr!("On air: {list}", list = list.join(", ")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn used(label: &str, mix: u16, on: bool) -> OutputUse {
        OutputUse { label: label.into(), mix, on }
    }

    #[test]
    fn a_list_of_channels_stands_for_a_mix_only_when_it_is_exactly_that_mix() {
        assert_eq!(mix_of_set("mix-3"), 3);
        assert_eq!(mix_of_set("main"), 0);
        assert_eq!(mix_of_set("main,fader-1"), 0);
        assert_eq!(mix_of_set("mix-3,fader-1"), 0);
    }

    #[test]
    fn the_chips_are_the_outputs_that_send_the_mix_shown() {
        let uses = [used("Icecast: My radio", 2, true), used("NDI", 3, true), used("HTTP stream", 2, false)];
        assert_eq!(chips(&uses, 2), ["Icecast: My radio", "HTTP stream (off)"]);
        assert_eq!(chips(&uses, 3), ["NDI"]);
        assert!(chips(&uses, 4).is_empty());
        assert!(chips(&uses, 0).is_empty());
    }

    #[test]
    fn the_on_air_line_names_each_running_output_with_its_mix() {
        let name = |id: u16| if id == 2 { "Radio mix".to_string() } else { "Stage mix".to_string() };
        let uses = [
            used("Icecast", 2, true),
            used("NDI", 3, true),
            used("RTSP", 3, false),
            used("HTTP stream", 0, true),
        ];
        assert_eq!(
            on_air_line(&uses, &name),
            "On air: Icecast (Radio mix), NDI (Stage mix), HTTP stream (Main mix)"
        );
        assert_eq!(on_air_line(&[used("NDI", 3, false)], &name), "Nothing is on air");
    }

    #[test]
    fn the_outputs_of_the_network_are_listed_when_they_are_on() {
        let p = LanPrefs { ndi_on: true, ndi_set: "mix-2".into(), http_on: true, ..LanPrefs::default() };
        let uses = lan_uses(&p, &|id| id == "ndi");
        assert_eq!(uses.len(), 2);
        assert_eq!(uses[1], used("NDI", 2, true));
        assert_eq!(uses[0], used("HTTP stream", 0, false));
    }
}
