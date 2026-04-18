use std::process::Command;

const LOOKUP_SCRIPT: &str = r#"
import Foundation
import CoreServices
let word: CFString = CommandLine.arguments[1] as CFString
let range = CFRangeMake(0, CFStringGetLength(word))
if let result = DCSCopyTextDefinition(nil, word, range) {
    print(result.takeRetainedValue() as String)
} else {
    exit(1)
}
"#;

pub fn lookup_word(word: &str) -> Result<String, String> {
    let output = Command::new("swift")
        .arg("-e")
        .arg(LOOKUP_SCRIPT)
        .arg(word)
        .output()
        .map_err(|e| format!("failed to spawn swift: {e}"))?;

    if output.status.success() {
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if text.is_empty() {
            Err(format!("No definition found for '{word}'"))
        } else {
            Ok(text)
        }
    } else {
        Err(format!("No definition found for '{word}'"))
    }
}
