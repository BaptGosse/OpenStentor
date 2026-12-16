use std::path::PathBuf;

const CENTRE: f64 = 300.0;
const FIRST_ANGLE: f64 = 135.0;
const DEGREES_PER_DB: f64 = 4.5;
const INNER: f64 = 200.0;
const SHORT: f64 = 232.0;
const LONG: f64 = 262.0;
const ZONE: std::ops::RangeInclusive<usize> = 42..=51;

fn bar(db_index: usize) -> String {
    let angle = (FIRST_ANGLE + DEGREES_PER_DB * db_index as f64).to_radians();
    let outer = if ZONE.contains(&db_index) { LONG } else { SHORT };
    let (sin, cos) = angle.sin_cos();
    format!(
        "M{:.1} {:.1} L{:.1} {:.1} ",
        CENTRE + INNER * cos,
        CENTRE + INNER * sin,
        CENTRE + outer * cos,
        CENTRE + outer * sin
    )
}

/// The bars of the gain dial, one per decibel from -60 to 0, as path commands in a 600 by 600
/// box: the ones that are never lit inside the zone, the ones inside it, and for each count of
/// lit bars the path that draws them. The interface picks one string by index, so that a level
/// that moves twenty times a second costs one property change and no arithmetic.
fn dial_bars() -> String {
    let unlit: String = (0..=60).filter(|i| !ZONE.contains(i)).map(bar).collect();
    let zone: String = ZONE.map(bar).collect();
    let mut lit = Vec::new();
    let mut so_far = String::new();
    lit.push(String::new());
    for i in 0..=60 {
        so_far.push_str(&bar(i));
        lit.push(so_far.clone());
    }
    let table =
        lit.iter().map(|path| format!("\"{}\"", path.trim_end())).collect::<Vec<_>>().join(",\n        ");
    format!(
        "export global DialBars {{\n    out property <string> unlit: \"{}\";\n    out property <string> zone: \"{}\";\n    out property <[string]> lit: [\n        {}\n    ];\n}}\n",
        unlit.trim_end(),
        zone.trim_end(),
        table
    )
}

const RING_CENTRE: f64 = 260.0;
const RING_INNER: f64 = 212.0;
const RING_SHORT: f64 = 242.0;
const RING_LONG: f64 = 256.0;
const RING_BARS: usize = 60;

fn ring_bar(second: usize) -> String {
    let (sin, cos) = (-90.0_f64 + 6.0 * second as f64).to_radians().sin_cos();
    let outer = if second % 15 == 0 { RING_LONG } else { RING_SHORT };
    format!(
        "M{:.1} {:.1} L{:.1} {:.1} ",
        RING_CENTRE + RING_INNER * cos,
        RING_CENTRE + RING_INNER * sin,
        RING_CENTRE + outer * cos,
        RING_CENTRE + outer * sin
    )
}

/// The sixty bars around the record key of the Recordings page, in a box of 520 by 520: the
/// four long ones and the others, which are never lit, and for each count of lit bars the path that
/// draws them, clockwise from the top.
fn ring_bars() -> String {
    let unlit: String = (0..RING_BARS).filter(|i| i % 15 != 0).map(ring_bar).collect();
    let long: String = (0..RING_BARS).filter(|i| i % 15 == 0).map(ring_bar).collect();
    let mut so_far = String::new();
    let mut lit = vec![String::new()];
    for i in 0..RING_BARS {
        so_far.push_str(&ring_bar(i));
        lit.push(so_far.clone());
    }
    let table =
        lit.iter().map(|path| format!("\"{}\"", path.trim_end())).collect::<Vec<_>>().join(",\n        ");
    format!(
        "export global RingBars {{\n    out property <string> unlit: \"{}\";\n    out property <string> long: \"{}\";\n    out property <[string]> lit: [\n        {}\n    ];\n}}\n",
        unlit.trim_end(),
        long.trim_end(),
        table
    )
}

/// The sixty bars of the record dial, one per second, from the top, clockwise; every fifteenth is longer.
fn record_bar(second: usize) -> String {
    let angle = (-90.0 + 6.0 * second as f64).to_radians();
    let outer = if second % 15 == 0 { 256.0 } else { 242.0 };
    let (sin, cos) = angle.sin_cos();
    format!(
        "M{:.1} {:.1} L{:.1} {:.1} ",
        CENTRE + 212.0 * cos,
        CENTRE + 212.0 * sin,
        CENTRE + outer * cos,
        CENTRE + outer * sin
    )
}

fn record_bars() -> String {
    let unlit: String = (0..60).filter(|i| i % 15 != 0).map(record_bar).collect();
    let long: String = (0..60).filter(|i| i % 15 == 0).map(record_bar).collect();
    let mut so_far = String::new();
    let mut lit = vec![String::new()];
    for i in 0..60 {
        so_far.push_str(&record_bar(i));
        lit.push(so_far.clone());
    }
    let table =
        lit.iter().map(|path| format!("\"{}\"", path.trim_end())).collect::<Vec<_>>().join(",\n        ");
    format!(
        "export global RecordBars {{\n    out property <string> unlit: \"{}\";\n    out property <string> long: \"{}\";\n    out property <[string]> lit: [\n        {}\n    ];\n}}\n",
        unlit.trim_end(),
        long.trim_end(),
        table
    )
}

fn main() {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    std::fs::write(out.join("dial_bars.slint"), dial_bars() + &record_bars())
        .expect("the dial bars must be written");
    std::fs::write(out.join("ring_bars.slint"), ring_bars()).expect("the ring bars must be written");
    let test_ids = std::env::var_os("CARGO_FEATURE_TEST_IDS").is_some();
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent-dark".into())
        .with_debug_info(test_ids)
        .with_include_paths(vec![out]);
    slint_build::compile_with_config("ui/app.slint", config).expect("the Slint interface must compile");
}
