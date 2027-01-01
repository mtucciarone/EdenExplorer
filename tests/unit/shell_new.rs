use super::{
    enumerate_shell_new_templates, finalize_templates, is_valid_extension_key,
    resolve_template_file_path,
};
use crate::core::platform_services::{
    NewFileTemplate, NewFileTemplatePayload, normalize_file_extension, unique_new_file_path,
    write_new_file_from_template,
};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn make_temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "eden-shell-new-test-{}-{}-{id}",
        std::process::id(),
        label
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("failed to create temp test directory");
    dir
}

#[test]
fn normalize_file_extension_handles_case_dots_and_empty() {
    assert_eq!(normalize_file_extension(".DOCX"), ".docx");
    assert_eq!(normalize_file_extension("xlsx"), ".xlsx");
    assert_eq!(normalize_file_extension(" .Pptx "), ".pptx");
    assert_eq!(normalize_file_extension(""), ".txt");
    assert_eq!(normalize_file_extension("."), ".txt");
}

#[test]
fn is_valid_extension_key_filters_invalid_names() {
    assert!(is_valid_extension_key(".docx"));
    assert!(is_valid_extension_key(".txt"));
    assert!(!is_valid_extension_key("docx"));
    assert!(!is_valid_extension_key("."));
    assert!(!is_valid_extension_key(r".a\b"));
    assert!(!is_valid_extension_key(".a:b"));
}

