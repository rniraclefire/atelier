mod document;
mod edit;
mod place;
mod selection;

use std::sync::{Arc, LazyLock};

pub use document::Document;
pub use edit::Edit;
pub use place::Place;
use r_engine::Reflection;
pub use selection::Selection;

pub static REFLECTION: LazyLock<Arc<Reflection>> =
    LazyLock::new(|| Reflection::shared().expect("no reflection database"));
