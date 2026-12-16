//! The parameters of the selected channel grouped by section, so that the page walks the controls
//! of one processor without filtering the whole list.

use std::rc::Rc;

use openstentor_device::processing::Section;
use slint::{Model, ModelRc, VecModel};

use super::render::sync;
use crate::{ChannelParam, ChannelsPage};

/// Splits `params` by section id into the value controls and the switches, in console order. Both
/// results have one entry for every section, empty when it has nothing of that kind.
pub fn partition(params: &[ChannelParam]) -> (Vec<Vec<ChannelParam>>, Vec<Vec<ChannelParam>>) {
    let mut values = vec![Vec::new(); Section::ALL.len()];
    let mut flags = vec![Vec::new(); Section::ALL.len()];
    for param in params {
        let Some(index) = usize::try_from(param.section).ok().filter(|i| *i < Section::ALL.len()) else {
            continue;
        };
        if param.is_bool {
            flags[index].push(param.clone());
        } else {
            values[index].push(param.clone());
        }
    }
    (values, flags)
}

type Groups = ModelRc<ModelRc<ChannelParam>>;

fn sync_groups(current: &Groups, groups: Vec<Vec<ChannelParam>>) -> Option<Groups> {
    if current.row_count() == groups.len() {
        for (i, rows) in groups.into_iter().enumerate() {
            let Some(inner) = current.row_data(i) else { continue };
            if let Some(replacement) = sync(inner, rows) {
                current.set_row_data(i, replacement);
            }
        }
        return None;
    }
    let rows: Vec<ModelRc<ChannelParam>> =
        groups.into_iter().map(|rows| ModelRc::from(Rc::new(VecModel::from(rows)))).collect();
    Some(ModelRc::from(Rc::new(VecModel::from(rows))))
}

/// Puts the grouped parameters on the page.
pub fn render(page: &ChannelsPage<'_>, params: &[ChannelParam]) {
    let (values, flags) = partition(params);
    if let Some(model) = sync_groups(&page.get_section_values(), values) {
        page.set_section_values(model);
    }
    if let Some(model) = sync_groups(&page.get_section_flags(), flags) {
        page.set_section_flags(model);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::channels::render::{param_row, section_id};
    use openstentor_device::processing;

    fn row(section: i32, is_bool: bool) -> ChannelParam {
        ChannelParam { section, is_bool, ..ChannelParam::default() }
    }

    #[test]
    fn switches_and_values_go_to_their_section() {
        let (values, flags) =
            partition(&[row(7, true), row(7, false), row(7, false), row(2, false), row(99, false)]);
        assert_eq!((values.len(), flags.len()), (Section::ALL.len(), Section::ALL.len()));
        assert_eq!((values[7].len(), flags[7].len(), values[2].len()), (2, 1, 1));
        assert!(
            values.iter().chain(flags.iter()).map(Vec::len).sum::<usize>() == 4,
            "an unknown section is dropped"
        );
    }

    #[test]
    fn the_equaliser_bands_come_in_threes() {
        let eq = Section::Eq;
        let rows: Vec<ChannelParam> = processing::section_params(eq)
            .filter(|p| eq.switch() != Some(p.name))
            .map(|p| param_row(eq, p, None))
            .collect();
        let (values, flags) = partition(&rows);
        let index = usize::try_from(section_id(eq)).expect("index");
        let names: Vec<&str> = values[index].iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "eqLowShelf",
                "eqLowGain",
                "eqLowQ",
                "eqMidBell",
                "eqMidGain",
                "eqMidQ",
                "eqHighBell",
                "eqHighGain",
                "eqHighQ"
            ]
        );
        let switches: Vec<&str> = flags[index].iter().map(|p| p.name.as_str()).collect();
        assert_eq!(switches, ["eqLowOn", "eqMidOn", "eqHighOn"]);
    }
}
