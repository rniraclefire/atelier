use std::{
    fs,
    path::{Path, PathBuf},
};

use egui::*;
use include_dir::{Dir, include_dir};
use ini::Ini;

static BUILT_IN: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/assets/class_icons/RobloxCustom");

const INDEX: &str = "index.theme";

struct ClassIconFolder {
    path: String,
    pixels: f32,
}

impl ClassIconFolder {
    fn too_small(&self, target: f32) -> bool {
        self.pixels < target
    }

    fn distance(&self, target: f32) -> f32 {
        (self.pixels - target).abs()
    }
}

enum PackRoot {
    BuiltIn,
    Folder(PathBuf),
}

pub(super) struct ClassIconPack {
    root: PackRoot,
    folders: Vec<ClassIconFolder>,
}

impl ClassIconPack {
    pub fn built_in() -> Option<Self> {
        let index = BUILT_IN.get_file(INDEX)?.contents_utf8()?;
        Some(Self {
            root: PackRoot::BuiltIn,
            folders: Self::parse(index)?,
        })
    }

    pub fn load(dir: &Path) -> Option<Self> {
        let root = Self::find_root(dir)?;
        let index = fs::read_to_string(root.join(INDEX)).ok()?;
        Some(Self {
            folders: Self::parse(&index)?,
            root: PackRoot::Folder(root),
        })
    }

    pub fn find(&self, class: &str, target: f32) -> Option<ImageSource<'static>> {
        self.candidates(class, target)
            .into_iter()
            .find_map(|path| self.open(&path))
    }

    fn find_root(dir: &Path) -> Option<PathBuf> {
        if dir.join(INDEX).is_file() {
            return Some(dir.to_owned());
        }
        fs::read_dir(dir)
            .ok()?
            .flatten()
            .map(|entry| entry.path())
            .find(|path| path.join(INDEX).is_file())
    }

    fn parse(index: &str) -> Option<Vec<ClassIconFolder>> {
        let ini = Ini::load_from_str(index).ok()?;
        ini.section(Some("Icon Theme"))?;

        Some(
            ini.iter()
                .filter_map(|(name, properties)| {
                    let path = name.filter(|name| *name != "Icon Theme")?;
                    let size: f32 = properties.get("Size")?.parse().ok()?;
                    let scale: f32 = properties
                        .get("scale")
                        .and_then(|scale| scale.parse().ok())
                        .unwrap_or(1.0);
                    Some(ClassIconFolder {
                        path: path.to_owned(),
                        pixels: size * scale,
                    })
                })
                .collect(),
        )
    }

    fn candidates(&self, class: &str, target: f32) -> Vec<String> {
        let mut folders: Vec<&ClassIconFolder> = self.folders.iter().collect();
        folders.sort_by(|a, b| {
            a.too_small(target)
                .cmp(&b.too_small(target))
                .then_with(|| a.distance(target).total_cmp(&b.distance(target)))
        });
        folders
            .into_iter()
            .map(|folder| format!("{}/{class}.png", folder.path))
            .collect()
    }

    fn open(&self, path: &str) -> Option<ImageSource<'static>> {
        match &self.root {
            PackRoot::BuiltIn => {
                let file = BUILT_IN.get_file(path)?;
                Some(ImageSource::Bytes {
                    uri: format!("bytes://class_icons/{path}").into(),
                    bytes: file.contents().into(),
                })
            }
            PackRoot::Folder(root) => {
                let file = root.join(path);
                file.is_file()
                    .then(|| ImageSource::Uri(format!("file://{}", file.display()).into()))
            }
        }
    }
}
