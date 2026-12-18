use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::LazyLock;
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Graphics::DirectWrite::*;
use windows::core::*;

static SYSTEM_FONTS: LazyLock<Vec<String>> =
    LazyLock::new(|| get_system_fonts().unwrap_or_default());

static FONT_PATHS: LazyLock<HashMap<String, PathBuf>> = LazyLock::new(|| get_font_file_paths());

unsafe fn extract_localized_string(localized: &IDWriteLocalizedStrings) -> Result<String> {
    let length = unsafe { localized.GetStringLength(0)? };

    let mut buffer = vec![0u16; (length + 1) as usize];

    unsafe {
        localized.GetString(0, &mut buffer)?;
    }

    Ok(String::from_utf16_lossy(&buffer[..length as usize]))
}

unsafe fn get_file_path_from_font_file(file: &IDWriteFontFile) -> Option<PathBuf> {
    unsafe {
        let mut key_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut key_size: u32 = 0;

        file.GetReferenceKey(&mut key_ptr, &mut key_size).ok()?;

        let loader = file.GetLoader().ok()?;
        let local_loader = loader.cast::<IDWriteLocalFontFileLoader>().ok()?;
        let path_length = local_loader
            .GetFilePathLengthFromKey(key_ptr, key_size)
            .ok()?;

        let mut path_buffer = vec![0u16; path_length as usize + 1];

        local_loader
            .GetFilePathFromKey(key_ptr, key_size, &mut path_buffer)
            .ok()?;

        let path = String::from_utf16_lossy(&path_buffer[..path_length as usize]);

        Some(PathBuf::from(path))
    }
}

fn get_system_fonts() -> Result<Vec<String>> {
    unsafe {
        let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;

        let mut collection: Option<IDWriteFontCollection> = None;
        /*
         * Purposely scan for new fonts on every startup. Most Operating Systems are terrible at font discovery
         * and we want to make sure we have the latest fonts available.
         */
        factory.GetSystemFontCollection(&mut collection, true)?;

        let collection = collection.ok_or(Error::from(E_FAIL))?;
        let count = collection.GetFontFamilyCount();
        let mut fonts = Vec::with_capacity(count as usize);

        for i in 0..count {
            if let Ok(family) = collection.GetFontFamily(i) {
                if let Ok(localized_names) = family.GetFamilyNames() {
                    if let Ok(name) = extract_localized_string(&localized_names) {
                        if !name.is_empty() {
                            fonts.push(name);
                        }
                    }
                }
            }
        }

        fonts.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
        Ok(fonts)
    }
}

