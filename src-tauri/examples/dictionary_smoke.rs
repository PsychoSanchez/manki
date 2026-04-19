//! Run on macOS from the project main thread (required by DictionaryServices):
//! `cd src-tauri && cargo run --example dictionary_smoke`

fn main() {
    #[cfg(target_os = "macos")]
    {
        let catalog = tauri_app_lib::dictionary::smoke_list_dictionary_catalog()
            .expect("list installed dictionary bundles");
        assert!(!catalog.is_empty(), "empty dictionary catalog");

        let has_german_english = catalog.lines().any(|line| {
            let l = line.to_lowercase();
            (l.contains("german") && l.contains("english"))
                || l.contains("oxford german dictionary")
        });
        assert!(
            has_german_english,
            "activate/install a German–English dictionary in Dictionary.app; catalog:\n{catalog}"
        );

        let has_german_explanatory = catalog.lines().any(|line| {
            let l = line.to_lowercase();
            let bilingual = l.contains("german") && l.contains("english");
            l.contains("duden") || l.contains("deutsches") || (!bilingual && l.contains("german"))
        });
        assert!(
            has_german_explanatory,
            "need a German explanatory dictionary (e.g. Duden); catalog:\n{catalog}"
        );

        let entry = tauri_app_lib::dictionary::lookup_word("aussuchen")
            .expect("lookup aussuchen in Duden + German–English");
        assert!(
            entry.translation.is_some(),
            "German–English gloss missing for aussuchen: {entry:?}"
        );

        println!("ok — German dictionary + German–English gloss for 'aussuchen':");
        println!("{}", entry.translation.unwrap());
    }
    #[cfg(not(target_os = "macos"))]
    {
        eprintln!("dictionary_smoke is only supported on macOS.");
        std::process::exit(1);
    }
}
