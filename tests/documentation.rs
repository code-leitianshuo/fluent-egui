const PUBLIC_API_SOURCES: &[(&str, &str)] = &[
    ("backdrop.rs", include_str!("../src/winui/backdrop.rs")),
    (
        "collections.rs",
        include_str!("../src/winui/collections.rs"),
    ),
    ("commands.rs", include_str!("../src/winui/commands.rs")),
    ("date_time.rs", include_str!("../src/winui/date_time.rs")),
    ("design.rs", include_str!("../src/winui/design.rs")),
    ("easy.rs", include_str!("../src/winui/easy.rs")),
    ("extended.rs", include_str!("../src/winui/extended.rs")),
    (
        "fundamentals.rs",
        include_str!("../src/winui/fundamentals.rs"),
    ),
    ("gallery.rs", include_str!("../src/winui/gallery.rs")),
    (
        "gallery_settings.rs",
        include_str!("../src/winui/gallery_settings.rs"),
    ),
    ("guidance.rs", include_str!("../src/winui/guidance.rs")),
    (
        "icon_catalog.rs",
        include_str!("../src/winui/icon_catalog.rs"),
    ),
    ("icons.rs", include_str!("../src/winui/icons.rs")),
    ("layout.rs", include_str!("../src/winui/layout.rs")),
    ("mod.rs", include_str!("../src/winui/mod.rs")),
    ("motion.rs", include_str!("../src/winui/motion.rs")),
    ("platform.rs", include_str!("../src/winui/platform.rs")),
    ("shell.rs", include_str!("../src/winui/shell.rs")),
    ("text.rs", include_str!("../src/winui/text.rs")),
    ("theme.rs", include_str!("../src/winui/theme.rs")),
    ("web.rs", include_str!("../src/winui/web.rs")),
    ("widgets.rs", include_str!("../src/winui/widgets.rs")),
];

#[test]
fn doc_code_blocks_have_balanced_fences() {
    for (file, source) in PUBLIC_API_SOURCES {
        let lines: Vec<&str> = source.lines().collect();
        let mut in_fence = false;
        let mut fence_start_line = 0;

        for (line_idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("///") {
                let doc_content = trimmed.strip_prefix("///").unwrap().trim();
                if doc_content.starts_with("```") {
                    if in_fence {
                        in_fence = false;
                    } else {
                        in_fence = true;
                        fence_start_line = line_idx + 1;
                    }
                }
            } else if in_fence {
                panic!(
                    "{file}:{fence_start_line} has an unclosed markdown code fence in doc block"
                );
            }
        }
        assert!(
            !in_fence,
            "{file}:{fence_start_line} has an unclosed markdown code fence at EOF"
        );
    }
}

#[test]
fn examples_sections_contain_code_blocks() {
    for (file, source) in PUBLIC_API_SOURCES {
        let lines: Vec<&str> = source.lines().collect();
        let mut index = 0;
        while index < lines.len() {
            let trimmed = lines[index].trim_start();
            if trimmed.starts_with("///") && trimmed.contains("# Examples") {
                let start = index + 1;
                let mut found_code_block = false;
                index += 1;
                while index < lines.len() && lines[index].trim_start().starts_with("///") {
                    if lines[index].trim_start().contains("```") {
                        found_code_block = true;
                        break;
                    }
                    index += 1;
                }
                assert!(
                    found_code_block,
                    "{file}:{start} has an # Examples section without a code block"
                );
            }
            index += 1;
        }
    }
}

#[test]
fn public_types_have_documentation() {
    for (file, source) in PUBLIC_API_SOURCES {
        let lines: Vec<&str> = source.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.contains('$') {
                continue; // Skip macro definitions
            }
            if trimmed.starts_with("pub struct ")
                || trimmed.starts_with("pub enum ")
                || trimmed.starts_with("pub trait ")
            {
                let mut has_doc = false;
                let mut check_idx = i;
                let mut inside_attribute = false;
                while check_idx > 0 {
                    check_idx -= 1;
                    let prev = lines[check_idx].trim_start();
                    if prev.is_empty() {
                        continue;
                    }
                    if prev.starts_with("///") {
                        has_doc = true;
                        break;
                    }
                    if prev.starts_with("#[doc") {
                        has_doc = true;
                        break;
                    }
                    if prev.ends_with(']') {
                        inside_attribute = true;
                    }
                    if inside_attribute {
                        if prev.starts_with("#[") {
                            inside_attribute = false;
                            if prev.starts_with("#[doc") {
                                has_doc = true;
                                break;
                            }
                        }
                        continue;
                    }
                    if prev.starts_with("#[") {
                        continue;
                    }
                    break;
                }
                assert!(
                    has_doc,
                    "{file}:{} public type `{trimmed}` is missing documentation",
                    i + 1
                );
            }
        }
    }
}
