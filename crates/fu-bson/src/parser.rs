use bson::{Bson, Document, RawDocument};
use fu_core::error::{FuError, InvalidBsonReason};
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::PathBuf;

/// convert a BSON Document to a pretty-printed relaxed Extended JSON String
pub fn doc_to_string(doc: &Document) -> Result<std::string::String, FuError> {
    let value = Bson::Document(doc.clone()).into_relaxed_extjson();
    let doc_str = serde_json::to_string_pretty(&value)
        .map_err(|e| FuError::InvalidBson(InvalidBsonReason::BadConversion(e.to_string())))?;

    Ok(doc_str)
}

pub struct BsonParser {
    /// Path to BSON file
    pub path: PathBuf,
}

impl BsonParser {
    /// Read BSON file to BSON Document.
    pub fn load(&self) -> Result<Document, FuError> {
        let mut file: File = self.read_file()?;
        let doc = Document::from_reader(&mut file).map_err(|e| FuError::BsonError { e: e.to_string() })?;
        Ok(doc)
    }

    /// retrieve a document with an exact key: value pair
    pub fn get_document(&self, field: &str, value: &str) -> Result<Option<Document>, FuError> {
        let file: File = self.read_file()?;
        let mut reader = BufReader::new(file);
        let mut buf = Vec::new();

        while read_next_raw(&mut reader, &mut buf)? {
            let raw = RawDocument::from_bytes(&buf)
                .map_err(|e| FuError::InvalidBson(InvalidBsonReason::BadContent(e.to_string())))?;

            let field_value = raw.get_str(field);
            if field_value.ok() == Some(value) {
                let doc = Document::try_from(raw)
                    .map_err(|e| FuError::InvalidBson(InvalidBsonReason::BadContent(e.to_string())))?;
                return Ok(Some(doc));
            }
        }

        Ok(None)
    }

    /// read the first n documents, or every document when n is None
    pub fn head(&self, n: Option<usize>) -> Result<Vec<Document>, FuError> {
        let file: File = self.read_file()?;
        let mut reader = BufReader::new(file);
        let mut buf = Vec::new();
        let mut docs = Vec::new();

        while n.is_none_or(|n| docs.len() < n) && read_next_raw(&mut reader, &mut buf)? {
            let doc = Document::from_reader(buf.as_slice())
                .map_err(|e| FuError::InvalidBson(InvalidBsonReason::BadContent(e.to_string())))?;
            docs.push(doc);
        }

        Ok(docs)
    }

    /// open a bson file
    fn read_file(&self) -> Result<File, FuError> {
        let file = File::open(&self.path).map_err(|_| FuError::FileNotFound {
            path: self.path.to_path_buf(),
        })?;

        Ok(file)
    }
}

