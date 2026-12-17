//! Draws one page of the interface with the software renderer, as it looks without a graphics
//! card, and writes it as a PPM picture: `specimen PAGE FILE.ppm [WIDTHxHEIGHT]`. The data is
//! made up; no console is touched.

use std::rc::Rc;

use openstentor_ui::{AppWindow, Pad, Pages, Status, Strip, Ui};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, Rgb8Pixel};
use slint::{ComponentHandle, ModelRc, PhysicalSize, VecModel};

struct Headless(Rc<MinimalSoftwareWindow>);

impl slint::platform::Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(page), Some(file)) = (args.next(), args.next()) else {
        return Err("usage: specimen PAGE FILE.ppm [WIDTHxHEIGHT]".into());
    };
    let (width, height) = args
        .next()
        .and_then(|size| {
            let (w, h) = size.split_once('x')?;
            Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))
        })
        .unwrap_or((1280, 800));

    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    window.set_size(PhysicalSize::new(width, height));
    slint::platform::set_platform(Box::new(Headless(window.clone())))?;

    let ui = AppWindow::new()?;
    let state = ui.global::<Ui>();
    state.set_software(true);
    state.set_status(Status::Demo);
    state.set_demo_notice(false);
    let pages = ui.global::<Pages>();
    ui.set_page(match page.as_str() {
        "console" => pages.get_console(),
        "pads" => pages.get_pads(),
        "channels" => pages.get_channels(),
        "mixes" => pages.get_mixes(),
        "recordings" => pages.get_recordings(),
        "gallery" => pages.get_gallery(),
        other => return Err(format!("no page called {other}").into()),
    });

    let colours =
        [0xd6348a_u32, 0xffd400, 0x00b9e8, 0x00b9e8, 0xffd400, 0x9b59d6, 0xd6348a, 0x8f8bff, 0x3fd1a5];
    let strips: Vec<Strip> = colours
        .iter()
        .enumerate()
        .map(|(i, rgb)| Strip {
            label: if i < 6 { format!("{}", i + 1) } else { format!("V{}", i - 5) }.into(),
            name: format!("Channel {}", i + 1).into(),
            colour: slint::Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, *rgb as u8),
            has_colour: true,
            level: 0.5,
            anchor: 0.7 - i as f32 * 0.04,
            has_anchor: i < 6,
            meter: 0.6,
            meter_hold: 0.7,
            muted: i == 7,
            ..Strip::default()
        })
        .collect();
    ui.set_physical_strips(ModelRc::new(VecModel::from(strips[..6].to_vec())));
    ui.set_virtual_strips(ModelRc::new(VecModel::from(strips[6..].to_vec())));
    ui.set_listening(ModelRc::new(VecModel::from(vec![false; 6])));
    let pad_colours = [0xdd1919_u32, 0x7ecc00, 0xff7a00, 0x00b800, 0xffb800, 0x00daa6, 0xffe600, 0x00cbf8];
    let pads: Vec<Pad> = pad_colours
        .iter()
        .enumerate()
        .map(|(i, rgb)| Pad {
            label: format!("Pad {}", i + 1).into(),
            colour: slint::Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, *rgb as u8),
            assigned: true,
            ..Pad::default()
        })
        .collect();
    ui.set_pads(ModelRc::new(VecModel::from(pads)));
    ui.set_device_name("Specimen".into());
    ui.show()?;

    let mut buffer = vec![Rgb8Pixel::default(); (width * height) as usize];
    for _ in 0..3 {
        slint::platform::update_timers_and_animations();
        window.draw_if_needed(|renderer| {
            renderer.render(&mut buffer, width as usize);
        });
    }
    let mut out = format!("P6\n{width} {height}\n255\n").into_bytes();
    for pixel in &buffer {
        out.extend_from_slice(&[pixel.r, pixel.g, pixel.b]);
    }
    std::fs::write(file, out)?;
    Ok(())
}
