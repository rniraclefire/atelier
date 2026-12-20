mod document;
mod edit;
mod place;
mod selection;

pub use document::Document;
pub use edit::Edit;
pub use place::Place;
pub use selection::Selection;

use r_engine::Reflection;
use std::sync::{Arc, LazyLock};

pub static REFLECTION: LazyLock<Arc<Reflection>> =
    LazyLock::new(|| Reflection::shared().expect("no reflection database"));