/// read the next length-prefixed document into buf.
/// returns false on a clean end of file
fn read_next_raw<R: Read>(reader: &mut R, buf: &mut Vec<u8>) -> Result<bool, FuError> {
    let mut len_bytes = [0u8; 4];
    // read the first byte alone so a clean end of file can be told
    // apart from a length prefix that was cut short
    loop {
        match reader.read(&mut len_bytes[..1]) {
            Ok(0) => return Ok(false),
            Ok(_) => break,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(FuError::BsonError { e: e.to_string() }),
        }
    }
    match reader.read_exact(&mut len_bytes[1..]) {
        Ok(()) => {},
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
            return Err(FuError::InvalidBson(InvalidBsonReason::BadLength(
                "truncated document length".to_string(),
            )));
        },
        Err(e) => return Err(FuError::BsonError { e: e.to_string() }),
    }

    // BSON docs must have more than 4 bytes
    // check before casting: a negative i32 would wrap to a huge usize
    let len = i32::from_le_bytes(len_bytes);
    if len < 5 {
        return Err(FuError::InvalidBson(InvalidBsonReason::BadLength(
            "bad document length".to_string(),
        )));
    }
    let len = len as usize;

    buf.clear();
    buf.extend_from_slice(&len_bytes);
    buf.resize(len, 0);
    reader
        .read_exact(&mut buf[4..])
        .map_err(|e| FuError::BsonError { e: e.to_string() })?;

    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bson::doc;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn create_test_doc() -> Document {
        doc! {
            "hello": "world",
            "int": 5,
            "subdoc": { "cat": true },
        }
    }

    #[test]
    fn loads_bson() -> Result<(), Box<dyn std::error::Error>> {
        let doc = create_test_doc();

        let mut file = NamedTempFile::new()?;
        doc.to_writer(&mut file)?;
        file.flush()?;

        let parser = BsonParser {
            path: file.path().to_path_buf(),
        };
        let loaded = parser.load()?;
        assert_eq!(loaded, doc);
        Ok(())
    }

    #[test]
    fn load_fails_on_nonexistent_file() {
        let parser = BsonParser {
            path: PathBuf::from("nonexistent.bson"),
        };
        assert!(matches!(parser.load(), Err(FuError::FileNotFound { .. })));
    }

    fn write_docs(docs: &[Document]) -> NamedTempFile {
        let mut file = NamedTempFile::new().unwrap();
        for d in docs {
            d.to_writer(&mut file).unwrap();
        }
        file.flush().unwrap();
        file
    }

    fn write_bytes(bytes: &[u8]) -> NamedTempFile {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(bytes).unwrap();
        file.flush().unwrap();
        file
    }

    fn parser_for(file: &NamedTempFile) -> BsonParser {
        BsonParser {
            path: file.path().to_path_buf(),
        }
    }

    #[test]
    fn get_document_finds_later_match() {
        let b = doc! { "name": "b", "n": 1 };
        let file = write_docs(&[doc! { "name": "a" }, b.clone()]);
        assert_eq!(parser_for(&file).get_document("name", "b").unwrap(), Some(b));
    }

    #[test]
    fn get_document_none_when_no_match() {
        let file = write_docs(&[doc! { "name": "a" }]);
        assert_eq!(parser_for(&file).get_document("name", "zzz").unwrap(), None);
    }

    #[test]
    fn get_document_ignores_non_string_field() {
        let file = write_docs(&[doc! { "int": 5 }]);
        assert_eq!(parser_for(&file).get_document("int", "5").unwrap(), None);
    }

    #[test]
    fn get_document_empty_file_is_none() {
        let file = write_bytes(&[]);
        assert_eq!(parser_for(&file).get_document("x", "y").unwrap(), None);
    }

    #[test]
    fn get_document_rejects_short_length() {
        let file = write_bytes(&3i32.to_le_bytes());
        assert!(matches!(
            parser_for(&file).get_document("x", "y"),
            Err(FuError::InvalidBson(InvalidBsonReason::BadLength(_)))
        ));
    }

    #[test]
    fn get_document_rejects_negative_length() {
        let file = write_bytes(&(-1i32).to_le_bytes());
        assert!(matches!(
            parser_for(&file).get_document("x", "y"),
            Err(FuError::InvalidBson(InvalidBsonReason::BadLength(_)))
        ));
    }

    #[test]
    fn get_document_rejects_truncated_length() {
        let file = write_bytes(&[0x10, 0x00]);
        assert!(matches!(
            parser_for(&file).get_document("x", "y"),
            Err(FuError::InvalidBson(InvalidBsonReason::BadLength(_)))
        ));
    }

    #[test]
    fn get_document_rejects_truncated_length_after_valid_doc() {
        let mut bytes = Vec::new();
        doc! { "name": "a" }.to_writer(&mut bytes).unwrap();
        bytes.extend_from_slice(&[0x10, 0x00]);
        let file = write_bytes(&bytes);
        assert!(matches!(
            parser_for(&file).get_document("name", "zzz"),
            Err(FuError::InvalidBson(InvalidBsonReason::BadLength(_)))
        ));
    }

    #[test]
    fn get_document_errors_on_truncated_body() {
        let mut bytes = Vec::new();
        doc! { "name": "a" }.to_writer(&mut bytes).unwrap();
        bytes.truncate(bytes.len() - 2);
        let file = write_bytes(&bytes);
        assert!(parser_for(&file).get_document("name", "a").is_err());
    }

    #[test]
    fn head_reads_all_documents() {
        let docs = [doc! { "name": "a" }, doc! { "name": "b" }, doc! { "name": "c" }];
        let file = write_docs(&docs);
        assert_eq!(parser_for(&file).head(None).unwrap(), docs.to_vec());
    }

    #[test]
    fn head_stops_after_n() {
        let docs = [doc! { "name": "a" }, doc! { "name": "b" }, doc! { "name": "c" }];
        let file = write_docs(&docs);
        assert_eq!(parser_for(&file).head(Some(2)).unwrap(), docs[..2].to_vec());
    }

    #[test]
    fn head_does_not_read_past_n() {
        let mut bytes = Vec::new();
        doc! { "name": "a" }.to_writer(&mut bytes).unwrap();
        bytes.extend_from_slice(&[0x10, 0x00]);
        let file = write_bytes(&bytes);
        assert_eq!(parser_for(&file).head(Some(1)).unwrap().len(), 1);
    }

    #[test]
    fn head_empty_file_is_empty() {
        let file = write_bytes(&[]);
        assert!(parser_for(&file).head(None).unwrap().is_empty());
    }

    #[test]
    fn head_rejects_truncated_body() {
        let mut bytes = Vec::new();
        doc! { "name": "a" }.to_writer(&mut bytes).unwrap();
        bytes.truncate(bytes.len() - 2);
        let file = write_bytes(&bytes);
        assert!(parser_for(&file).head(None).is_err());
    }

    #[test]
    fn doc_to_string_works() {
        let doc = create_test_doc();
        let doc_str = doc_to_string(&doc).unwrap();

        let parsed: serde_json::Value = serde_json::from_str(&doc_str).unwrap();
        assert_eq!(
            parsed,
            serde_json::json!({
                "hello": "world",
                "int": 5,
                "subdoc": { "cat": true },
            })
        );
    }

    #[test]
    fn doc_to_string_converts_object_id_and_datetime() {
        let oid = bson::oid::ObjectId::parse_str("507f1f77bcf86cd799439011").unwrap();
        // 2024-01-01T00:00:00Z
        let date = bson::DateTime::from_millis(1_704_067_200_000);
        let doc = doc! { "_id": oid, "created": date };

        let doc_str = doc_to_string(&doc).unwrap();

        let parsed: serde_json::Value = serde_json::from_str(&doc_str).unwrap();
        assert_eq!(
            parsed,
            serde_json::json!({
                "_id": { "$oid": "507f1f77bcf86cd799439011" },
                "created": { "$date": "2024-01-01T00:00:00Z" },
            })
        );
    }
}
