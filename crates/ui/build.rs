fn main() {
    let test_ids = std::env::var_os("CARGO_FEATURE_TEST_IDS").is_some();
    let config =
        slint_build::CompilerConfiguration::new().with_style("fluent-dark".into()).with_debug_info(test_ids);
    slint_build::compile_with_config("ui/app.slint", config).expect("the Slint interface must compile");
}
