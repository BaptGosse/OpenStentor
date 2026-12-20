use openstentor_app::paths;

#[test]
fn the_demo_never_shares_a_folder_with_the_real_application() {
    let real = [paths::data_dir(), paths::cache_dir(), paths::config_dir(), paths::state_dir()];
    paths::set_demo(true);
    let demo = [paths::data_dir(), paths::cache_dir(), paths::config_dir(), paths::state_dir()];
    for (real, demo) in real.iter().zip(&demo) {
        assert_eq!(demo, &real.join("demo"));
        assert!(!real.starts_with(demo));
    }
    assert!(paths::is_demo());
    if std::env::var_os("OPENSTENTOR_SHOWS_DIR").is_none() {
        assert!(paths::shows_dir().starts_with(&demo[0]));
    }
    assert!(openstentor_app::prefs::path().starts_with(&demo[2]));
    assert!(openstentor_app::api::token::path().starts_with(&demo[2]));
    paths::set_demo(false);
}
