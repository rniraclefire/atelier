pub mod actions;
mod session;

use atelier_document::Document;
use atelier_graphics::Graphics;
pub use session::Session;

pub struct Host<'a> {
    pub document: &'a mut Document,
    pub session: &'a mut Session,
    pub graphics: &'a Graphics,
}
