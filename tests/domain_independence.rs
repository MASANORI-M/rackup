#[test]
fn domain_does_not_import_laravel() {
    for entry in std::fs::read_dir("src/domain").expect("src/domain がある") {
        let path = entry.expect("読める").path();
        if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).expect("読める");
            assert!(
                !text.contains("laravel::"),
                "{} が laravel:: を import している",
                path.display()
            );
        }
    }
}
