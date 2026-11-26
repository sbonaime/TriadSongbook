pub mod drawing;
pub mod layout;

use anyhow::Result;
use lopdf::{Dictionary, Document, Object, Stream};
use std::path::Path;

use crate::chord::theory::Chord;
use crate::guitar::fretboard::FretPosition;

pub fn generate_pdf(
    output: &Path,
    song_name: Option<&str>,
    progression: &[(Chord, Vec<FretPosition>)],
) -> Result<()> {
    let mut document = Document::with_version("1.5");
    let pages_id = document.new_object_id();
    let font_id = document.add_object(Object::Dictionary(font_dictionary()));
    let bold_font_id = document.add_object(Object::Dictionary(bold_font_dictionary()));

    let mut kids = Vec::new();
    for (page_index, chunk) in progression.chunks(layout::MAX_DIAGRAMS_PER_PAGE).enumerate() {
        let content = drawing::render_page(chunk, page_index, song_name, font_id, bold_font_id);
        let content_id = document.add_object(Stream::new(Dictionary::new(), content));

        let mut resources = Dictionary::new();
        let mut fonts = Dictionary::new();
        fonts.set("F1", Object::Reference(font_id));
        fonts.set("F2", Object::Reference(bold_font_id));
        resources.set("Font", Object::Dictionary(fonts));

        let mut page = Dictionary::new();
        page.set("Type", Object::Name(b"Page".to_vec()));
        page.set("Parent", Object::Reference(pages_id));
        page.set(
            "MediaBox",
            Object::Array(vec![Object::Integer(0), Object::Integer(0), Object::Integer(595), Object::Integer(842)]),
        );
        page.set("Resources", Object::Dictionary(resources));
        page.set("Contents", Object::Reference(content_id));

        let page_id = document.add_object(Object::Dictionary(page));
        kids.push(Object::Reference(page_id));
    }

    let mut pages = Dictionary::new();
    pages.set("Type", Object::Name(b"Pages".to_vec()));
    pages.set("Kids", Object::Array(kids.clone()));
    pages.set("Count", Object::Integer(kids.len() as i64));
    document.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = document.add_object(Object::Dictionary(catalog_dictionary(pages_id)));
    document.trailer.set("Root", Object::Reference(catalog_id));
    document.save(output)?;
    Ok(())
}

fn font_dictionary() -> Dictionary {
    let mut font = Dictionary::new();
    font.set("Type", Object::Name(b"Font".to_vec()));
    font.set("Subtype", Object::Name(b"Type1".to_vec()));
    font.set("BaseFont", Object::Name(b"Helvetica".to_vec()));
    font.set("Encoding", Object::Name(b"WinAnsiEncoding".to_vec()));
    font
}

fn bold_font_dictionary() -> Dictionary {
    let mut font = Dictionary::new();
    font.set("Type", Object::Name(b"Font".to_vec()));
    font.set("Subtype", Object::Name(b"Type1".to_vec()));
    font.set("BaseFont", Object::Name(b"Helvetica-Bold".to_vec()));
    font.set("Encoding", Object::Name(b"WinAnsiEncoding".to_vec()));
    font
}

fn catalog_dictionary(pages_id: lopdf::ObjectId) -> Dictionary {
    let mut catalog = Dictionary::new();
    catalog.set("Type", Object::Name(b"Catalog".to_vec()));
    catalog.set("Pages", Object::Reference(pages_id));
    catalog
}
