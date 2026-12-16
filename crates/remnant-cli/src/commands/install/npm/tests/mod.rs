use super::*;

#[test]
fn resolve_args_default_to_bare_package_lock_only_install() {
    assert_eq!(
        build_resolve_args(Vec::new()),
        vec!["install", "--package-lock-only"]
    );
}

#[test]
fn resolve_args_place_package_specs_after_fixed_install_options() {
    assert_eq!(
        build_resolve_args(vec![String::from("esbuild"), String::from("husky")]),
        vec!["install", "--package-lock-only", "esbuild", "husky"]
    );
}
