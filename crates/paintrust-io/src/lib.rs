//! Formatos de arquivo. Spec: docs/specs/io.md
use paintrust_core::Document;

#[derive(Debug)]
pub enum CodecError {
    Unsupported,
    Corrupt,
}

pub trait Codec {
    fn id(&self) -> &'static str;
    fn matches(&self, header: &[u8]) -> bool;
    fn decode(&self, bytes: &[u8]) -> Result<Document, CodecError>;
    fn encode(&self, document: &Document) -> Result<Vec<u8>, CodecError>;
}