#[test]
fn resolve_template_file_path_handles_absolute_quoted_relative_and_missing() {
    let root = make_temp_dir("resolve");
    let dir_a = root.join("a");
    let dir_b = root.join("b");
    std::fs::create_dir_all(&dir_a).unwrap();
    std::fs::create_dir_all(&dir_b).unwrap();

    let abs_file = dir_a.join("word.docx");
    std::fs::write(&abs_file, b"PK\x03\x04").unwrap();

    let rel_file = dir_b.join("sheet.xlsx");
    std::fs::write(&rel_file, b"PK\x03\x04").unwrap();

    let search_dirs = vec![dir_a.clone(), dir_b.clone()];
    assert_eq!(
        resolve_template_file_path(&abs_file.to_string_lossy(), &search_dirs),
        Some(abs_file.clone())
    );
    assert_eq!(
        resolve_template_file_path(&format!("\"{}\"", abs_file.display()), &search_dirs),
        Some(abs_file)
    );
    assert_eq!(
        resolve_template_file_path("sheet.xlsx", &search_dirs),
        Some(rel_file)
    );
    assert_eq!(
        resolve_template_file_path("missing.docx", &search_dirs),
        None
    );
    assert_eq!(resolve_template_file_path("", &search_dirs), None);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn finalize_templates_deduplicates_sorts_and_ensures_txt_fallback() {
    let raw = vec![
        NewFileTemplate {
            extension: ".XLSX".to_string(),
            display_name: "Microsoft Excel Worksheet".to_string(),
            payload: NewFileTemplatePayload::Data(vec![1, 2, 3]),
        },
        NewFileTemplate {
            extension: ".docx".to_string(),
            display_name: "Microsoft Word Document".to_string(),
            payload: NewFileTemplatePayload::Empty,
        },
        NewFileTemplate {
            extension: ".xlsx".to_string(),
            display_name: "Duplicate Excel".to_string(),
            payload: NewFileTemplatePayload::Empty,
        },
        NewFileTemplate {
            extension: ".bmp".to_string(),
            display_name: "Bitmap image".to_string(),
            payload: NewFileTemplatePayload::Data(vec![0x42, 0x4D]),
        },
    ];

    let result = finalize_templates(raw, "Text Document".to_string());
    let extensions: Vec<&str> = result.iter().map(|t| t.extension.as_str()).collect();
    assert_eq!(extensions, vec![".txt", ".bmp", ".xlsx", ".docx"]);
    assert_eq!(result[0].display_name, "Text Document");
    assert_eq!(result[0].menu_label(), "Text Document (.txt)");
    assert_eq!(result[2].display_name, "Microsoft Excel Worksheet");
    assert_eq!(result[2].menu_label(), "Microsoft Excel Worksheet (.xlsx)");
}

#[test]
fn write_new_file_from_template_writes_empty_data_and_template_files() {
    let root = make_temp_dir("write");
    let template_dir = root.join("templates");
    let target_dir = root.join("target");
    std::fs::create_dir_all(&template_dir).unwrap();
    std::fs::create_dir_all(&target_dir).unwrap();

    let empty_tpl = NewFileTemplate::default_text();
    let (name1, path1) = unique_new_file_path(&target_dir, &empty_tpl.extension);
    assert_eq!(name1, "New File.txt");
    write_new_file_from_template(&empty_tpl, &path1).unwrap();
    assert_eq!(std::fs::read(&path1).unwrap(), Vec::<u8>::new());

    let (name2, path2) = unique_new_file_path(&target_dir, &empty_tpl.extension);
    assert_eq!(name2, "New File (2).txt");
    write_new_file_from_template(&empty_tpl, &path2).unwrap();
    assert!(path2.is_file());

    let zip_bytes =
        b"PK\x05\x06\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00";
    let data_tpl = NewFileTemplate {
        extension: ".zip".to_string(),
        display_name: "Compressed Folder".to_string(),
        payload: NewFileTemplatePayload::Data(zip_bytes.to_vec()),
    };
    let (zip_name, zip_path) = unique_new_file_path(&target_dir, &data_tpl.extension);
    assert_eq!(zip_name, "New File.zip");
    write_new_file_from_template(&data_tpl, &zip_path).unwrap();
    assert_eq!(std::fs::read(&zip_path).unwrap(), zip_bytes);

    let source_docx = template_dir.join("word.docx");
    let docx_bytes = b"PK\x03\x04valid-office-template-bytes";
    std::fs::write(&source_docx, docx_bytes).unwrap();
    let mut perms = std::fs::metadata(&source_docx).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&source_docx, perms).unwrap();

    let file_tpl = NewFileTemplate {
        extension: ".docx".to_string(),
        display_name: "Microsoft Word Document".to_string(),
        payload: NewFileTemplatePayload::TemplateFile(source_docx.clone()),
    };
    let (docx_name, docx_path) = unique_new_file_path(&target_dir, &file_tpl.extension);
    assert_eq!(docx_name, "New File.docx");
    write_new_file_from_template(&file_tpl, &docx_path).unwrap();
    assert_eq!(std::fs::read(&docx_path).unwrap(), docx_bytes);
    assert!(
        !std::fs::metadata(&docx_path)
            .unwrap()
            .permissions()
            .readonly()
    );

    let missing_tpl = NewFileTemplate {
        extension: ".pptx".to_string(),
        display_name: "Presentation".to_string(),
        payload: NewFileTemplatePayload::TemplateFile(template_dir.join("nonexistent.pptx")),
    };
    let (_, missing_dest) = unique_new_file_path(&target_dir, &missing_tpl.extension);
    assert!(write_new_file_from_template(&missing_tpl, &missing_dest).is_err());
    assert!(!missing_dest.exists());

    let mut clear_ro = std::fs::metadata(&source_docx).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    clear_ro.set_readonly(false);
    let _ = std::fs::set_permissions(&source_docx, clear_ro);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn windows_registry_enumeration_includes_txt_and_valid_templates() {
    let templates = enumerate_shell_new_templates();
    assert!(!templates.is_empty());
    assert_eq!(templates[0].extension, ".txt");

    let mut seen = HashSet::new();
    for template in &templates {
        assert!(template.extension.starts_with('.'));
        assert_eq!(template.extension, template.extension.to_ascii_lowercase());
        assert!(!template.display_name.trim().is_empty());
        assert!(seen.insert(template.extension.clone()));
        if let NewFileTemplatePayload::TemplateFile(path) = &template.payload {
            assert!(
                path.is_file(),
                "enumerated template file must exist: {}",
                path.display()
            );
        }
    }
}
