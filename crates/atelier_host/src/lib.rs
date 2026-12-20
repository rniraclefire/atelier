use atelier_document::Document;
use atelier_graphics::Graphics;

pub struct Host<'a> {
    pub document: &'a mut Document,
    pub graphics: &'a Graphics,
}