fn get_font_file_paths() -> HashMap<String, PathBuf> {
    let mut paths = HashMap::new();
    let user_font_dir = dirs::font_dir();

    // DirectWrite: enumerate all installed font families and faces
    unsafe {
        if let Ok(factory) = DWriteCreateFactory::<IDWriteFactory>(DWRITE_FACTORY_TYPE_SHARED) {
            let mut collection: Option<IDWriteFontCollection> = None;

            if factory
                .GetSystemFontCollection(&mut collection, true)
                .is_ok()
            {
                if let Some(collection) = collection {
                    let family_count = collection.GetFontFamilyCount();

                    for i in 0..family_count {
                        let Ok(family) = collection.GetFontFamily(i) else {
                            continue;
                        };

                        let Ok(family_names) = family.GetFamilyNames() else {
                            continue;
                        };

                        let Ok(family_name) = extract_localized_string(&family_names) else {
                            continue;
                        };

                        if family_name.is_empty() {
                            continue;
                        }

                        // Keep fallback scoped to this font family
                        let mut family_fallback: Option<PathBuf> = None;

                        let font_count = family.GetFontCount();

                        for j in 0..font_count {
                            let Ok(font) = family.GetFont(j) else {
                                continue;
                            };

                            let Ok(face_names) = font.GetFaceNames() else {
                                continue;
                            };

                            let Ok(face_name) = extract_localized_string(&face_names) else {
                                continue;
                            };

                            let Ok(face) = font.CreateFontFace() else {
                                continue;
                            };

                            let mut num_files = 0u32;

                            if face.GetFiles(&mut num_files, None).is_err() || num_files == 0 {
                                continue;
                            }

                            let mut files: Vec<Option<IDWriteFontFile>> =
                                vec![None; num_files as usize];

                            if face
                                .GetFiles(
                                    &mut num_files,
                                    Some(files.as_mut_ptr() as *mut Option<IDWriteFontFile>),
                                )
                                .is_err()
                            {
                                continue;
                            }

                            let Some(file) = files.into_iter().flatten().next() else {
                                continue;
                            };

                            let Some(path) = get_file_path_from_font_file(&file) else {
                                continue;
                            };

                            // Index the individual font face
                            let variant_name = if face_name.is_empty() {
                                family_name.clone()
                            } else {
                                format!("{} {}", family_name, face_name)
                            };

                            insert_font_path(&mut paths, &variant_name, path.clone());

                            // Map the family name to its Regular variant
                            let is_regular = font.GetWeight() == DWRITE_FONT_WEIGHT_NORMAL
                                && font.GetStretch() == DWRITE_FONT_STRETCH_NORMAL
                                && font.GetStyle() == DWRITE_FONT_STYLE_NORMAL;

                            if is_regular {
                                // An actual Regular face takes precedence
                                paths.insert(family_name.to_lowercase(), path.clone());
                            } else if family_fallback.is_none() {
                                family_fallback = Some(path.clone());
                            }
                        }

                        // If no Regular face exists, use the first available face
                        if let Some(path) = family_fallback {
                            paths.entry(family_name.to_lowercase()).or_insert(path);
                        }
                    }
                }
            }
        }
    }

    // Filesystem fallback: Windows and user-installed fonts
    let mut directories = vec![PathBuf::from(r"C:\Windows\Fonts")];

    if let Some(user_dir) = user_font_dir {
        directories.push(user_dir);
    }

    for dir_path in directories {
        if !dir_path.exists() {
            continue;
        }

        let Ok(entries) = std::fs::read_dir(&dir_path) else {
            continue;
        };

        for entry in entries.flatten() {
            let path = entry.path();

            let is_font = path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    ext.eq_ignore_ascii_case("ttf")
                        || ext.eq_ignore_ascii_case("otf")
                        || ext.eq_ignore_ascii_case("ttc")
                });

            if !is_font {
                continue;
            }

            let Some(stem) = path.file_stem().and_then(|s| s.to_str()).map(str::to_owned) else {
                continue;
            };

            // Preserve DirectWrite mappings when names collide
            insert_font_path(&mut paths, &stem, path);
        }
    }

    paths
}

pub fn get_font_list() -> &'static [String] {
    &SYSTEM_FONTS
}

pub fn get_font_path(font_name: &str) -> Option<PathBuf> {
    if let Some(path) = FONT_PATHS.get(&font_name.to_lowercase()) {
        return Some(path.clone());
    }

    let candidates = [
        format!(r"C:\Windows\Fonts\{}.ttf", font_name),
        format!(r"C:\Windows\Fonts\{}.otf", font_name),
        format!(r"C:\Windows\Fonts\{} Regular.ttf", font_name),
        format!(r"C:\Windows\Fonts\{}-Regular.ttf", font_name),
        format!(r"C:\Windows\Fonts\{}_Regular.ttf", font_name),
    ];

    candidates
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.exists())
}

pub fn load_font_data(font_name: &str) -> Option<Vec<u8>> {
    let path = get_font_path(font_name)?;
    std::fs::read(&path).ok()
}

pub fn apply_custom_font_definitions(fonts: &mut egui::FontDefinitions) {
    // Japanese Font (adds to ALL families as a fallback)
    let japanese_font = "japanese_font".to_owned();
    fonts.font_data.insert(
        japanese_font.clone(),
        egui::FontData::from_static(include_bytes!("../../assets/NotoSansJP-Regular.ttf")).into(),
    );

    for family in fonts.families.values_mut() {
        if !family.contains(&japanese_font) {
            family.push(japanese_font.clone());
        }
    }
}

fn insert_font_path(paths: &mut HashMap<String, PathBuf>, name: &str, path: PathBuf) {
    paths.entry(name.to_lowercase()).or_insert(path);
}
