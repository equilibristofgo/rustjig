//! Convention mining for Rust repositories ("Git proposes, the human decides").

use crate::analyzer;
use std::fs;
use std::path::Path;

pub fn mine_conventions(workspace: &Path) -> String {
    let mut unwrap_count = 0usize;
    let mut expect_count = 0usize;
    let mut to_string_count = 0usize;
    let mut string_from_count = 0usize;
    let mut println_count = 0usize;
    let mut files_scanned = 0usize;

    for file in analyzer::collect_rs_files(workspace) {
        let Ok(content) = fs::read_to_string(&file) else {
            continue;
        };
        files_scanned += 1;
        for line in content.lines() {
            let t = line.trim();
            if t.starts_with("//") {
                continue;
            }
            if t.contains(".unwrap()") {
                unwrap_count += 1;
            }
            if t.contains(".expect(") {
                expect_count += 1;
            }
            if t.contains(".to_string()") {
                to_string_count += 1;
            }
            if t.contains("String::from(") {
                string_from_count += 1;
            }
            if t.contains("println!(") {
                println_count += 1;
            }
        }
    }

    let str_winner = if to_string_count >= string_from_count {
        ".to_string()"
    } else {
        "String::from()"
    };

    format!(
        "rustjig convention mining ({files_scanned} .rs files):\n\
         - Error handling: .unwrap()={unwrap_count}, .expect()={expect_count} (proposal: prefer `?` in lib code)\n\
         - String conversion: .to_string()={to_string_count}, String::from()={string_from_count} (dominant: {str_winner})\n\
         - Logging: println!()={println_count}"
    )
}
